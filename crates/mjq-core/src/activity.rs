//! Journal d'activité (connexions, échecs de PIN, changements admin, appels
//! Majordome). Rétention 90 jours, export CSV, réservé aux admins côté API.

use std::sync::Arc;

use rusqlite::{ToSql, params_from_iter};
use serde::Serialize;

use crate::clock::Clock;
use crate::db::{Db, DbResult, iso_from_unix};

/// Durée de conservation du journal.
pub const RETENTION_DAYS: i64 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Mjtv,
    Mjdesktop,
    Lan,
    Majordome,
    System,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Mjtv => "mjtv",
            Source::Mjdesktop => "mjdesktop",
            Source::Lan => "lan",
            Source::Majordome => "majordome",
            Source::System => "system",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LogEntry {
    pub id: i64,
    pub at: String,
    pub user_id: Option<String>,
    pub action: String,
    pub detail: String,
    pub source: String,
}

/// Filtres de consultation (tous facultatifs).
#[derive(Debug, Clone, Default)]
pub struct LogFilter {
    pub user_id: Option<String>,
    pub action: Option<String>,
    /// Borne basse incluse, ISO 8601.
    pub from: Option<String>,
    /// Borne haute exclue, ISO 8601.
    pub to: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Clone)]
pub struct ActivityLog {
    db: Arc<Db>,
    clock: Clock,
}

impl ActivityLog {
    pub fn new(db: Arc<Db>, clock: Clock) -> Self {
        Self { db, clock }
    }

    /// Ajoute un événement. Une erreur d'écriture du journal ne doit jamais
    /// faire échouer l'action elle-même : elle est ignorée.
    pub fn record(&self, user_id: Option<&str>, action: &str, detail: &str, source: Source) {
        let _ = self.db.conn().execute(
            "INSERT INTO activity_log(at,user_id,action,detail,source) VALUES (?1,?2,?3,?4,?5)",
            rusqlite::params![
                self.clock.now_iso(),
                user_id,
                action,
                detail,
                source.as_str()
            ],
        );
    }

    /// Entrées les plus récentes d'abord.
    pub fn query(&self, filter: &LogFilter) -> DbResult<Vec<LogEntry>> {
        let mut sql =
            String::from("SELECT id,at,user_id,action,detail,source FROM activity_log WHERE 1=1");
        let mut args: Vec<&dyn ToSql> = Vec::new();
        if let Some(v) = &filter.user_id {
            sql.push_str(" AND user_id = ?");
            args.push(v);
        }
        if let Some(v) = &filter.action {
            sql.push_str(" AND action = ?");
            args.push(v);
        }
        if let Some(v) = &filter.from {
            sql.push_str(" AND at >= ?");
            args.push(v);
        }
        if let Some(v) = &filter.to {
            sql.push_str(" AND at < ?");
            args.push(v);
        }
        sql.push_str(&format!(
            " ORDER BY id DESC LIMIT {}",
            filter.limit.unwrap_or(500).min(10_000)
        ));
        let conn = self.db.conn();
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(args), |r| {
            Ok(LogEntry {
                id: r.get(0)?,
                at: r.get(1)?,
                user_id: r.get(2)?,
                action: r.get(3)?,
                detail: r.get(4)?,
                source: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Supprime les entrées de plus de 90 jours. Renvoie le nombre supprimé.
    pub fn purge_old(&self) -> DbResult<usize> {
        let limit = iso_from_unix(self.clock.now() - RETENTION_DAYS * 86_400);
        Ok(self
            .db
            .conn()
            .execute("DELETE FROM activity_log WHERE at < ?1", [limit])?)
    }

    /// Export CSV (UTF-8 avec BOM, séparateur `;`, ouvrable dans un tableur
    /// français). Protège contre l'injection de formules.
    pub fn export_csv(&self, filter: &LogFilter) -> DbResult<String> {
        let mut out = String::from("\u{feff}date;utilisateur;action;detail;source\r\n");
        for e in self.query(filter)?.into_iter().rev() {
            let row = [
                e.at,
                e.user_id.unwrap_or_default(),
                e.action,
                e.detail,
                e.source,
            ];
            let cells: Vec<String> = row.iter().map(|c| csv_cell(c)).collect();
            out.push_str(&cells.join(";"));
            out.push_str("\r\n");
        }
        Ok(out)
    }
}

fn csv_cell(value: &str) -> String {
    let mut v = value.to_string();
    if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        v.insert(0, '\'');
    }
    if v.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    fn setup() -> (ActivityLog, Arc<AtomicI64>) {
        let t = Arc::new(AtomicI64::new(1_797_292_800));
        let t2 = t.clone();
        let log = ActivityLog::new(
            Arc::new(Db::open_in_memory().unwrap()),
            Clock::from_fn(move || t2.load(Ordering::SeqCst)),
        );
        (log, t)
    }

    #[test]
    fn records_and_filters() {
        let (log, _) = setup();
        log.record(Some("u1"), "login", "", Source::Mjtv);
        log.record(Some("u2"), "pin_failed", "profil", Source::Mjtv);
        let all = log.query(&LogFilter::default()).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].action, "pin_failed");
        let f = LogFilter {
            user_id: Some("u1".into()),
            ..Default::default()
        };
        assert_eq!(log.query(&f).unwrap().len(), 1);
    }

    #[test]
    fn purges_after_90_days() {
        let (log, t) = setup();
        log.record(None, "old", "", Source::System);
        t.fetch_add(91 * 86_400, Ordering::SeqCst);
        log.record(None, "new", "", Source::System);
        assert_eq!(log.purge_old().unwrap(), 1);
        let left = log.query(&LogFilter::default()).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].action, "new");
    }

    #[test]
    fn csv_is_escaped_and_formula_safe() {
        let (log, _) = setup();
        log.record(None, "a", "=cmd;\"x\"", Source::Lan);
        let csv = log.export_csv(&LogFilter::default()).unwrap();
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("\"'=cmd;\"\"x\"\"\""));
    }
}
