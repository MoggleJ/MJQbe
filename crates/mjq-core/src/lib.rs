//! Cœur métier de MJQbe.
//!
//! Pour l'instant (jalon M0) : informations sur l'application et accès à la
//! couche matériel. La base SQLite, les comptes et le catalogue arrivent aux
//! jalons suivants (issue #6 et après).

pub mod accounts;
pub mod activity;
pub mod catalog;
pub mod catalog_admin;
pub mod clock;
pub mod control;
pub mod db;
pub mod devices;
pub mod feature;
pub mod features;
pub mod majordome;
pub mod store;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use db::{Db, DbResult};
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
    /// Services partagés créés à la demande (voir [`Core::service`]).
    services: std::sync::Mutex<
        std::collections::HashMap<std::any::TypeId, Arc<dyn std::any::Any + Send + Sync>>,
    >,
    hal: Hal,
    features: FeatureRegistry,
    db: Arc<Db>,
    store: store::Store,
    remote: features::remote::RemoteService,
}

/// Nom du fichier de base dans le dossier de données.
pub const DB_FILE_NAME: &str = "mjqbe.sqlite3";

/// Dossier de données : `MJQ_DATA_DIR`, sinon `$XDG_DATA_HOME/mjqbe`, sinon
/// `~/.local/share/mjqbe`, sinon `./mjqbe-data`.
pub fn data_dir() -> PathBuf {
    let var = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    var("MJQ_DATA_DIR")
        .or_else(|| var("XDG_DATA_HOME").map(|d| d.join("mjqbe")))
        .or_else(|| var("HOME").map(|d| d.join(".local/share/mjqbe")))
        .unwrap_or_else(|| PathBuf::from("mjqbe-data"))
}

impl Core {
    /// Cœur avec les fonctionnalités intégrées, sur une base en mémoire.
    pub fn new(hal: Hal) -> Self {
        Self::with_data_dir(hal, data_dir())
    }

    /// Comme [`Core::new`], avec un dossier de données choisi (tests).
    pub fn with_data_dir(hal: Hal, data_dir: PathBuf) -> Self {
        let mut features = FeatureRegistry::new();
        features::register_builtin(&mut features)
            .expect("les fonctionnalités intégrées ont des identifiants uniques");
        let db = Db::open_in_memory().expect("SQLite en mémoire");
        db::seed_sample_catalog(&db.conn()).expect("catalogue d'exemple");
        Self::build(hal, features, db, data_dir)
    }

    /// Cœur avec un registre fourni (tests, builds allégés) et une base en
    /// mémoire pré-remplie du catalogue d'exemple.
    pub fn with_features(hal: Hal, features: FeatureRegistry) -> Self {
        let db = Db::open_in_memory().expect("SQLite en mémoire");
        db::seed_sample_catalog(&db.conn()).expect("catalogue d'exemple");
        Self::build(hal, features, db, data_dir())
    }

    /// Cœur sur la base du fichier `path` : créée et migrée au premier
    /// lancement, catalogue d'exemple inséré seulement si elle est vide.
    /// Les réglages et la télécommande vivent dans le même dossier.
    pub fn open(hal: Hal, path: &Path) -> DbResult<Self> {
        let dir = path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .map(Path::to_path_buf);
        if let Some(dir) = &dir {
            std::fs::create_dir_all(dir).map_err(db::DbError::Io)?;
        }
        let db = Db::open(path)?;
        db::seed_sample_catalog(&db.conn())?;
        let mut features = FeatureRegistry::new();
        features::register_builtin(&mut features)
            .expect("les fonctionnalités intégrées ont des identifiants uniques");
        Ok(Self::build(hal, features, db, dir.unwrap_or_else(data_dir)))
    }

    fn build(hal: Hal, features: FeatureRegistry, db: Db, data_dir: PathBuf) -> Self {
        let remote = features::remote::RemoteService::new(hal.ir(), &data_dir);
        let store = store::Store::open(data_dir);
        Self {
            services: Default::default(),
            hal,
            features,
            db: Arc::new(db),
            store,
            remote,
        }
    }

    /// Réglages simples (provisoire, voir `store`).
    pub fn store(&self) -> &store::Store {
        &self.store
    }

    pub fn remote(&self) -> &features::remote::RemoteService {
        &self.remote
    }

    pub fn db(&self) -> &Db {
        &self.db
    }

    /// Poignée partagée sur la base (services de comptes, admin, Majordome).
    /// Service partagé unique par type `T`, créé au premier appel. Sert aux
    /// couches qui vivent au-dessus du cœur (l'API garde ainsi un seul état
    /// pour l'écoute locale et l'écoute LAN).
    pub fn service<T: Send + Sync + 'static>(&self, init: impl FnOnce() -> T) -> Arc<T> {
        let mut map = self.services.lock().unwrap_or_else(|e| e.into_inner());
        let any = map
            .entry(std::any::TypeId::of::<T>())
            .or_insert_with(|| Arc::new(init()))
            .clone();
        any.downcast::<T>().expect("type de service cohérent")
    }

    pub fn db_handle(&self) -> Arc<Db> {
        self.db.clone()
    }

    /// Catalogue d'apps (activées) et catégories globales.
    pub fn catalog(&self) -> Result<catalog::Catalog, rusqlite::Error> {
        catalog::load(&self.db.conn())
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

    /// PS4 trouvées sur le réseau, avec l'état de leur mise à jour système.
    /// Bloque environ une seconde (écoute des réponses) : à appeler hors du
    /// fil asynchrone.
    pub fn ps4_status(&self) -> Result<Vec<devices::Ps4Status>, mjq_hal::HalError> {
        let latest = devices::LatestVersion::embedded();
        let now = devices::now_secs();
        Ok(self
            .hal
            .ps4()
            .discover()?
            .iter()
            .map(|reading| devices::evaluate(reading, &latest, now))
            .collect())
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

    #[test]
    fn first_start_creates_database_and_keeps_data() {
        let dir = std::env::temp_dir().join(format!("mjq-core-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("sub").join(DB_FILE_NAME);

        let core = Core::open(Hal::new(HalKind::Mock), &path).unwrap();
        assert_eq!(core.catalog().unwrap().apps.len(), 10);
        core.db()
            .conn()
            .execute("UPDATE apps SET enabled = 0 WHERE id = 'github'", [])
            .unwrap();
        drop(core);

        // Second lancement : rien n'est réinséré, les changements sont gardés.
        let core = Core::open(Hal::new(HalKind::Mock), &path).unwrap();
        assert_eq!(core.catalog().unwrap().apps.len(), 9);
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
