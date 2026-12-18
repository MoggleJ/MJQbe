//! Dossier de données et petits réglages persistants.
//!
//! Temporaire en attendant la base SQLite (#6) : un fichier
//! `settings.json` (clé → valeur JSON) dans le dossier de données. Les
//! réglages migreront vers la table `system_settings`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::Value;

/// Variable qui force le dossier de données.
pub const DATA_DIR_ENV: &str = "MJQ_DATA_DIR";
const SETTINGS_FILE: &str = "settings.json";

/// Dossier de données : `MJQ_DATA_DIR`, sinon `$XDG_DATA_HOME/mjqbe`, sinon
/// `~/.local/share/mjqbe`, sinon `./mjqbe-data`.
pub fn default_data_dir() -> PathBuf {
    let env = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    if let Some(dir) = env(DATA_DIR_ENV) {
        return dir.into();
    }
    if let Some(dir) = env("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("mjqbe");
    }
    if let Some(home) = env("HOME") {
        return PathBuf::from(home).join(".local/share/mjqbe");
    }
    PathBuf::from("mjqbe-data")
}

/// Réglages clé → valeur, écrits à chaque changement.
pub struct Store {
    dir: PathBuf,
    values: Mutex<BTreeMap<String, Value>>,
}

impl Store {
    /// Ouvre le dossier (créé à la première écriture). Un fichier illisible
    /// donne des réglages vides : le hub démarre toujours.
    pub fn open(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        let values = std::fs::read_to_string(dir.join(SETTINGS_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            dir,
            values: Mutex::new(values),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn get(&self, key: &str) -> Option<Value> {
        self.values.lock().ok()?.get(key).cloned()
    }

    pub fn get_bool(&self, key: &str) -> bool {
        self.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// Enregistre une valeur (écriture atomique : fichier temporaire puis renommage).
    pub fn set(&self, key: &str, value: Value) -> std::io::Result<()> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| std::io::Error::other("verrou empoisonné"))?;
        values.insert(key.to_owned(), value);
        let text = serde_json::to_string_pretty(&*values).map_err(std::io::Error::other)?;
        write_atomic(&self.dir.join(SETTINGS_FILE), text.as_bytes())
    }
}

/// Écrit un fichier sans jamais laisser de version à moitié écrite.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Dossier temporaire propre à un test.
    pub fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mjqbe-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn persists_values() {
        let dir = temp_dir("store");
        let store = Store::open(&dir);
        assert!(!store.get_bool("wizard_done"));
        store.set("wizard_done", Value::Bool(true)).unwrap();
        assert!(Store::open(&dir).get_bool("wizard_done"));
        std::fs::write(dir.join(SETTINGS_FILE), "{cassé").unwrap();
        assert!(!Store::open(&dir).get_bool("wizard_done"));
    }
}
