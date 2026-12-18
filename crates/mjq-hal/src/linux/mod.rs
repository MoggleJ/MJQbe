//! Backend Linux : lit les vraies sondes du système (`/proc`).

use crate::{HalError, SystemInfo, SystemSnapshot};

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

#[cfg(test)]
mod tests {
    use super::*;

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
