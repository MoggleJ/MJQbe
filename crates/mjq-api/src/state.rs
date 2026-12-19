//! État partagé de l'API : cœur, services SQLite et réauthentification admin.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::http::StatusCode;
use axum::http::header::{AUTHORIZATION, COOKIE, HeaderMap};
use axum::response::{IntoResponse, Response};
use mjq_core::Core;
use mjq_core::accounts::{AccountError, Accounts, Role, User, token_hash};
use mjq_core::activity::ActivityLog;
use mjq_core::catalog_admin::{CatalogAdmin, CatalogError};
use mjq_core::clock::Clock;
use mjq_core::control::{HubControl, InMemoryControl};
use mjq_core::db::Db;
use mjq_core::majordome::Majordome;
use serde_json::json;

pub const COOKIE_NAME: &str = "mjq_session";
pub const CSRF_HEADER: &str = "x-mjq-csrf";
/// Durée pendant laquelle un admin reste « authentifié » pour le mode admin.
pub const ADMIN_REAUTH_SECS: i64 = 15 * 60;

pub struct Hub {
    pub core: Arc<Core>,
    pub db: Arc<Db>,
    pub clock: Clock,
    pub accounts: Accounts,
    pub catalog: CatalogAdmin,
    pub log: ActivityLog,
    pub majordome: Majordome,
    pub control: Arc<dyn HubControl>,
    /// Cookie `Secure` (HTTPS). Faux sur l'interface locale en HTTP.
    pub secure_cookie: bool,
    admin_until: Mutex<HashMap<String, i64>>,
    cert_sha256: Mutex<Option<String>>,
}

impl Hub {
    pub fn new(core: Arc<Core>, clock: Clock, secure_cookie: bool) -> Arc<Self> {
        Self::with_control(
            core,
            clock,
            secure_cookie,
            Arc::new(InMemoryControl::default()),
        )
    }

    /// Avec un pilote d'affichage fourni (le vrai lanceur, ou un faux en test).
    pub fn with_control(
        core: Arc<Core>,
        clock: Clock,
        secure_cookie: bool,
        control: Arc<dyn HubControl>,
    ) -> Arc<Self> {
        let db = core.db_handle();
        let log = ActivityLog::new(db.clone(), clock.clone());
        Arc::new(Self {
            accounts: Accounts::new(db.clone(), clock.clone(), log.clone()),
            catalog: CatalogAdmin::new(db.clone()),
            majordome: Majordome::new(db.clone(), clock.clone(), log.clone()),
            control,
            core,
            db,
            clock,
            log,
            secure_cookie,
            admin_until: Mutex::new(HashMap::new()),
            cert_sha256: Mutex::new(None),
        })
    }

    /// Empreinte SHA-256 du certificat TLS du hub, transmise au Majordome à
    /// l'association (renseignée par le module PKI/TLS).
    pub fn set_cert_sha256(&self, fp: Option<String>) {
        *self.cert_sha256.lock().unwrap_or_else(|e| e.into_inner()) = fp;
    }

    pub fn cert_sha256(&self) -> Option<String> {
        self.cert_sha256
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn grant_admin(&self, token: &str) {
        let until = self.clock.now() + ADMIN_REAUTH_SECS;
        let mut m = self.admin_until.lock().unwrap_or_else(|e| e.into_inner());
        m.retain(|_, v| *v > self.clock.now());
        m.insert(token_hash(token), until);
    }

    pub fn revoke_admin(&self, token: &str) {
        self.admin_until
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&token_hash(token));
    }

    fn admin_granted(&self, token: &str) -> bool {
        self.admin_until
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&token_hash(token))
            .is_some_and(|until| *until > self.clock.now())
    }
}

/// Utilisateur authentifié et son jeton.
pub struct Authed {
    pub user: User,
    pub token: String,
}

#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    Forbidden(&'static str),
    BadRequest(String),
    NotFound,
    Conflict(String),
    TooMany,
    Locked(String),
    Internal,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, detail) = match self {
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", String::new()),
            ApiError::Forbidden(c) => (StatusCode::FORBIDDEN, c, String::new()),
            ApiError::BadRequest(d) => (StatusCode::BAD_REQUEST, "bad_request", d),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not_found", String::new()),
            ApiError::Conflict(d) => (StatusCode::CONFLICT, "conflict", d),
            ApiError::TooMany => (
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_requests",
                String::new(),
            ),
            ApiError::Locked(until) => (StatusCode::LOCKED, "locked", until),
            ApiError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal", String::new()),
        };
        (status, Json(json!({ "error": code, "detail": detail }))).into_response()
    }
}

impl From<AccountError> for ApiError {
    fn from(e: AccountError) -> Self {
        match e {
            AccountError::InvalidCredentials | AccountError::BadSession => ApiError::Unauthorized,
            AccountError::Disabled => ApiError::Forbidden("disabled"),
            AccountError::Locked { until } => ApiError::Locked(until),
            AccountError::NotFound => ApiError::NotFound,
            AccountError::LastAdmin => ApiError::Conflict(e.to_string()),
            AccountError::Internal(_) => ApiError::Internal,
            other => ApiError::BadRequest(other.to_string()),
        }
    }
}

impl From<CatalogError> for ApiError {
    fn from(e: CatalogError) -> Self {
        match e {
            CatalogError::NotFound => ApiError::NotFound,
            CatalogError::Duplicate => ApiError::Conflict(e.to_string()),
            CatalogError::Invalid(_) => ApiError::BadRequest(e.to_string()),
            CatalogError::Internal(_) => ApiError::Internal,
        }
    }
}

impl From<mjq_core::db::DbError> for ApiError {
    fn from(_: mjq_core::db::DbError) -> Self {
        ApiError::Internal
    }
}

fn cookie_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(COOKIE)?.to_str().ok()?;
    raw.split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE_NAME)
        .map(|(_, v)| v.to_string())
}

/// Authentifie par cookie de session. Toute requête qui modifie (hors GET,
/// HEAD, OPTIONS) doit porter l'en-tête `X-MJQ-CSRF` (protection CSRF : un
/// formulaire d'un autre site ne peut pas l'ajouter).
pub fn authenticate(
    hub: &Hub,
    headers: &HeaderMap,
    method: &axum::http::Method,
) -> Result<Authed, ApiError> {
    let token = cookie_token(headers)
        .or_else(|| {
            headers
                .get(AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .filter(|t| t.starts_with("mjqs_"))
                .map(str::to_string)
        })
        .ok_or(ApiError::Unauthorized)?;
    let safe = matches!(
        *method,
        axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
    );
    if !safe && !headers.contains_key(CSRF_HEADER) {
        return Err(ApiError::Forbidden("csrf"));
    }
    let user = hub.accounts.session_user(&token)?;
    Ok(Authed { user, token })
}

/// Comme [`authenticate`], en exigeant le rôle admin et une réauthentification
/// récente (mot de passe, voir `POST /api/v1/auth/admin`).
pub fn require_admin(
    hub: &Hub,
    headers: &HeaderMap,
    method: &axum::http::Method,
) -> Result<Authed, ApiError> {
    let a = authenticate(hub, headers, method)?;
    if a.user.role != Role::Admin {
        return Err(ApiError::Forbidden("admin_only"));
    }
    if !hub.admin_granted(&a.token) {
        return Err(ApiError::Forbidden("admin_reauth"));
    }
    Ok(a)
}
