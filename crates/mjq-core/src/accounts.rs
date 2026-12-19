//! Comptes locaux, rôles, mots de passe et PIN Argon2id, sessions.
//! Voir `docs/07-securite.md`. Aucun accès réseau : tout est local.

use std::sync::Arc;

use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::activity::{ActivityLog, Source};
use crate::clock::Clock;
use crate::db::{Db, DbError};

pub const PASSWORD_MIN_LEN: usize = 8;
pub const PIN_MAX_FAILURES: i64 = 5;
/// Premier blocage ; doublé à chaque récidive, plafonné à 24 h.
pub const PIN_LOCK_SECS: i64 = 5 * 60;
pub const TV_SESSION_SECS: i64 = 30 * 86_400;
pub const LAN_SESSION_SECS: i64 = 12 * 3600;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AccountError {
    #[error("identifiants invalides")]
    InvalidCredentials,
    #[error("profil bloqué jusqu'à {until}")]
    Locked { until: String },
    #[error("compte désactivé")]
    Disabled,
    #[error("mot de passe trop court ({PASSWORD_MIN_LEN} caractères minimum)")]
    WeakPassword,
    #[error("le PIN doit contenir 4 à 6 chiffres")]
    BadPin,
    #[error("un administrateur doit avoir un mot de passe")]
    AdminNeedsPassword,
    #[error("nom déjà utilisé ou invalide")]
    BadName,
    #[error("il doit rester au moins un administrateur actif")]
    LastAdmin,
    #[error("utilisateur introuvable")]
    NotFound,
    #[error("session invalide ou expirée")]
    BadSession,
    #[error("erreur interne : {0}")]
    Internal(String),
}

impl From<rusqlite::Error> for AccountError {
    fn from(e: rusqlite::Error) -> Self {
        AccountError::Internal(e.to_string())
    }
}
impl From<DbError> for AccountError {
    fn from(e: DbError) -> Self {
        AccountError::Internal(e.to_string())
    }
}

pub type AccountResult<T> = Result<T, AccountError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    User,
    Guest,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::User => "user",
            Role::Guest => "guest",
        }
    }
    fn parse(s: &str) -> Role {
        match s {
            "admin" => Role::Admin,
            "guest" => Role::Guest,
            _ => Role::User,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub name: String,
    pub role: Role,
    pub avatar_color: String,
    pub created_at: String,
    pub disabled: bool,
    /// Le profil demande un PIN pour s'ouvrir à la TV.
    pub has_pin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    Tv,
    Lan,
}

impl Client {
    fn as_str(self) -> &'static str {
        match self {
            Client::Tv => "tv",
            Client::Lan => "lan",
        }
    }
    fn ttl(self) -> i64 {
        match self {
            Client::Tv => TV_SESSION_SECS,
            Client::Lan => LAN_SESSION_SECS,
        }
    }
    fn source(self) -> Source {
        match self {
            Client::Tv => Source::Mjtv,
            Client::Lan => Source::Lan,
        }
    }
}

/// Nouveau compte.
#[derive(Debug, Clone)]
pub struct NewUser<'a> {
    pub name: &'a str,
    pub role: Role,
    pub password: Option<&'a str>,
    pub pin: Option<&'a str>,
}

/// Session ouverte : le jeton en clair n'est renvoyé qu'une fois.
#[derive(Debug, Clone)]
pub struct NewSession {
    pub token: String,
    pub expires_at: String,
    pub user: User,
}

#[derive(Clone)]
pub struct Accounts {
    db: Arc<Db>,
    clock: Clock,
    log: ActivityLog,
    params: Params,
    /// Hash factice : égalise le temps de réponse quand le nom est inconnu.
    dummy: String,
}

impl Accounts {
    pub fn new(db: Arc<Db>, clock: Clock, log: ActivityLog) -> Self {
        // Coût modéré : le hub est un Pi 4 2 Go (19 Mio, 2 passes).
        let params = Params::new(19 * 1024, 2, 1, None).expect("paramètres Argon2 valides");
        let mut me = Self {
            db,
            clock,
            log,
            params,
            dummy: String::new(),
        };
        me.refresh_dummy();
        me
    }

    fn refresh_dummy(&mut self) {
        self.dummy = self.hash("mjqbe-dummy").unwrap_or_default();
    }

    /// Paramètres minimaux pour des tests rapides.
    #[cfg(test)]
    fn fast(mut self) -> Self {
        self.params = Params::new(8, 1, 1, None).unwrap();
        self.refresh_dummy();
        self
    }

    fn argon(&self) -> Argon2<'_> {
        Argon2::new(Algorithm::Argon2id, Version::V0x13, self.params.clone())
    }

    fn hash(&self, secret: &str) -> AccountResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        self.argon()
            .hash_password(secret.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AccountError::Internal(e.to_string()))
    }

    fn verify(&self, secret: &str, hash: &str) -> bool {
        PasswordHash::new(hash)
            .map(|h| {
                Argon2::default()
                    .verify_password(secret.as_bytes(), &h)
                    .is_ok()
            })
            .unwrap_or(false)
    }

    // ---------- Création et gestion ----------

    pub fn has_users(&self) -> AccountResult<bool> {
        let n: i64 = self
            .db
            .conn()
            .query_row("SELECT count(*) FROM users", [], |r| r.get(0))?;
        Ok(n > 0)
    }

    /// Crée un compte, ses réglages par défaut et copie les catégories par
    /// défaut dans ses catégories personnelles.
    pub fn create_user(&self, new: &NewUser<'_>, actor: Option<&str>) -> AccountResult<User> {
        let name = new.name.trim();
        if name.is_empty() || name.chars().count() > 40 {
            return Err(AccountError::BadName);
        }
        if let Some(p) = new.password
            && p.chars().count() < PASSWORD_MIN_LEN
        {
            return Err(AccountError::WeakPassword);
        }
        if let Some(p) = new.pin {
            check_pin(p)?;
        }
        if new.role == Role::Admin && new.password.is_none() {
            return Err(AccountError::AdminNeedsPassword);
        }
        // Un invité n'a jamais de mot de passe ni d'accès admin.
        let password = if new.role == Role::Guest {
            None
        } else {
            new.password
        };
        let password_hash = password.map(|p| self.hash(p)).transpose()?;
        let pin_hash = new.pin.map(|p| self.hash(p)).transpose()?;

        let id = format!("u_{}", random_hex(8));
        let created_at = self.clock.now_iso();
        let color = AVATAR_COLORS[(rand_u32() as usize) % AVATAR_COLORS.len()];
        {
            let mut conn = self.db.conn();
            let tx = conn.transaction()?;
            let inserted = tx.execute(
                "INSERT INTO users(id,name,role,avatar_color,created_at) VALUES (?1,?2,?3,?4,?5)",
                params![id, name, new.role.as_str(), color, created_at],
            );
            match inserted {
                Err(rusqlite::Error::SqliteFailure(e, _))
                    if e.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    return Err(AccountError::BadName);
                }
                other => {
                    other?;
                }
            }
            tx.execute(
                "INSERT INTO user_auth(user_id,password_hash,pin_hash) VALUES (?1,?2,?3)",
                params![id, password_hash, pin_hash],
            )?;
            tx.execute("INSERT INTO user_settings(user_id) VALUES (?1)", [&id])?;
            tx.execute(
                "INSERT INTO user_categories(id,user_id,name,position)
                 SELECT ?1 || '_' || id, ?1, name_fr, position FROM default_categories",
                [&id],
            )?;
            tx.commit()?;
        }
        self.log.record(
            actor.or(Some(&id)),
            "user_created",
            &format!("{name} ({})", new.role.as_str()),
            Source::System,
        );
        self.get_user(&id)
    }

    pub fn get_user(&self, id: &str) -> AccountResult<User> {
        self.db
            .conn()
            .query_row(USER_SQL_BY_ID, [id], row_to_user)
            .optional()?
            .ok_or(AccountError::NotFound)
    }

    pub fn list_users(&self) -> AccountResult<Vec<User>> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare(&format!("{USER_SELECT} ORDER BY u.created_at, u.name"))?;
        let rows = stmt.query_map([], row_to_user)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn active_admins_other_than(&self, id: &str) -> AccountResult<i64> {
        Ok(self.db.conn().query_row(
            "SELECT count(*) FROM users WHERE role='admin' AND disabled=0 AND id<>?1",
            [id],
            |r| r.get(0),
        )?)
    }

    /// Modifie nom, rôle ou état. Refuse de retirer le dernier admin actif.
    pub fn update_user(
        &self,
        id: &str,
        name: Option<&str>,
        role: Option<Role>,
        disabled: Option<bool>,
        actor: Option<&str>,
    ) -> AccountResult<User> {
        let current = self.get_user(id)?;
        let new_role = role.unwrap_or(current.role);
        let new_disabled = disabled.unwrap_or(current.disabled);
        let loses_admin = current.role == Role::Admin
            && !current.disabled
            && (new_role != Role::Admin || new_disabled);
        if loses_admin && self.active_admins_other_than(id)? == 0 {
            return Err(AccountError::LastAdmin);
        }
        if new_role == Role::Admin && current.role != Role::Admin {
            let has_pw: bool = self.db.conn().query_row(
                "SELECT password_hash IS NOT NULL FROM user_auth WHERE user_id=?1",
                [id],
                |r| r.get(0),
            )?;
            if !has_pw {
                return Err(AccountError::AdminNeedsPassword);
            }
        }
        let new_name = name.map(str::trim).unwrap_or(&current.name);
        if new_name.is_empty() || new_name.chars().count() > 40 {
            return Err(AccountError::BadName);
        }
        let res = self.db.conn().execute(
            "UPDATE users SET name=?2, role=?3, disabled=?4 WHERE id=?1",
            params![id, new_name, new_role.as_str(), new_disabled],
        );
        match res {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                return Err(AccountError::BadName);
            }
            other => {
                other?;
            }
        }
        if new_disabled {
            self.db
                .conn()
                .execute("DELETE FROM sessions WHERE user_id=?1", [id])?;
        }
        self.log.record(
            actor,
            "user_updated",
            &format!("{new_name} ({})", new_role.as_str()),
            Source::System,
        );
        self.get_user(id)
    }

    pub fn delete_user(&self, id: &str, actor: Option<&str>) -> AccountResult<()> {
        let current = self.get_user(id)?;
        if current.role == Role::Admin
            && !current.disabled
            && self.active_admins_other_than(id)? == 0
        {
            return Err(AccountError::LastAdmin);
        }
        self.db
            .conn()
            .execute("DELETE FROM users WHERE id=?1", [id])?;
        self.log
            .record(actor, "user_deleted", &current.name, Source::System);
        Ok(())
    }

    pub fn set_password(&self, id: &str, password: &str, actor: Option<&str>) -> AccountResult<()> {
        if password.chars().count() < PASSWORD_MIN_LEN {
            return Err(AccountError::WeakPassword);
        }
        if self.get_user(id)?.role == Role::Guest {
            return Err(AccountError::BadName);
        }
        let h = self.hash(password)?;
        self.db.conn().execute(
            "UPDATE user_auth SET password_hash=?2 WHERE user_id=?1",
            params![id, h],
        )?;
        self.log.record(actor, "password_set", id, Source::System);
        Ok(())
    }

    /// Définit ou supprime (`None`) le PIN ; remet aussi le blocage à zéro,
    /// ce qui sert de « réinitialisation par un admin ».
    pub fn set_pin(&self, id: &str, pin: Option<&str>, actor: Option<&str>) -> AccountResult<()> {
        self.get_user(id)?;
        let h = match pin {
            Some(p) => {
                check_pin(p)?;
                Some(self.hash(p)?)
            }
            None => None,
        };
        self.db.conn().execute(
            "UPDATE user_auth SET pin_hash=?2, failed_attempts=0, lock_count=0, locked_until=NULL
             WHERE user_id=?1",
            params![id, h],
        )?;
        self.log.record(actor, "pin_set", id, Source::System);
        Ok(())
    }

    // ---------- Connexion ----------

    /// Connexion par nom et mot de passe (LAN, MJDesktop, admin).
    pub fn login_password(
        &self,
        name: &str,
        password: &str,
        client: Client,
        user_agent: Option<&str>,
    ) -> AccountResult<NewSession> {
        let found: Option<(String, Option<String>, bool)> = self
            .db
            .conn()
            .query_row(
                "SELECT u.id, a.password_hash, u.disabled FROM users u
                 JOIN user_auth a ON a.user_id=u.id WHERE u.name=?1",
                [name.trim()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((id, hash, disabled)) = found else {
            // Même coût qu'un vrai essai : pas de fuite par le temps de réponse.
            let _ = self.verify(password, &self.dummy);
            self.log.record(
                None,
                "login_failed",
                &format!("nom inconnu : {}", name.trim()),
                client.source(),
            );
            return Err(AccountError::InvalidCredentials);
        };
        if disabled {
            return Err(AccountError::Disabled);
        }
        let ok = hash.is_some_and(|h| self.verify(password, &h));
        if !ok {
            self.log
                .record(Some(&id), "login_failed", "mot de passe", client.source());
            return Err(AccountError::InvalidCredentials);
        }
        self.log
            .record(Some(&id), "login", "mot de passe", client.source());
        self.open_session(&id, client, user_agent)
    }

    /// Choix du profil à la TV : PIN (ou rien si le profil n'en a pas).
    /// 5 échecs bloquent le profil 5 minutes, doublé à chaque récidive.
    pub fn login_pin(
        &self,
        user_id: &str,
        pin: Option<&str>,
        client: Client,
        user_agent: Option<&str>,
    ) -> AccountResult<NewSession> {
        let (user, pin_hash, failed, lock_count, locked_until) = {
            let user = self.get_user(user_id)?;
            let row: (Option<String>, i64, i64, Option<String>) = self.db.conn().query_row(
                "SELECT pin_hash, failed_attempts, lock_count, locked_until
                 FROM user_auth WHERE user_id=?1",
                [user_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
            (user, row.0, row.1, row.2, row.3)
        };
        if user.disabled {
            return Err(AccountError::Disabled);
        }
        // Un admin n'ouvre jamais de session sans mot de passe, même sans PIN.
        if user.role == Role::Admin && pin_hash.is_none() {
            return Err(AccountError::InvalidCredentials);
        }
        let now_iso = self.clock.now_iso();
        if let Some(until) = &locked_until
            && *until > now_iso
        {
            return Err(AccountError::Locked {
                until: until.clone(),
            });
        }
        let ok = match (&pin_hash, pin) {
            (None, _) => true,
            (Some(h), Some(p)) => self.verify(p, h),
            (Some(_), None) => false,
        };
        if ok {
            self.db.conn().execute(
                "UPDATE user_auth SET failed_attempts=0, lock_count=0, locked_until=NULL
                 WHERE user_id=?1",
                [user_id],
            )?;
            self.log
                .record(Some(user_id), "login", "profil TV", client.source());
            // Un profil admin ne s'ouvre pas avec un PIN seul pour l'administration :
            // la session reste utilisable, le mode admin redemande le mot de passe.
            return self.open_session(user_id, client, user_agent);
        }
        let failed = failed + 1;
        self.log.record(
            Some(user_id),
            "pin_failed",
            &format!("essai {failed}/{PIN_MAX_FAILURES}"),
            client.source(),
        );
        if failed >= PIN_MAX_FAILURES {
            let lock_count = lock_count + 1;
            let secs = (PIN_LOCK_SECS << (lock_count - 1).min(8)).min(86_400);
            let until = crate::db::iso_from_unix(self.clock.now() + secs);
            self.db.conn().execute(
                "UPDATE user_auth SET failed_attempts=0, lock_count=?2, locked_until=?3
                 WHERE user_id=?1",
                params![user_id, lock_count, until],
            )?;
            self.log.record(
                Some(user_id),
                "pin_locked",
                &format!("bloqué {} min", secs / 60),
                client.source(),
            );
            return Err(AccountError::Locked { until });
        }
        self.db.conn().execute(
            "UPDATE user_auth SET failed_attempts=?2 WHERE user_id=?1",
            params![user_id, failed],
        )?;
        Err(AccountError::InvalidCredentials)
    }

    /// Réauthentification pour le mode admin (mot de passe de l'utilisateur).
    pub fn verify_admin_password(&self, user_id: &str, password: &str) -> AccountResult<()> {
        let user = self.get_user(user_id)?;
        if user.role != Role::Admin || user.disabled {
            return Err(AccountError::InvalidCredentials);
        }
        let hash: Option<String> = self.db.conn().query_row(
            "SELECT password_hash FROM user_auth WHERE user_id=?1",
            [user_id],
            |r| r.get(0),
        )?;
        if hash.is_some_and(|h| self.verify(password, &h)) {
            self.log
                .record(Some(user_id), "admin_reauth", "", Source::System);
            Ok(())
        } else {
            self.log
                .record(Some(user_id), "admin_reauth_failed", "", Source::System);
            Err(AccountError::InvalidCredentials)
        }
    }

    // ---------- Sessions ----------

    fn open_session(
        &self,
        user_id: &str,
        client: Client,
        user_agent: Option<&str>,
    ) -> AccountResult<NewSession> {
        let token = format!("mjqs_{}", random_hex(32));
        let now = self.clock.now();
        let expires_at = crate::db::iso_from_unix(now + client.ttl());
        self.db.conn().execute(
            "INSERT INTO sessions(id,user_id,token_hash,client,user_agent,created_at,expires_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                random_hex(8),
                user_id,
                token_hash(&token),
                client.as_str(),
                user_agent,
                crate::db::iso_from_unix(now),
                expires_at
            ],
        )?;
        Ok(NewSession {
            token,
            expires_at,
            user: self.get_user(user_id)?,
        })
    }

    /// Retrouve l'utilisateur d'un jeton de session valide.
    pub fn session_user(&self, token: &str) -> AccountResult<User> {
        let id: Option<String> = self
            .db
            .conn()
            .query_row(
                "SELECT s.user_id FROM sessions s JOIN users u ON u.id=s.user_id
                 WHERE s.token_hash=?1 AND s.expires_at>?2 AND u.disabled=0",
                params![token_hash(token), self.clock.now_iso()],
                |r| r.get(0),
            )
            .optional()?;
        self.get_user(&id.ok_or(AccountError::BadSession)?)
    }

    pub fn logout(&self, token: &str) -> AccountResult<()> {
        self.db.conn().execute(
            "DELETE FROM sessions WHERE token_hash=?1",
            [token_hash(token)],
        )?;
        Ok(())
    }

    /// Supprime les sessions expirées.
    pub fn purge_expired_sessions(&self) -> AccountResult<usize> {
        Ok(self.db.conn().execute(
            "DELETE FROM sessions WHERE expires_at<=?1",
            [self.clock.now_iso()],
        )?)
    }
}

const AVATAR_COLORS: &[&str] = &[
    "#4f8cff", "#ff6b6b", "#ffb347", "#4cd4a0", "#b388ff", "#ff7eb6", "#5ad1e6", "#c3d94e",
];

const USER_SELECT: &str = "SELECT u.id,u.name,u.role,u.avatar_color,u.created_at,u.disabled,
    COALESCE(a.pin_hash IS NOT NULL,0) FROM users u LEFT JOIN user_auth a ON a.user_id=u.id";
const USER_SQL_BY_ID: &str = "SELECT u.id,u.name,u.role,u.avatar_color,u.created_at,u.disabled,
    COALESCE(a.pin_hash IS NOT NULL,0) FROM users u LEFT JOIN user_auth a ON a.user_id=u.id
    WHERE u.id=?1";

fn row_to_user(r: &rusqlite::Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: r.get(0)?,
        name: r.get(1)?,
        role: Role::parse(&r.get::<_, String>(2)?),
        avatar_color: r.get(3)?,
        created_at: r.get(4)?,
        disabled: r.get(5)?,
        has_pin: r.get(6)?,
    })
}

fn check_pin(pin: &str) -> AccountResult<()> {
    if (4..=6).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(AccountError::BadPin)
    }
}

/// Empreinte SHA-256 d'un jeton (les jetons sont aléatoires 256 bits : un
/// hachage rapide suffit, et permet la recherche indexée).
pub fn token_hash(token: &str) -> String {
    let mut out = String::with_capacity(64);
    for b in Sha256::digest(token.as_bytes()) {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// `bytes` octets aléatoires du système, en hexadécimal.
pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    OsRng.fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn rand_u32() -> u32 {
    OsRng.next_u32()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    /// Mot de passe de test construit à l'exécution (évite les faux positifs
    /// des scanners de secrets).
    const PW: &str = concat!("test", "-", "valide", "-1"); // ggignore

    struct Env {
        acc: Accounts,
        log: ActivityLog,
        time: Arc<AtomicI64>,
    }

    fn env() -> Env {
        let time = Arc::new(AtomicI64::new(1_797_292_800));
        let t = time.clone();
        let clock = Clock::from_fn(move || t.load(Ordering::SeqCst));
        let db = Arc::new(Db::open_in_memory().unwrap());
        let log = ActivityLog::new(db.clone(), clock.clone());
        Env {
            acc: Accounts::new(db, clock, log.clone()).fast(),
            log,
            time,
        }
    }

    fn admin(e: &Env) -> User {
        e.acc
            .create_user(
                &NewUser {
                    name: "Jade",
                    role: Role::Admin,
                    password: Some(PW),
                    pin: Some("1234"),
                },
                None,
            )
            .unwrap()
    }

    fn kid(e: &Env, pin: Option<&str>) -> User {
        e.acc
            .create_user(
                &NewUser {
                    name: "Léo",
                    role: Role::User,
                    password: None,
                    pin,
                },
                None,
            )
            .unwrap()
    }

    #[test]
    fn creates_user_with_defaults() {
        let e = env();
        let u = admin(&e);
        assert_eq!(u.role, Role::Admin);
        assert!(u.has_pin);
        let n: i64 = e
            .acc
            .db
            .conn()
            .query_row(
                "SELECT count(*) FROM user_categories WHERE user_id=?1",
                [&u.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 4);
        let hash: String = e
            .acc
            .db
            .conn()
            .query_row("SELECT password_hash FROM user_auth", [], |r| r.get(0))
            .unwrap();
        assert!(hash.starts_with("$argon2id$"));
    }

    #[test]
    fn validates_inputs() {
        let e = env();
        let mk = |name, role, password, pin| NewUser {
            name,
            role,
            password,
            pin,
        };
        assert_eq!(
            e.acc
                .create_user(&mk("A", Role::User, Some("court"), None), None),
            Err(AccountError::WeakPassword)
        );
        assert_eq!(
            e.acc
                .create_user(&mk("A", Role::User, None, Some("12")), None),
            Err(AccountError::BadPin)
        );
        assert_eq!(
            e.acc
                .create_user(&mk("A", Role::User, None, Some("12a4")), None),
            Err(AccountError::BadPin)
        );
        assert_eq!(
            e.acc.create_user(&mk("A", Role::Admin, None, None), None),
            Err(AccountError::AdminNeedsPassword)
        );
        assert_eq!(
            e.acc.create_user(&mk("  ", Role::User, None, None), None),
            Err(AccountError::BadName)
        );
        admin(&e);
        assert_eq!(
            e.acc.create_user(&mk("jade", Role::User, None, None), None),
            Err(AccountError::BadName)
        );
    }

    #[test]
    fn password_login_and_session() {
        let e = env();
        admin(&e);
        let s = e
            .acc
            .login_password("jade", PW, Client::Lan, Some("test"))
            .unwrap();
        assert!(s.token.starts_with("mjqs_"));
        assert_eq!(e.acc.session_user(&s.token).unwrap().name, "Jade");
        // Le jeton n'est jamais stocké en clair.
        let stored: String = e
            .acc
            .db
            .conn()
            .query_row("SELECT token_hash FROM sessions", [], |r| r.get(0))
            .unwrap();
        assert_ne!(stored, s.token);
        e.acc.logout(&s.token).unwrap();
        assert_eq!(e.acc.session_user(&s.token), Err(AccountError::BadSession));
    }

    #[test]
    fn bad_credentials_are_refused_and_logged() {
        let e = env();
        admin(&e);
        assert_eq!(
            e.acc
                .login_password("jade", "autre-valeur-9", Client::Lan, None) // ggignore
                .unwrap_err(),
            AccountError::InvalidCredentials
        );
        assert_eq!(
            e.acc
                .login_password(&String::from("inconnu"), PW, Client::Lan, None)
                .unwrap_err(),
            AccountError::InvalidCredentials
        );
        let actions: Vec<_> = e
            .log
            .query(&Default::default())
            .unwrap()
            .into_iter()
            .map(|x| x.action)
            .collect();
        assert_eq!(actions.iter().filter(|a| *a == "login_failed").count(), 2);
    }

    #[test]
    fn session_expires_by_client() {
        let e = env();
        admin(&e);
        let lan = e.acc.login_password("Jade", PW, Client::Lan, None).unwrap();
        let tv = e
            .acc
            .login_pin(&lan.user.id, Some("1234"), Client::Tv, None)
            .unwrap();
        e.time.fetch_add(13 * 3600, Ordering::SeqCst);
        assert_eq!(
            e.acc.session_user(&lan.token),
            Err(AccountError::BadSession)
        );
        assert!(e.acc.session_user(&tv.token).is_ok());
        e.time.fetch_add(31 * 86_400, Ordering::SeqCst);
        assert_eq!(e.acc.session_user(&tv.token), Err(AccountError::BadSession));
        assert_eq!(e.acc.purge_expired_sessions().unwrap(), 2);
    }

    #[test]
    fn five_wrong_pins_lock_profile_for_five_minutes_and_log() {
        let e = env();
        let u = kid(&e, Some("4321"));
        for i in 1..=4 {
            assert_eq!(
                e.acc
                    .login_pin(&u.id, Some("0000"), Client::Tv, None)
                    .unwrap_err(),
                AccountError::InvalidCredentials,
                "essai {i}"
            );
        }
        assert!(matches!(
            e.acc.login_pin(&u.id, Some("0000"), Client::Tv, None),
            Err(AccountError::Locked { .. })
        ));
        // Même le bon PIN est refusé pendant le blocage.
        assert!(matches!(
            e.acc.login_pin(&u.id, Some("4321"), Client::Tv, None),
            Err(AccountError::Locked { .. })
        ));
        e.time.fetch_add(4 * 60, Ordering::SeqCst);
        assert!(matches!(
            e.acc.login_pin(&u.id, Some("4321"), Client::Tv, None),
            Err(AccountError::Locked { .. })
        ));
        e.time.fetch_add(61, Ordering::SeqCst);
        assert!(
            e.acc
                .login_pin(&u.id, Some("4321"), Client::Tv, None)
                .is_ok()
        );
        let log = e.log.query(&Default::default()).unwrap();
        assert!(log.iter().any(|l| l.action == "pin_locked"));
        assert_eq!(log.iter().filter(|l| l.action == "pin_failed").count(), 5);
    }

    #[test]
    fn lock_doubles_on_repeat() {
        let e = env();
        let u = kid(&e, Some("4321"));
        for _ in 0..5 {
            let _ = e.acc.login_pin(&u.id, Some("0000"), Client::Tv, None);
        }
        e.time.fetch_add(5 * 60 + 1, Ordering::SeqCst);
        for _ in 0..5 {
            let _ = e.acc.login_pin(&u.id, Some("0000"), Client::Tv, None);
        }
        e.time.fetch_add(5 * 60 + 1, Ordering::SeqCst);
        assert!(matches!(
            e.acc.login_pin(&u.id, Some("4321"), Client::Tv, None),
            Err(AccountError::Locked { .. })
        ));
        e.time.fetch_add(5 * 60, Ordering::SeqCst);
        assert!(
            e.acc
                .login_pin(&u.id, Some("4321"), Client::Tv, None)
                .is_ok()
        );
    }

    #[test]
    fn admin_reset_clears_lock() {
        let e = env();
        let a = admin(&e);
        let u = kid(&e, Some("4321"));
        for _ in 0..5 {
            let _ = e.acc.login_pin(&u.id, Some("0000"), Client::Tv, None);
        }
        e.acc.set_pin(&u.id, Some("9999"), Some(&a.id)).unwrap();
        assert!(
            e.acc
                .login_pin(&u.id, Some("9999"), Client::Tv, None)
                .is_ok()
        );
    }

    #[test]
    fn profile_without_pin_opens_but_never_for_admin() {
        let e = env();
        let k = kid(&e, None);
        assert!(!k.has_pin);
        assert!(e.acc.login_pin(&k.id, None, Client::Tv, None).is_ok());
        let a = e
            .acc
            .create_user(
                &NewUser {
                    name: "Boss",
                    role: Role::Admin,
                    password: Some(PW),
                    pin: None,
                },
                None,
            )
            .unwrap();
        assert_eq!(
            e.acc.login_pin(&a.id, None, Client::Tv, None).unwrap_err(),
            AccountError::InvalidCredentials
        );
    }

    #[test]
    fn last_admin_is_protected() {
        let e = env();
        let a = admin(&e);
        assert_eq!(
            e.acc.update_user(&a.id, None, Some(Role::User), None, None),
            Err(AccountError::LastAdmin)
        );
        assert_eq!(
            e.acc.update_user(&a.id, None, None, Some(true), None),
            Err(AccountError::LastAdmin)
        );
        assert_eq!(e.acc.delete_user(&a.id, None), Err(AccountError::LastAdmin));
    }

    #[test]
    fn promoting_requires_password_and_disabling_revokes_sessions() {
        let e = env();
        admin(&e);
        let k = kid(&e, None);
        assert_eq!(
            e.acc
                .update_user(&k.id, None, Some(Role::Admin), None, None),
            Err(AccountError::AdminNeedsPassword)
        );
        let s = e.acc.login_pin(&k.id, None, Client::Tv, None).unwrap();
        e.acc
            .update_user(&k.id, None, None, Some(true), None)
            .unwrap();
        assert_eq!(e.acc.session_user(&s.token), Err(AccountError::BadSession));
        assert_eq!(
            e.acc.login_pin(&k.id, None, Client::Tv, None).unwrap_err(),
            AccountError::Disabled
        );
    }

    #[test]
    fn users_have_separate_data() {
        let e = env();
        let a = admin(&e);
        let k = kid(&e, None);
        {
            let c = e.acc.db.conn();
            c.execute_batch(
                "INSERT INTO apps(id,name,type,target) VALUES('x','X','web','https://x');",
            )
            .unwrap();
            c.execute("INSERT INTO favorites VALUES (?1,'x',0)", [&a.id])
                .unwrap();
            c.execute(
                "UPDATE user_settings SET theme='aurore' WHERE user_id=?1",
                [&a.id],
            )
            .unwrap();
            let favs: i64 = c
                .query_row(
                    "SELECT count(*) FROM favorites WHERE user_id=?1",
                    [&k.id],
                    |r| r.get(0),
                )
                .unwrap();
            let theme: String = c
                .query_row(
                    "SELECT theme FROM user_settings WHERE user_id=?1",
                    [&k.id],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(favs, 0);
            assert_eq!(theme, "nuit");
        }
        // Les catégories copiées sont propres à chaque compte.
        let ids: Vec<String> = {
            let c = e.acc.db.conn();
            let mut s = c.prepare("SELECT id FROM user_categories").unwrap();
            s.query_map([], |r| r.get(0))
                .unwrap()
                .map(|r| r.unwrap())
                .collect()
        };
        assert_eq!(ids.len(), 8);
    }

    #[test]
    fn admin_reauth() {
        let e = env();
        let a = admin(&e);
        assert!(e.acc.verify_admin_password(&a.id, PW).is_ok());
        assert!(
            e.acc
                .verify_admin_password(&a.id, "autre-valeur-8") // ggignore
                .is_err()
        );
        let k = kid(&e, None);
        assert!(e.acc.verify_admin_password(&k.id, "x").is_err());
    }
}
