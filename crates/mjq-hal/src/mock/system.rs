//! Backend simulé : aucune dépendance au matériel, résultats déterministes.

use crate::{
    DiskUsage, HalError, HealthReading, ServiceState, ServiceStatus, SystemInfo, SystemSnapshot,
    WATCHED_SERVICES,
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
