//! Base SQLite unique (mode WAL) et migrations versionnées.
//!
//! La version du schéma est stockée dans `PRAGMA user_version`. Les migrations
//! sont des fichiers `.sql` embarqués dans le binaire (`migrations/`).

mod backup;
mod backup_crypto;
mod seed;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

pub use backup_crypto::MIN_PASSPHRASE_CHARS;
pub use seed::seed_sample_catalog;

/// Migrations dans l'ordre. Ne jamais modifier une migration publiée : en
/// ajouter une nouvelle.
const MIGRATIONS: &[&str] = &[
    include_str!("../../migrations/0001_init.sql"),
    include_str!("../../migrations/0002_catalogue_logos.sql"),
];

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("erreur SQLite : {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("dossier de données inaccessible : {0}")]
    Io(std::io::Error),
    #[error("la base est plus récente que cette version de MJQbe (schéma {found}, connu {known})")]
    TooNew { found: usize, known: usize },
    #[error("fichier de sauvegarde refusé : {0}")]
    InvalidBackup(String),
    #[error("le fichier de sauvegarde existe déjà : {0}")]
    BackupExists(String),
}

pub type DbResult<T> = Result<T, DbError>;

/// Accès partagé à la base (une connexion protégée par un verrou : suffisant
/// et léger pour un hub domestique).
pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    /// Ouvre (et migre) la base du fichier donné, créée si besoin.
    pub fn open(path: &Path) -> DbResult<Self> {
        Self::from_connection(Connection::open(path)?, true)
    }

    /// Base en mémoire (tests).
    pub fn open_in_memory() -> DbResult<Self> {
        Self::from_connection(Connection::open_in_memory()?, false)
    }

    fn from_connection(conn: Connection, wal: bool) -> DbResult<Self> {
        if wal {
            conn.pragma_update(None, "journal_mode", "WAL")?;
        }
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Verrouille la connexion. Un verrou empoisonné reste utilisable : SQLite
    /// garde la cohérence des transactions.
    pub fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Version actuelle du schéma.
    pub fn schema_version(&self) -> DbResult<usize> {
        schema_version(&self.conn())
    }
}

fn schema_version(conn: &Connection) -> DbResult<usize> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? as usize)
}

fn migrate(conn: &Connection) -> DbResult<()> {
    let current = schema_version(conn)?;
    if current > MIGRATIONS.len() {
        return Err(DbError::TooNew {
            found: current,
            known: MIGRATIONS.len(),
        });
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

/// Date UTC courante au format ISO 8601 (`2026-12-18T10:00:00Z`).
pub fn now_iso() -> String {
    iso_from_unix(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0),
    )
}

/// Convertit un horodatage Unix en ISO 8601 UTC (algorithme de Hinnant).
pub fn iso_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_fresh_database() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len());
        let n: i64 = db
            .conn()
            .query_row("SELECT count(*) FROM system_settings", [], |r| r.get(0))
            .unwrap();
        assert!(n >= 10);
    }

    #[test]
    fn migration_is_idempotent_on_file() {
        let dir = std::env::temp_dir().join(format!("mjq-db-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.db");
        drop(Db::open(&path).unwrap());
        let db = Db::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn newer_database_is_refused() {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", 99i64).unwrap();
        assert!(matches!(
            Db::from_connection(conn, false),
            Err(DbError::TooNew { .. })
        ));
    }

    #[test]
    fn deleting_a_category_unsets_app_links() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn();
        c.execute_batch(
            "INSERT INTO users(id,name,role,created_at) VALUES('u1','A','user','x');
             INSERT INTO apps(id,name,type,target) VALUES('a1','App','web','https://x');
             INSERT INTO user_categories(id,user_id,name) VALUES('c1','u1','Jeux');
             INSERT INTO user_app_category VALUES('u1','a1','c1');
             DELETE FROM user_categories WHERE id='c1';",
        )
        .unwrap();
        let cat: Option<String> = c
            .query_row("SELECT category_id FROM user_app_category", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(cat, None);
    }

    #[test]
    fn deleting_an_app_keeps_usage_history() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn();
        c.execute_batch(
            "INSERT INTO apps(id,name,type,target) VALUES('a1','App','web','https://x');
             INSERT INTO usage_sessions(id,app_id,screen,started_at) VALUES('s1','a1','tv','x');
             DELETE FROM apps WHERE id='a1';",
        )
        .unwrap();
        let n: i64 = c
            .query_row("SELECT count(*) FROM usage_sessions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn iso_dates() {
        assert_eq!(iso_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_from_unix(1_797_292_800), "2026-12-15T00:00:00Z");
    }
}
