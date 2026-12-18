//! Cœur métier de MJQbe.
//!
//! Pour l'instant (jalon M0) : informations sur l'application et accès à la
//! couche matériel. La base SQLite, les comptes et le catalogue arrivent aux
//! jalons suivants (issue #6 et après).

pub mod db;
pub mod feature;
pub mod features;
pub mod store;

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
    store: store::Store,
    remote: features::remote::RemoteService,
}

impl Core {
    /// Cœur avec les fonctionnalités intégrées.
    pub fn new(hal: Hal) -> Self {
        Self::with_data_dir(hal, store::default_data_dir())
    }

    /// Cœur avec un dossier de données choisi (tests).
    pub fn with_data_dir(hal: Hal, data_dir: std::path::PathBuf) -> Self {
        let mut features = FeatureRegistry::new();
        features::register_builtin(&mut features)
            .expect("les fonctionnalités intégrées ont des identifiants uniques");
        Self::with_features_in(hal, features, data_dir)
    }

    /// Cœur avec un registre fourni (tests, builds allégés).
    pub fn with_features(hal: Hal, features: FeatureRegistry) -> Self {
        Self::with_features_in(hal, features, store::default_data_dir())
    }

    fn with_features_in(hal: Hal, features: FeatureRegistry, data_dir: std::path::PathBuf) -> Self {
        let remote = features::remote::RemoteService::new(hal.ir(), &data_dir);
        let store = store::Store::open(data_dir);
        Self {
            hal,
            features,
            store,
            remote,
        }
    }

    pub fn store(&self) -> &store::Store {
        &self.store
    }

    pub fn remote(&self) -> &features::remote::RemoteService {
        &self.remote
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
        let core = Core::with_data_dir(
            Hal::new(HalKind::Mock),
            std::env::temp_dir().join("mjqbe-core-test"),
        );
        let info = core.info();
        assert_eq!(info.name, "MJQbe");
        assert_eq!(info.hal, HalKind::Mock);
        assert!(!info.version.is_empty());
    }

    #[test]
    fn builtin_features_are_registered() {
        let core = Core::with_data_dir(
            Hal::new(HalKind::Mock),
            std::env::temp_dir().join("mjqbe-core-test"),
        );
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
