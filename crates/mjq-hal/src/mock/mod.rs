//! Backend simulé : aucune dépendance au matériel, résultats déterministes.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use crate::{
    DiskUsage, HalError, HealthReading, ProcessRunner, ProcessSpec, ServiceState, ServiceStatus,
    SystemInfo, SystemSnapshot, WATCHED_SERVICES,
};

/// Sondes système factices, réglées sur un Raspberry Pi 4 2 Go.
#[derive(Debug, Clone)]
pub struct MockSystem {
    pub snapshot: SystemSnapshot,
}

impl Default for MockSystem {
    fn default() -> Self {
        Self {
            snapshot: SystemSnapshot {
                mem_total_kib: 2 * 1024 * 1024,
                mem_available_kib: 1200 * 1024,
                uptime_secs: 3600,
            },
        }
    }
}

impl SystemInfo for MockSystem {
    fn snapshot(&self) -> Result<SystemSnapshot, HalError> {
        Ok(self.snapshot.clone())
    }

    fn health(&self) -> Result<HealthReading, HalError> {
        Ok(HealthReading {
            mem_total_kib: self.snapshot.mem_total_kib,
            mem_available_kib: self.snapshot.mem_available_kib,
            cpu_percent: 12.0,
            temperature_c: Some(48.0),
            disk: Some(DiskUsage {
                total_kib: 32 * 1024 * 1024,
                used_kib: 9 * 1024 * 1024,
            }),
            services: WATCHED_SERVICES
                .iter()
                .map(|name| ServiceStatus {
                    name: (*name).to_owned(),
                    state: ServiceState::Active,
                })
                .collect(),
        })
    }
}

/// Processus simulés : rien n'est lancé pour de vrai, tout est mémorisé.
#[derive(Debug, Default)]
pub struct MockProcesses {
    state: Mutex<MockProcessState>,
}

#[derive(Debug, Default)]
struct MockProcessState {
    next_pid: u32,
    running: HashSet<u32>,
    spawned: Vec<ProcessSpec>,
}

impl MockProcesses {
    /// Tous les lancements demandés, dans l'ordre.
    pub fn spawned(&self) -> Vec<ProcessSpec> {
        self.state.lock().expect("verrou mock").spawned.clone()
    }

    /// Simule la fin d'un processus (fermeture par l'utilisateur).
    pub fn exit(&self, pid: u32) {
        self.state.lock().expect("verrou mock").running.remove(&pid);
    }
}

impl ProcessRunner for MockProcesses {
    fn find_program(&self, names: &[&str]) -> Option<PathBuf> {
        names.first().map(|n| PathBuf::from("/usr/bin").join(n))
    }

    fn spawn(&self, spec: &ProcessSpec) -> Result<u32, HalError> {
        let mut state = self.state.lock().expect("verrou mock");
        state.next_pid += 1;
        let pid = 1000 + state.next_pid;
        state.running.insert(pid);
        state.spawned.push(spec.clone());
        Ok(pid)
    }

    fn is_running(&self, pid: u32) -> bool {
        self.state
            .lock()
            .expect("verrou mock")
            .running
            .contains(&pid)
    }

    fn terminate(&self, pid: u32, _grace: Duration) -> Result<(), HalError> {
        self.exit(pid);
        Ok(())
    }

    fn memory_kib(&self, pid: u32) -> Option<u64> {
        self.is_running(pid).then_some(180 * 1024)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_process_lifecycle() {
        let procs = MockProcesses::default();
        let spec = ProcessSpec {
            program: "/usr/bin/chromium".into(),
            args: vec!["--kiosk".into()],
        };
        let pid = procs.spawn(&spec).unwrap();
        assert!(procs.is_running(pid));
        assert_eq!(procs.memory_kib(pid), Some(184_320));
        procs.terminate(pid, Duration::from_millis(1)).unwrap();
        assert!(!procs.is_running(pid));
        assert_eq!(procs.memory_kib(pid), None);
        assert_eq!(procs.spawned(), vec![spec]);
    }
}
