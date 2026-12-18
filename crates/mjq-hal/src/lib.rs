//! Couche matériel de MJQbe.
//!
//! Tout accès au matériel (IR, sondes système, réseau, lancement d'apps) passe
//! par des traits définis ici. Deux backends :
//!
//! - `mock` (par défaut) : valeurs simulées, pour le PC de dev et la CI ;
//! - `linux` : vrai matériel (`/proc`, `/sys`, `ir-keytable`), comme sur le
//!   Raspberry Pi.
//!
//! Le backend est choisi au démarrage par la variable `MJQ_HAL=mock|linux`.

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use serde::Serialize;

pub mod ir;
pub mod linux;
pub mod mock;
pub mod network;

pub use ir::IrInput;
pub use network::NetworkInfo;

/// Nom de la variable d'environnement qui choisit le backend.
pub const HAL_ENV: &str = "MJQ_HAL";

/// Backend matériel disponible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HalKind {
    /// Matériel simulé (défaut).
    #[default]
    Mock,
    /// Vrai matériel Linux.
    Linux,
}

impl HalKind {
    /// Lit `MJQ_HAL`. Absente ou vide : `mock`.
    pub fn from_env() -> Result<Self, HalError> {
        match std::env::var(HAL_ENV) {
            Ok(value) if !value.trim().is_empty() => value.parse(),
            _ => Ok(Self::default()),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mock => "mock",
            Self::Linux => "linux",
        }
    }
}

impl fmt::Display for HalKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for HalKind {
    type Err = HalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mock" => Ok(Self::Mock),
            "linux" => Ok(Self::Linux),
            other => Err(HalError::UnknownBackend(other.to_owned())),
        }
    }
}

/// Erreurs de la couche matériel.
#[derive(Debug, thiserror::Error)]
pub enum HalError {
    #[error("backend MJQ_HAL inconnu : « {0} » (valeurs possibles : mock, linux)")]
    UnknownBackend(String),
    #[error("lecture de {path} impossible : {source}")]
    Io {
        path: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("format inattendu dans {0}")]
    Parse(&'static str),
    #[error("indisponible : {0}")]
    Unavailable(&'static str),
    #[error("non pris en charge par ce backend : {0}")]
    Unsupported(&'static str),
    #[error("{command} a échoué : {message}")]
    Command {
        command: &'static str,
        message: String,
    },
    #[error("verrou interne empoisonné")]
    Poisoned,
}

/// Instantané des sondes système (affiché plus tard en supervision).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SystemSnapshot {
    pub mem_total_kib: u64,
    pub mem_available_kib: u64,
    pub uptime_secs: u64,
}

/// Sondes système.
pub trait SystemInfo: Send + Sync {
    fn snapshot(&self) -> Result<SystemSnapshot, HalError>;

    /// État de santé complet (supervision). Les mesures indisponibles sur la
    /// machine (pas de capteur de température, pas de systemd) valent `None`
    /// ou `ServiceState::Unknown` : jamais d'erreur.
    fn health(&self) -> Result<HealthReading, HalError>;
}

/// Disque : espace total et utilisé de la partition de données, en Kio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiskUsage {
    pub total_kib: u64,
    pub used_kib: u64,
}

/// État d'un service systemd.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceState {
    Active,
    Inactive,
    Failed,
    /// Non installé, ou systemd absent (PC de dev).
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceStatus {
    pub name: String,
    pub state: ServiceState,
}

/// Mesures brutes de supervision, sans interprétation (les seuils sont dans `mjq-core`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HealthReading {
    pub mem_total_kib: u64,
    pub mem_available_kib: u64,
    /// Charge CPU entre deux lectures, de 0 à 100.
    pub cpu_percent: f32,
    /// Température du processeur en °C, si un capteur existe.
    pub temperature_c: Option<f32>,
    pub disk: Option<DiskUsage>,
    pub services: Vec<ServiceStatus>,
}

/// Services suivis par la supervision (docs/08-materiel-installation.md).
pub const WATCHED_SERVICES: &[&str] = &["mjqbe", "earlyoom", "zramswap"];

/// Ensemble des services matériels utilisés par le cœur.
pub struct Hal {
    kind: HalKind,
    system: Box<dyn SystemInfo>,
    ir: Arc<dyn IrInput>,
    network: Box<dyn NetworkInfo>,
}

impl Hal {
    pub fn new(kind: HalKind) -> Self {
        match kind {
            HalKind::Mock => Self {
                kind,
                system: Box::new(mock::MockSystem::default()),
                ir: Arc::new(mock::MockIr::default()),
                network: Box::new(mock::MockNetwork),
            },
            HalKind::Linux => Self {
                kind,
                system: Box::new(linux::LinuxSystem::new()),
                ir: Arc::new(linux::LinuxIr),
                network: Box::new(linux::LinuxNetwork),
            },
        }
    }

    /// Backend sur mesure (tests).
    pub fn custom(
        kind: HalKind,
        system: Box<dyn SystemInfo>,
        ir: Arc<dyn IrInput>,
        network: Box<dyn NetworkInfo>,
    ) -> Self {
        Self {
            kind,
            system,
            ir,
            network,
        }
    }

    pub fn kind(&self) -> HalKind {
        self.kind
    }

    pub fn system(&self) -> &dyn SystemInfo {
        self.system.as_ref()
    }

    pub fn ir(&self) -> Arc<dyn IrInput> {
        Arc::clone(&self.ir)
    }

    pub fn network(&self) -> &dyn NetworkInfo {
        self.network.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_backends() {
        assert_eq!("mock".parse::<HalKind>().unwrap(), HalKind::Mock);
        assert_eq!(" Linux ".parse::<HalKind>().unwrap(), HalKind::Linux);
        assert!("pi".parse::<HalKind>().is_err());
    }

    #[test]
    fn mock_is_default() {
        assert_eq!(HalKind::default(), HalKind::Mock);
        let hal = Hal::new(HalKind::default());
        assert_eq!(hal.kind().to_string(), "mock");
        assert!(hal.system().snapshot().is_ok());
    }
}
