//! Association du Majordome (code à 6 chiffres), jetons par client et limite
//! de débit. Voir `docs/06-api-majordome.md`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::accounts::{random_hex, token_hash};
use crate::activity::{ActivityLog, Source};
use crate::clock::Clock;
use crate::db::Db;

pub const PAIRING_TTL_SECS: i64 = 5 * 60;
pub const PAIRING_MAX_TRIES: u32 = 5;
pub const RATE_LIMIT_PER_SEC: u32 = 10;
/// Un Majordome sans appel depuis ce délai est « injoignable » (rouge).
pub const STALE_SECS: i64 = 15 * 60;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MajordomeError {
    #[error("aucune association en cours")]
    NoPairing,
    #[error("code invalide")]
    BadCode,
    #[error("code annulé : trop d'essais")]
    Cancelled,
    #[error("nom de client invalide")]
    BadName,
    #[error("jeton absent ou révoqué")]
    Unauthorized,
    #[error("introuvable")]
    NotFound,
    #[error("erreur interne : {0}")]
    Internal(String),
}

impl From<rusqlite::Error> for MajordomeError {
    fn from(e: rusqlite::Error) -> Self {
        MajordomeError::Internal(e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PairingCode {
    pub code: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Paired {
    pub id: String,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MajordomeClient {
    pub id: String,
    pub name: String,
    pub paired_at: Option<String>,
    pub last_seen: Option<String>,
    /// `ok` ou `unreachable`.
    pub status: &'static str,
}

struct Pairing {
    code: String,
    expires: i64,
    tries: u32,
}

#[derive(Clone)]
pub struct Majordome {
    db: Arc<Db>,
    clock: Clock,
    log: ActivityLog,
    pairing: Arc<Mutex<Option<Pairing>>>,
    /// client → (seconde Unix, appels dans cette seconde)
    rate: Arc<Mutex<HashMap<String, (i64, u32)>>>,
}

fn six_digits() -> String {
    format!("{:06}", crate::accounts::rand_u32() % 1_000_000)
}

impl Majordome {
    pub fn new(db: Arc<Db>, clock: Clock, log: ActivityLog) -> Self {
        Self {
            db,
            clock,
            log,
            pairing: Arc::new(Mutex::new(None)),
            rate: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Affiche un nouveau code (remplace le précédent), valable 5 minutes.
    pub fn start_pairing(&self, actor: Option<&str>) -> PairingCode {
        let code = six_digits();
        let expires = self.clock.now() + PAIRING_TTL_SECS;
        *self.pairing.lock().unwrap_or_else(|e| e.into_inner()) = Some(Pairing {
            code: code.clone(),
            expires,
            tries: 0,
        });
        self.log
            .record(actor, "majordome_pairing_started", "", Source::System);
        PairingCode {
            code,
            expires_at: crate::db::iso_from_unix(expires),
        }
    }

    /// Échange le code contre un jeton propre à ce client.
    pub fn pair(&self, code: &str, client_name: &str) -> Result<Paired, MajordomeError> {
        let name = client_name.trim();
        if name.is_empty() || name.chars().count() > 60 {
            return Err(MajordomeError::BadName);
        }
        {
            let mut slot = self.pairing.lock().unwrap_or_else(|e| e.into_inner());
            let Some(p) = slot.as_mut() else {
                return Err(MajordomeError::NoPairing);
            };
            if p.expires <= self.clock.now() {
                *slot = None;
                return Err(MajordomeError::NoPairing);
            }
            // Comparaison sans court-circuit.
            let same = p.code.len() == code.len()
                && p.code
                    .bytes()
                    .zip(code.bytes())
                    .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                    == 0;
            if !same {
                p.tries += 1;
                let cancelled = p.tries >= PAIRING_MAX_TRIES;
                if cancelled {
                    *slot = None;
                }
                drop(slot);
                self.log
                    .record(None, "majordome_pairing_failed", name, Source::Majordome);
                return Err(if cancelled {
                    MajordomeError::Cancelled
                } else {
                    MajordomeError::BadCode
                });
            }
            *slot = None; // code à usage unique
        }
        let token = format!("mjq_{}", random_hex(32));
        let id = format!("maj_{}", random_hex(6));
        let now = self.clock.now_iso();
        self.db.conn().execute(
            "INSERT INTO integrations(id,kind,name,token_hash,paired_at,last_seen,status)
             VALUES (?1,'majordome',?2,?3,?4,?4,'ok')",
            params![id, name, token_hash(&token), now],
        )?;
        self.log
            .record(None, "majordome_paired", name, Source::Majordome);
        Ok(Paired { id, token })
    }

    /// Valide un jeton Bearer et note le dernier signe de vie.
    pub fn authenticate(&self, token: &str) -> Result<(String, String), MajordomeError> {
        if !token.starts_with("mjq_") {
            return Err(MajordomeError::Unauthorized);
        }
        let row: Option<(String, String)> = self
            .db
            .conn()
            .query_row(
                "SELECT id,name FROM integrations WHERE kind='majordome' AND token_hash=?1",
                [token_hash(token)],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (id, name) = row.ok_or(MajordomeError::Unauthorized)?;
        self.db.conn().execute(
            "UPDATE integrations SET last_seen=?2 WHERE id=?1",
            params![id, self.clock.now_iso()],
        )?;
        Ok((id, name))
    }

    /// Limite : 10 requêtes par seconde et par client. `false` = refusé (429).
    pub fn allow_request(&self, client_id: &str) -> bool {
        let now = self.clock.now();
        let mut m = self.rate.lock().unwrap_or_else(|e| e.into_inner());
        m.retain(|_, (sec, _)| *sec >= now - 1);
        let e = m.entry(client_id.to_string()).or_insert((now, 0));
        if e.0 != now {
            *e = (now, 0);
        }
        e.1 += 1;
        e.1 <= RATE_LIMIT_PER_SEC
    }

    pub fn list(&self) -> Result<Vec<MajordomeClient>, MajordomeError> {
        let limit = crate::db::iso_from_unix(self.clock.now() - STALE_SECS);
        let conn = self.db.conn();
        let mut stmt = conn.prepare(
            "SELECT id,name,paired_at,last_seen FROM integrations
             WHERE kind='majordome' ORDER BY paired_at",
        )?;
        let rows = stmt.query_map([], |r| {
            let last_seen: Option<String> = r.get(3)?;
            let ok = last_seen.as_deref().is_some_and(|s| s >= limit.as_str());
            Ok(MajordomeClient {
                id: r.get(0)?,
                name: r.get(1)?,
                paired_at: r.get(2)?,
                last_seen,
                status: if ok { "ok" } else { "unreachable" },
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Dissocie un client : son jeton cesse de fonctionner.
    pub fn revoke(&self, id: &str, actor: Option<&str>) -> Result<(), MajordomeError> {
        let n = self.db.conn().execute(
            "DELETE FROM integrations WHERE id=?1 AND kind='majordome'",
            [id],
        )?;
        if n == 0 {
            return Err(MajordomeError::NotFound);
        }
        self.log
            .record(actor, "majordome_revoked", id, Source::System);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    fn setup() -> (Majordome, Arc<AtomicI64>) {
        let t = Arc::new(AtomicI64::new(1_797_292_800));
        let t2 = t.clone();
        let clock = Clock::from_fn(move || t2.load(Ordering::SeqCst));
        let db = Arc::new(Db::open_in_memory().unwrap());
        let log = ActivityLog::new(db.clone(), clock.clone());
        (Majordome::new(db, clock, log), t)
    }

    #[test]
    fn pairs_with_code_once() {
        let (m, _) = setup();
        let c = m.start_pairing(None);
        assert_eq!(c.code.len(), 6);
        let p = m.pair(&c.code, "Majordome salon").unwrap();
        assert!(p.token.starts_with("mjq_"));
        assert_eq!(m.authenticate(&p.token).unwrap().1, "Majordome salon");
        assert_eq!(m.pair(&c.code, "Autre"), Err(MajordomeError::NoPairing));
    }

    #[test]
    fn five_wrong_codes_cancel_pairing() {
        let (m, _) = setup();
        let c = m.start_pairing(None);
        let wrong = if c.code == "000000" {
            "111111"
        } else {
            "000000"
        };
        for _ in 0..4 {
            assert_eq!(m.pair(wrong, "x"), Err(MajordomeError::BadCode));
        }
        assert_eq!(m.pair(wrong, "x"), Err(MajordomeError::Cancelled));
        assert_eq!(m.pair(&c.code, "x"), Err(MajordomeError::NoPairing));
    }

    #[test]
    fn code_expires_after_five_minutes() {
        let (m, t) = setup();
        let c = m.start_pairing(None);
        t.fetch_add(301, Ordering::SeqCst);
        assert_eq!(m.pair(&c.code, "x"), Err(MajordomeError::NoPairing));
    }

    #[test]
    fn revoked_token_is_refused_and_token_not_stored_clear() {
        let (m, _) = setup();
        let c = m.start_pairing(None);
        let p = m.pair(&c.code, "Maj").unwrap();
        let stored: String =
            m.db.conn()
                .query_row("SELECT token_hash FROM integrations", [], |r| r.get(0))
                .unwrap();
        assert_ne!(stored, p.token);
        m.revoke(&p.id, None).unwrap();
        assert_eq!(m.authenticate(&p.token), Err(MajordomeError::Unauthorized));
        assert_eq!(m.revoke(&p.id, None), Err(MajordomeError::NotFound));
    }

    #[test]
    fn rate_limit_is_ten_per_second() {
        let (m, t) = setup();
        for _ in 0..10 {
            assert!(m.allow_request("a"));
        }
        assert!(!m.allow_request("a"));
        assert!(m.allow_request("b"));
        t.fetch_add(1, Ordering::SeqCst);
        assert!(m.allow_request("a"));
    }

    #[test]
    fn status_turns_unreachable_when_silent() {
        let (m, t) = setup();
        let c = m.start_pairing(None);
        m.pair(&c.code, "Maj").unwrap();
        assert_eq!(m.list().unwrap()[0].status, "ok");
        t.fetch_add(STALE_SECS + 1, Ordering::SeqCst);
        assert_eq!(m.list().unwrap()[0].status, "unreachable");
    }

    #[test]
    fn nothing_configured_means_empty_list() {
        let (m, _) = setup();
        assert!(m.list().unwrap().is_empty());
    }
}
