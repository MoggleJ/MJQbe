//! API du Majordome (`/api/v1/majordome/*`) : liste fermée d'actions, jeton
//! Bearer par client, 10 requêtes par seconde, tout est journalisé.
//! Aucun paramètre libre : jamais d'URL ni de commande.

use std::sync::Arc;

use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use mjq_core::activity::Source;
use mjq_core::control::{ControlError, HubState, MediaKey};
use mjq_core::majordome::{MajordomeClient, MajordomeError, PairingCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::state::{ApiError, Authed, Hub, authenticate};

pub const API_VERSION: u32 = 1;

impl From<MajordomeError> for ApiError {
    fn from(e: MajordomeError) -> Self {
        match e {
            MajordomeError::BadCode | MajordomeError::Unauthorized => ApiError::Unauthorized,
            MajordomeError::NoPairing => ApiError::Conflict("aucune association en cours".into()),
            MajordomeError::Cancelled => ApiError::TooMany,
            MajordomeError::BadName => ApiError::BadRequest(e.to_string()),
            MajordomeError::NotFound => ApiError::NotFound,
            MajordomeError::Internal(_) => ApiError::Internal,
        }
    }
}

/// Client Majordome authentifié (nom, pour le journal).
#[derive(Clone)]
struct Caller {
    name: String,
}

/// Jeton Bearer valide, puis limite de débit, avant toute lecture du corps.
async fn gate(
    State(hub): State<Arc<Hub>>,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?
        .to_string();
    let (id, name) = hub.majordome.authenticate(&token)?;
    if !hub.majordome.allow_request(&id) {
        return Err(ApiError::TooMany);
    }
    req.extensions_mut().insert(Caller { name });
    Ok(next.run(req).await)
}

pub fn routes(hub: Arc<Hub>) -> Router<Arc<Hub>> {
    let guarded = Router::new()
        .route("/api/v1/majordome/state", get(state))
        .route("/api/v1/majordome/apps", get(apps))
        .route("/api/v1/majordome/apps/{id}/open", post(open))
        .route("/api/v1/majordome/media/pause", post(pause))
        .route("/api/v1/majordome/media/play", post(play))
        .route("/api/v1/majordome/home", post(home))
        .layer(axum::middleware::from_fn_with_state(hub, gate));
    Router::new()
        .route("/api/v1/majordome/pair", post(pair))
        .route("/api/v1/integrations", get(integrations))
        .merge(guarded)
}

/// Routes réservées aux admins (ajoutées derrière la barrière admin).
pub fn admin_routes() -> Router<Arc<Hub>> {
    Router::new()
        .route("/api/v1/admin/majordome", get(list_clients))
        .route("/api/v1/admin/majordome/pairing", post(start_pairing))
        .route("/api/v1/admin/majordome/{id}", delete(revoke))
}

fn hub_name(hub: &Hub) -> String {
    hub.db
        .conn()
        .query_row(
            "SELECT value FROM system_settings WHERE key='hostname'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "mjqbe".into())
}

#[derive(Deserialize)]
struct PairBody {
    code: String,
    client_name: String,
}

#[derive(Serialize)]
struct PairResponse {
    token: String,
    cert_sha256: String,
    hub_name: String,
    api_version: u32,
}

async fn pair(
    State(hub): State<Arc<Hub>>,
    Json(b): Json<PairBody>,
) -> Result<Json<PairResponse>, ApiError> {
    let p = hub.majordome.pair(&b.code, &b.client_name)?;
    Ok(Json(PairResponse {
        token: p.token,
        cert_sha256: hub.cert_sha256().unwrap_or_default(),
        hub_name: hub_name(&hub),
        api_version: API_VERSION,
    }))
}

fn log_call(hub: &Hub, caller: &Caller, action: &str, detail: &str) {
    hub.log.record(
        None,
        action,
        &format!("{} : {detail}", caller.name),
        Source::Majordome,
    );
}

async fn state(State(hub): State<Arc<Hub>>, Extension(c): Extension<Caller>) -> Json<HubState> {
    log_call(&hub, &c, "majordome_state", "");
    Json(hub.control.state())
}

async fn apps(
    State(hub): State<Arc<Hub>>,
    Extension(c): Extension<Caller>,
) -> Result<Json<Value>, ApiError> {
    log_call(&hub, &c, "majordome_apps", "");
    let list: Vec<Value> = hub
        .catalog
        .voice_openable()?
        .into_iter()
        .map(|a| {
            let alias = a.name.to_lowercase();
            json!({ "id": a.id, "name": a.name, "aliases": [alias] })
        })
        .collect();
    Ok(Json(Value::Array(list)))
}

async fn open(
    State(hub): State<Arc<Hub>>,
    Extension(c): Extension<Caller>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let app = hub.catalog.get(&id)?;
    // Liste fermée : l'app doit être activée, visible pour tous et marquée
    // « ouvrable à la voix » par l'admin.
    if !hub.catalog.voice_openable()?.iter().any(|a| a.id == app.id) {
        log_call(&hub, &c, "majordome_open_refused", &id);
        return Err(ApiError::Forbidden("app_not_allowed"));
    }
    hub.control.open_app(&app).map_err(|_| ApiError::Internal)?;
    log_call(&hub, &c, "majordome_open", &id);
    Ok(StatusCode::ACCEPTED)
}

fn media(hub: &Hub, c: &Caller, key: MediaKey, action: &str) -> Result<StatusCode, ApiError> {
    match hub.control.media_key(key) {
        Ok(()) => {
            log_call(hub, c, action, "");
            Ok(StatusCode::NO_CONTENT)
        }
        Err(ControlError::NoApp) => Err(ApiError::Conflict("aucune app en cours".into())),
        Err(ControlError::Failed(_)) => Err(ApiError::Internal),
    }
}

async fn pause(
    State(hub): State<Arc<Hub>>,
    Extension(c): Extension<Caller>,
) -> Result<StatusCode, ApiError> {
    media(&hub, &c, MediaKey::Pause, "majordome_pause")
}

async fn play(
    State(hub): State<Arc<Hub>>,
    Extension(c): Extension<Caller>,
) -> Result<StatusCode, ApiError> {
    media(&hub, &c, MediaKey::Play, "majordome_play")
}

async fn home(
    State(hub): State<Arc<Hub>>,
    Extension(c): Extension<Caller>,
) -> Result<StatusCode, ApiError> {
    hub.control.go_home().map_err(|_| ApiError::Internal)?;
    log_call(&hub, &c, "majordome_home", "");
    Ok(StatusCode::NO_CONTENT)
}

// ----- Admin -----

async fn start_pairing(
    State(hub): State<Arc<Hub>>,
    headers: axum::http::HeaderMap,
    method: axum::http::Method,
) -> Result<Json<PairingCode>, ApiError> {
    let a: Authed = crate::state::require_admin(&hub, &headers, &method)?;
    Ok(Json(hub.majordome.start_pairing(Some(&a.user.id))))
}

async fn list_clients(State(hub): State<Arc<Hub>>) -> Result<Json<Vec<MajordomeClient>>, ApiError> {
    Ok(Json(hub.majordome.list()?))
}

async fn revoke(
    State(hub): State<Arc<Hub>>,
    headers: axum::http::HeaderMap,
    method: axum::http::Method,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let a = crate::state::require_admin(&hub, &headers, &method)?;
    hub.majordome.revoke(&id, Some(&a.user.id))?;
    Ok(StatusCode::NO_CONTENT)
}

/// Indicateur « Connecté » : masqué (`configured:false`) tant qu'aucun
/// Majordome n'est associé ; vert (`ok`) ou rouge (`unreachable`) ensuite.
async fn integrations(
    State(hub): State<Arc<Hub>>,
    headers: axum::http::HeaderMap,
    method: axum::http::Method,
) -> Result<Json<Value>, ApiError> {
    authenticate(&hub, &headers, &method)?;
    let clients = hub.majordome.list()?;
    let majordome = if clients.is_empty() {
        json!({ "configured": false })
    } else if clients.iter().any(|c| c.status == "ok") {
        json!({ "configured": true, "status": "ok", "clients": clients.len() })
    } else {
        json!({ "configured": true, "status": "unreachable", "clients": clients.len() })
    };
    Ok(Json(json!({ "majordome": majordome })))
}
