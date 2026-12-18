//! Backend Linux : lit les vraies sondes du système (`/proc`).

use std::collections::HashMap;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::{HalError, ProcessRunner, ProcessSpec, SystemInfo, SystemSnapshot};

const MEMINFO: &str = "/proc/meminfo";
const UPTIME: &str = "/proc/uptime";

/// Sondes système lues dans `/proc`.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxSystem;

impl SystemInfo for LinuxSystem {
    fn snapshot(&self) -> Result<SystemSnapshot, HalError> {
        let meminfo = read(MEMINFO)?;
        let uptime = read(UPTIME)?;
        let (mem_total_kib, mem_available_kib) = parse_meminfo(&meminfo)?;
        Ok(SystemSnapshot {
            mem_total_kib,
            mem_available_kib,
            uptime_secs: parse_uptime(&uptime)?,
        })
    }
}

fn read(path: &'static str) -> Result<String, HalError> {
    std::fs::read_to_string(path).map_err(|source| HalError::Io { path, source })
}

fn parse_meminfo(text: &str) -> Result<(u64, u64), HalError> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse::<u64>().ok())
            .ok_or(HalError::Parse(MEMINFO))
    };
    Ok((field("MemTotal:")?, field("MemAvailable:")?))
}

fn parse_uptime(text: &str) -> Result<u64, HalError> {
    text.split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|secs| secs as u64)
        .ok_or(HalError::Parse(UPTIME))
}

/// Processus réels. Chaque enfant est chef de son groupe (`process_group(0)`).
#[derive(Debug, Default)]
pub struct LinuxProcesses {
    children: Mutex<HashMap<u32, Child>>,
}

impl LinuxProcesses {
    fn signal_group(pid: u32, signal: &str) {
        // `kill -SIG -- -PGID` : évite tout code non sûr (`unsafe` est interdit).
        let _ = Command::new("kill")
            .args([signal, "--", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

impl ProcessRunner for LinuxProcesses {
    fn find_program(&self, names: &[&str]) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path)
            .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
            .find(|candidate| candidate.is_file())
    }

    fn spawn(&self, spec: &ProcessSpec) -> Result<u32, HalError> {
        let child = Command::new(&spec.program)
            .args(&spec.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|source| HalError::Spawn {
                program: spec.program.display().to_string(),
                source,
            })?;
        let pid = child.id();
        self.children
            .lock()
            .expect("verrou processus")
            .insert(pid, child);
        Ok(pid)
    }

    fn is_running(&self, pid: u32) -> bool {
        let mut children = self.children.lock().expect("verrou processus");
        match children.get_mut(&pid).map(Child::try_wait) {
            Some(Ok(None)) => true,
            Some(_) => {
                children.remove(&pid);
                false
            }
            None => false,
        }
    }

    fn terminate(&self, pid: u32, grace: Duration) -> Result<(), HalError> {
        if !self.is_running(pid) {
            return Ok(());
        }
        Self::signal_group(pid, "-TERM");
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            if !self.is_running(pid) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        Self::signal_group(pid, "-KILL");
        if let Some(mut child) = self.children.lock().expect("verrou processus").remove(&pid) {
            let _ = child.kill();
            let _ = child.wait();
        }
        Ok(())
    }

    fn memory_kib(&self, pid: u32) -> Option<u64> {
        if !self.is_running(pid) {
            return None;
        }
        let mut total = 0;
        for entry in std::fs::read_dir("/proc").ok()?.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !name.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            if parse_pgrp(&stat) != Some(pid) {
                continue;
            }
            // PSS (parts partagées réparties) : plus juste que la somme des RSS,
            // qui compte plusieurs fois les pages communes à Chromium.
            let pss = std::fs::read_to_string(entry.path().join("smaps_rollup"))
                .ok()
                .and_then(|text| parse_pss(&text));
            total += pss.unwrap_or_else(|| {
                std::fs::read_to_string(entry.path().join("status"))
                    .ok()
                    .and_then(|text| parse_vmrss(&text))
                    .unwrap_or(0)
            });
        }
        Some(total)
    }
}

/// Groupe de processus dans `/proc/<pid>/stat` (le nom entre parenthèses peut contenir des espaces).
fn parse_pgrp(stat: &str) -> Option<u32> {
    let after_name = stat.rsplit_once(')')?.1;
    // Champs après le nom : état, ppid, pgrp…
    after_name.split_whitespace().nth(2)?.parse().ok()
}

fn parse_pss(rollup: &str) -> Option<u64> {
    rollup
        .lines()
        .find_map(|l| l.strip_prefix("Pss:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

fn parse_vmrss(status: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_and_status() {
        assert_eq!(
            parse_pgrp("42 (chromium (zygote)) S 1 4242 4242 0"),
            Some(4242)
        );
        assert_eq!(parse_pgrp("garbage"), None);
        assert_eq!(parse_pss("Rss: 9 kB\nPss:   77 kB\n"), Some(77));
        assert_eq!(parse_vmrss("Name: x\nVmRSS:\t  1234 kB\n"), Some(1234));
        assert_eq!(parse_vmrss("Name: x\n"), None);
    }

    #[test]
    fn real_process_lifecycle_and_memory() {
        let procs = LinuxProcesses::default();
        let sleep = procs.find_program(&["sleep"]).expect("sleep installé");
        let pid = procs
            .spawn(&ProcessSpec {
                program: sleep,
                args: vec!["30".into()],
            })
            .unwrap();
        assert!(procs.is_running(pid));
        assert!(procs.memory_kib(pid).unwrap() > 0);
        procs.terminate(pid, Duration::from_secs(2)).unwrap();
        assert!(!procs.is_running(pid));
        assert_eq!(procs.memory_kib(pid), None);
        assert!(
            procs
                .spawn(&ProcessSpec {
                    program: "/nonexistent/x".into(),
                    args: vec![]
                })
                .is_err()
        );
    }

    #[test]
    fn parses_meminfo() {
        let text = "MemTotal:        1891836 kB\nMemFree:  100 kB\nMemAvailable:    1234567 kB\n";
        assert_eq!(parse_meminfo(text).unwrap(), (1_891_836, 1_234_567));
        assert!(parse_meminfo("MemTotal: 1 kB\n").is_err());
    }

    #[test]
    fn parses_uptime() {
        assert_eq!(parse_uptime("12345.67 54321.00\n").unwrap(), 12345);
        assert!(parse_uptime("").is_err());
    }
}
