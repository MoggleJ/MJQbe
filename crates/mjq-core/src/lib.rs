//! Cœur métier de MJQbe.
//!
//! Pour l'instant (jalon M0) : informations sur l'application et accès à la
//! couche matériel. La base SQLite, les comptes et le catalogue arrivent aux
//! jalons suivants (issue #6 et après).

pub mod accounts;
pub mod activity;
pub mod catalog;
pub mod clock;
pub mod control;
pub mod db;
pub mod feature;
pub mod features;
pub mod majordome;

use feature::{Availability, FeatureManifest, FeatureRegistry, Permission};
use mjq_hal::{Hal, HalKind};
use serde::Serialize;

/// Nom affiché de l'application.
pub const APP_NAME: &str = "MJQbe";

/// Version du cœur (celle du workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Informations générales, exposées plus tard par l'API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub hal: HalKind,
}

/// État partagé du cœur.
pub struct Core {
    hal: Hal,
    features: FeatureRegistry,
}

impl Core {
    /// Cœur avec les fonctionnalités intégrées.
    pub fn new(hal: Hal) -> Self {
        let mut features = FeatureRegistry::new();
        features::register_builtin(&mut features)
            .expect("les fonctionnalités intégrées ont des identifiants uniques");
        Self::with_features(hal, features)
    }

    /// Cœur avec un registre fourni (tests, builds allégés).
    pub fn with_features(hal: Hal, features: FeatureRegistry) -> Self {
        Self { hal, features }
    }

    pub fn features(&self) -> &FeatureRegistry {
        &self.features
    }

    /// Santé du hub pour la supervision (seuils appliqués).
    pub fn health(&self) -> Result<features::supervision::Health, mjq_hal::HalError> {
        Ok(features::supervision::evaluate(
            &self.hal.system().health()?,
        ))
    }

    /// Fonctionnalités visibles. Jalon M0 : aucun serveur, Majordome ni PS4
    /// n'est encore détecté, donc tout ce qui en dépend est masqué.
    pub fn visible_features(&self, permission: Permission) -> Vec<FeatureManifest> {
        self.features.visible(permission, Availability::default())
    }

    pub fn hal(&self) -> &Hal {
        &self.hal
    }

    pub fn info(&self) -> AppInfo {
        AppInfo {
            name: APP_NAME,
            version: VERSION,
            hal: self.hal.kind(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_reports_backend() {
        let core = Core::new(Hal::new(HalKind::Mock));
        let info = core.info();
        assert_eq!(info.name, "MJQbe");
        assert_eq!(info.hal, HalKind::Mock);
        assert!(!info.version.is_empty());
    }

    #[test]
    fn builtin_features_are_registered() {
        let core = Core::new(Hal::new(HalKind::Mock));
        let ids: Vec<_> = core
            .visible_features(Permission::Everyone)
            .iter()
            .map(|m| m.id)
            .collect();
        assert!(ids.contains(&"about"));
        // La supervision est réservée à l'admin.
        assert!(!ids.contains(&"supervision"));
        let admin: Vec<_> = core
            .visible_features(Permission::Admin)
            .iter()
            .map(|m| m.id)
            .collect();
        assert!(admin.contains(&"supervision"));
    }

    #[test]
    fn mock_health_is_ok() {
        let core = Core::new(Hal::new(HalKind::Mock));
        assert_eq!(
            core.health().unwrap().level,
            features::supervision::Level::Ok
        );
    }
}
