//! Sauvegarde et restauration de la base (utilisateurs, catégories, apps, réglages…).
//!
//! La sauvegarde est un fichier SQLite autonome. La restauration vérifie le
//! fichier avant de toucher à la base en service : un mauvais fichier ne
//! remplace jamais les données.

use std::path::Path;

use rusqlite::backup::Backup;
use rusqlite::{Connection, OpenFlags};

use super::{Db, DbError, DbResult, MIGRATIONS, migrate, schema_version};

/// Tables qui prouvent qu'un fichier est une base MJQbe.
const REQUIRED_TABLES: &[&str] = &["users", "apps", "default_categories", "system_settings"];

impl Db {
    /// Écrit une copie cohérente de la base dans `dest` (même si la base est
    /// en cours d'utilisation). Refuse d'écraser un fichier existant.
    pub fn backup_to(&self, dest: &Path) -> DbResult<()> {
        if dest.exists() {
            return Err(DbError::BackupExists(dest.display().to_string()));
        }
        let path = dest
            .to_str()
            .ok_or_else(|| DbError::InvalidBackup("chemin non UTF-8".into()))?;
        self.conn().execute("VACUUM INTO ?1", [path])?;
        Ok(())
    }

    /// Remplace tout le contenu de la base par celui de `src`, après contrôle.
    /// Une sauvegarde d'un schéma plus ancien est migrée ; une sauvegarde plus
    /// récente que cette version de MJQbe est refusée. À faire précéder d'une
    /// sauvegarde de l'état actuel (`backup_to`).
    pub fn restore_from(&self, src: &Path) -> DbResult<()> {
        let source = Connection::open_with_flags(
            src,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| DbError::InvalidBackup(e.to_string()))?;
        check_backup(&source)?;

        let mut conn = self.conn();
        {
            let backup = Backup::new(&source, &mut conn)?;
            backup.run_to_completion(64, std::time::Duration::ZERO, None)?;
        }
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&conn)
    }
}

fn check_backup(source: &Connection) -> DbResult<()> {
    let invalid = |msg: String| DbError::InvalidBackup(msg);
    let integrity: String = source
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| invalid(format!("fichier illisible ({e})")))?;
    if integrity != "ok" {
        return Err(invalid(format!(
            "contrôle d'intégrité échoué ({integrity})"
        )));
    }
    let version = schema_version(source)?;
    if version > MIGRATIONS.len() {
        return Err(DbError::TooNew {
            found: version,
            known: MIGRATIONS.len(),
        });
    }
    for table in REQUIRED_TABLES {
        let found: i64 = source.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
            [table],
            |r| r.get(0),
        )?;
        if found == 0 {
            return Err(invalid(format!(
                "table « {table} » absente : pas une base MJQbe"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::db::seed_sample_catalog;

    /// Contenu complet de la base : toutes les tables, lignes triées.
    pub(in crate::db) fn dump(db: &Db) -> Vec<String> {
        let conn = db.conn();
        let mut tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        tables.sort();
        let mut out = Vec::new();
        for table in tables {
            let mut stmt = conn.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let cols = stmt.column_count();
            let mut rows: Vec<String> = stmt
                .query_map([], |r| {
                    let mut line = String::new();
                    for i in 0..cols {
                        let v: rusqlite::types::Value = r.get(i)?;
                        line.push_str(&format!("{v:?}|"));
                    }
                    Ok(line)
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            rows.sort();
            out.push(format!("{table}: {} lignes", rows.len()));
            out.extend(rows.into_iter().map(|r| format!("  {r}")));
        }
        out
    }

    pub(in crate::db) fn populate(db: &Db) {
        seed_sample_catalog(&db.conn()).unwrap();
        let conn = db.conn();
        conn.execute_batch(
            "INSERT INTO users(id,name,role,created_at) VALUES ('u1','Jade','admin','2026-12-18T00:00:00Z'),('u2','Léa','user','2026-12-18T00:00:00Z');
             INSERT INTO user_settings(user_id,theme,icon_size,language) VALUES ('u1','aurore','l','en');
             INSERT INTO user_categories(id,user_id,name,position) VALUES ('c1','u1','Mes films',0);
             INSERT INTO system_settings(key,value) VALUES ('latest_ps4_version','14.04');",
        )
        .unwrap();
    }

    pub(in crate::db) fn temp_file(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("mjq-backup-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&dir);
        dir
    }

    #[test]
    fn backup_then_restore_gives_identical_data() {
        let original = Db::open_in_memory().unwrap();
        populate(&original);
        let before = dump(&original);
        assert!(
            before.iter().any(|l| l.contains("Jade")),
            "jeu d'essai présent"
        );

        let file = temp_file("ok.sqlite3");
        original.backup_to(&file).unwrap();

        // Base propre (réinstallation) : vide, puis restaurée.
        let fresh = Db::open_in_memory().unwrap();
        assert_ne!(dump(&fresh), before);
        fresh.restore_from(&file).unwrap();
        assert_eq!(dump(&fresh), before);
        assert_eq!(fresh.schema_version().unwrap(), MIGRATIONS.len());
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn restore_replaces_changes_made_after_backup() {
        let db = Db::open_in_memory().unwrap();
        populate(&db);
        let before = dump(&db);
        let file = temp_file("undo.sqlite3");
        db.backup_to(&file).unwrap();
        db.conn().execute("DELETE FROM users", []).unwrap();
        db.conn().execute("DELETE FROM apps", []).unwrap();
        db.restore_from(&file).unwrap();
        assert_eq!(dump(&db), before);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn backup_refuses_to_overwrite() {
        let db = Db::open_in_memory().unwrap();
        let file = temp_file("exists.sqlite3");
        db.backup_to(&file).unwrap();
        assert!(matches!(db.backup_to(&file), Err(DbError::BackupExists(_))));
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn garbage_file_never_touches_the_database() {
        let db = Db::open_in_memory().unwrap();
        populate(&db);
        let before = dump(&db);
        let file = temp_file("garbage.sqlite3");
        std::fs::write(&file, b"ceci n'est pas une base de donnees").unwrap();
        assert!(matches!(
            db.restore_from(&file),
            Err(DbError::InvalidBackup(_))
        ));
        assert_eq!(dump(&db), before);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn foreign_sqlite_file_is_refused() {
        let file = temp_file("foreign.sqlite3");
        Connection::open(&file)
            .unwrap()
            .execute_batch("CREATE TABLE notes(x); INSERT INTO notes VALUES (1);")
            .unwrap();
        let db = Db::open_in_memory().unwrap();
        let err = db.restore_from(&file).unwrap_err();
        assert!(err.to_string().contains("pas une base MJQbe"), "{err}");
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn newer_schema_is_refused() {
        let src = Db::open_in_memory().unwrap();
        let file = temp_file("newer.sqlite3");
        src.backup_to(&file).unwrap();
        Connection::open(&file)
            .unwrap()
            .pragma_update(None, "user_version", (MIGRATIONS.len() + 5) as i64)
            .unwrap();
        let db = Db::open_in_memory().unwrap();
        assert!(matches!(
            db.restore_from(&file),
            Err(DbError::TooNew { .. })
        ));
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn older_schema_is_migrated_after_restore() {
        // Sauvegarde au schéma 1 : restaurée puis migrée jusqu'au schéma courant.
        let file = temp_file("older.sqlite3");
        {
            let conn = Connection::open(&file).unwrap();
            conn.execute_batch(MIGRATIONS[0]).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            conn.execute(
                "INSERT INTO users(id,name,role,created_at) VALUES ('u1','Jade','admin','2026-12-18T00:00:00Z')",
                [],
            )
            .unwrap();
        }
        let db = Db::open_in_memory().unwrap();
        db.restore_from(&file).unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len());
        let name: String = db
            .conn()
            .query_row("SELECT name FROM users WHERE id='u1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(name, "Jade");
        std::fs::remove_file(&file).unwrap();
    }
}
