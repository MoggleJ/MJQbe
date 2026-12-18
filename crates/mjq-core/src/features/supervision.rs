//! Supervision système : santé du hub en un coup d'œil (admin, mode technique).
//!
//! Le matériel est lu par `mjq-hal` ; ici on applique les seuils orange/rouge.

use mjq_hal::{DiskUsage, HealthReading, ServiceState, ServiceStatus};
use serde::Serialize;

use crate::feature::{Feature, FeatureManifest, Mode, Permission};

pub struct Supervision;

impl Feature for Supervision {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "supervision",
            permission: Permission::Admin,
            requires: &[],
            modes: &[Mode::Desktop],
        }
    }
}

/// Niveau d'alerte d'une mesure (vert, orange, rouge dans l'interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Warn,
    Crit,
}

/// Seuils orange et rouge d'une mesure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold {
    pub warn: f32,
    pub crit: f32,
}

impl Threshold {
    pub fn level(&self, value: f32) -> Level {
        if value >= self.crit {
            Level::Crit
        } else if value >= self.warn {
            Level::Warn
        } else {
            Level::Ok
        }
    }
}

/// Seuils par défaut. Température : docs/08 vise moins de 70 °C en lecture.
pub const MEMORY_USED_PERCENT: Threshold = Threshold {
    warn: 75.0,
    crit: 90.0,
};
pub const CPU_PERCENT: Threshold = Threshold {
    warn: 70.0,
    crit: 90.0,
};
pub const TEMPERATURE_C: Threshold = Threshold {
    warn: 70.0,
    crit: 80.0,
};
pub const DISK_USED_PERCENT: Threshold = Threshold {
    warn: 80.0,
    crit: 90.0,
};

/// Une mesure avec son niveau.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Metric {
    pub value: f32,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MemoryHealth {
    pub total_kib: u64,
    pub used_kib: u64,
    pub used_percent: f32,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiskHealth {
    pub total_kib: u64,
    pub used_kib: u64,
    pub used_percent: f32,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ServiceHealth {
    pub name: String,
    pub state: ServiceState,
    pub level: Level,
}

/// Santé complète, telle que renvoyée par l'API.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Health {
    /// Pire niveau de toutes les mesures.
    pub level: Level,
    pub memory: MemoryHealth,
    pub cpu: Metric,
    pub temperature: Option<Metric>,
    pub disk: Option<DiskHealth>,
    pub services: Vec<ServiceHealth>,
}

fn percent(part: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        100.0 * part as f32 / total as f32
    }
}

/// Service : `Failed` est rouge, `Inactive` orange ; `Unknown` (non installé,
/// PC de dev sans systemd) n'est pas une alerte.
fn service_level(state: ServiceState) -> Level {
    match state {
        ServiceState::Failed => Level::Crit,
        ServiceState::Inactive => Level::Warn,
        ServiceState::Active | ServiceState::Unknown => Level::Ok,
    }
}

/// Applique les seuils à des mesures brutes.
pub fn evaluate(reading: &HealthReading) -> Health {
    let used_kib = reading
        .mem_total_kib
        .saturating_sub(reading.mem_available_kib);
    let used_percent = percent(used_kib, reading.mem_total_kib);
    let memory = MemoryHealth {
        total_kib: reading.mem_total_kib,
        used_kib,
        used_percent,
        level: MEMORY_USED_PERCENT.level(used_percent),
    };
    let cpu = Metric {
        value: reading.cpu_percent,
        level: CPU_PERCENT.level(reading.cpu_percent),
    };
    let temperature = reading.temperature_c.map(|value| Metric {
        value,
        level: TEMPERATURE_C.level(value),
    });
    let disk = reading.disk.as_ref().map(
        |DiskUsage {
             total_kib,
             used_kib,
         }| {
            let used_percent = percent(*used_kib, *total_kib);
            DiskHealth {
                total_kib: *total_kib,
                used_kib: *used_kib,
                used_percent,
                level: DISK_USED_PERCENT.level(used_percent),
            }
        },
    );
    let services: Vec<ServiceHealth> = reading
        .services
        .iter()
        .map(|ServiceStatus { name, state }| ServiceHealth {
            name: name.clone(),
            state: *state,
            level: service_level(*state),
        })
        .collect();

    let level = [memory.level, cpu.level]
        .into_iter()
        .chain(temperature.iter().map(|m| m.level))
        .chain(disk.iter().map(|d| d.level))
        .chain(services.iter().map(|s| s.level))
        .max()
        .unwrap_or(Level::Ok);

    Health {
        level,
        memory,
        cpu,
        temperature,
        disk,
        services,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading() -> HealthReading {
        HealthReading {
            mem_total_kib: 2_000_000,
            mem_available_kib: 1_000_000,
            cpu_percent: 10.0,
            temperature_c: Some(50.0),
            disk: Some(DiskUsage {
                total_kib: 1000,
                used_kib: 500,
            }),
            services: vec![ServiceStatus {
                name: "mjqbe".into(),
                state: ServiceState::Active,
            }],
        }
    }

    #[test]
    fn thresholds_are_inclusive() {
        let t = Threshold {
            warn: 70.0,
            crit: 90.0,
        };
        assert_eq!(t.level(69.9), Level::Ok);
        assert_eq!(t.level(70.0), Level::Warn);
        assert_eq!(t.level(90.0), Level::Crit);
    }

    #[test]
    fn healthy_machine_is_ok() {
        let health = evaluate(&reading());
        assert_eq!(health.level, Level::Ok);
        assert!((health.memory.used_percent - 50.0).abs() < 0.01);
        assert!((health.disk.unwrap().used_percent - 50.0).abs() < 0.01);
    }

    #[test]
    fn worst_metric_wins() {
        let mut r = reading();
        r.temperature_c = Some(72.0);
        assert_eq!(evaluate(&r).level, Level::Warn);
        r.mem_available_kib = 100_000; // 95 % utilisés
        let health = evaluate(&r);
        assert_eq!(health.memory.level, Level::Crit);
        assert_eq!(health.level, Level::Crit);
    }

    #[test]
    fn missing_sensors_and_services_are_not_alerts() {
        let mut r = reading();
        r.temperature_c = None;
        r.disk = None;
        r.services = vec![ServiceStatus {
            name: "earlyoom".into(),
            state: ServiceState::Unknown,
        }];
        let health = evaluate(&r);
        assert!(health.temperature.is_none() && health.disk.is_none());
        assert_eq!(health.level, Level::Ok);
    }

    #[test]
    fn service_failures() {
        let mut r = reading();
        r.services = vec![ServiceStatus {
            name: "mjqbe".into(),
            state: ServiceState::Failed,
        }];
        assert_eq!(evaluate(&r).level, Level::Crit);
        r.services = vec![ServiceStatus {
            name: "mjqbe".into(),
            state: ServiceState::Inactive,
        }];
        assert_eq!(evaluate(&r).level, Level::Warn);
    }

    #[test]
    fn zero_total_does_not_divide_by_zero() {
        let mut r = reading();
        r.mem_total_kib = 0;
        r.mem_available_kib = 0;
        assert_eq!(evaluate(&r).memory.used_percent, 0.0);
    }
}
