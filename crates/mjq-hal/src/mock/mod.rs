//! Backend simulé : aucune dépendance au matériel, résultats déterministes.

use crate::{HalError, SystemInfo, SystemSnapshot};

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
}
