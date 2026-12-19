//! Connexion, session, profils (`/api/v1/auth/*`, `/api/v1/me`).

use std::sync::Arc;

use axum::extract::State;
use axum::http::header::{HeaderMap, HeaderValue, SET_COOKIE, USER_AGENT};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use mjq_core::accounts::{Client, NewSession, Role, User};
use serde::Deserialize;
use serde_json::json;

use crate::state::{ApiError, COOKIE_NAME, Hub, authenticate};

pub fn routes() -> Router<Arc<Hub>> {
    Router::new()
        .route("/api/v1/auth/profiles", get(profiles))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/pin", post(pin))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/admin", post(admin_reauth))
        .route("/api/v1/setup/admin", post(setup_admin))
        .route("/api/v1/me", get(me))
}

fn session_response(hub: &Hub, s: &NewSession, client: Client) -> Response {
    let max_age = match client {
        Client::Tv => mjq_core::accounts::TV_SESSION_SECS,
        Client::Lan => mjq_core::accounts::LAN_SESSION_SECS,
    };
    let secure = if hub.secure_cookie { "; Secure" } else { "" };
    let cookie = format!(
        "{COOKIE_NAME}={}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}{secure}",
        s.token
    );
    let mut res = Json(json!({ "user": s.user, "expires_at": s.expires_at })).into_response();
    if let Ok(v) = HeaderValue::from_str(&cookie) {
        res.headers_mut().insert(SET_COOKIE, v);
    }
    res
}

fn ua(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(200).collect())
}

/// Profils affichés à la TV (nom, couleur, PIN ou non). Rien de secret.
async fn profiles(State(hub): State<Arc<Hub>>) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let users = hub.accounts.list_users()?;
    Ok(Json(
        users
            .into_iter()
            .filter(|u| !u.disabled)
            .map(|u| {
                json!({ "id": u.id, "name": u.name, "avatar_color": u.avatar_color,
                        "has_pin": u.has_pin, "role": u.role })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
struct LoginBody {
    name: String,
    password: String,
}

async fn login(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    Json(b): Json<LoginBody>,
) -> Result<Response, ApiError> {
    let agent = ua(&headers);
    let h = hub.clone();
    let s = tokio::task::spawn_blocking(move || {
        h.accounts
            .login_password(&b.name, &b.password, Client::Lan, agent.as_deref())
    })
    .await
    .map_err(|_| ApiError::Internal)??;
    Ok(session_response(&hub, &s, Client::Lan))
}

#[derive(Deserialize)]
struct PinBody {
    user_id: String,
    pin: Option<String>,
}

/// Choix de profil à la TV. Réservé à l'interface locale (le PIN n'ouvre pas
/// de session LAN) : le client est `tv`.
async fn pin(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    Json(b): Json<PinBody>,
) -> Result<Response, ApiError> {
    let agent = ua(&headers);
    let h = hub.clone();
    let s = tokio::task::spawn_blocking(move || {
        h.accounts
            .login_pin(&b.user_id, b.pin.as_deref(), Client::Tv, agent.as_deref())
    })
    .await
    .map_err(|_| ApiError::Internal)??;
    Ok(session_response(&hub, &s, Client::Tv))
}

async fn logout(State(hub): State<Arc<Hub>>, headers: HeaderMap) -> Result<Response, ApiError> {
    let a = authenticate(&hub, &headers, &Method::POST)?;
    hub.accounts.logout(&a.token)?;
    hub.revoke_admin(&a.token);
    let mut res = StatusCode::NO_CONTENT.into_response();
    res.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_static("mjq_session=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0"),
    );
    Ok(res)
}

#[derive(Deserialize)]
struct AdminBody {
    password: String,
}

/// Entrée en mode admin : redemande le mot de passe, valable 15 minutes.
async fn admin_reauth(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    Json(b): Json<AdminBody>,
) -> Result<StatusCode, ApiError> {
    let a = authenticate(&hub, &headers, &Method::POST)?;
    if a.user.role != Role::Admin {
        return Err(ApiError::Forbidden("admin_only"));
    }
    let h = hub.clone();
    let id = a.user.id.clone();
    tokio::task::spawn_blocking(move || h.accounts.verify_admin_password(&id, &b.password))
        .await
        .map_err(|_| ApiError::Internal)??;
    hub.grant_admin(&a.token);
    Ok(StatusCode::NO_CONTENT)
}

async fn me(State(hub): State<Arc<Hub>>, headers: HeaderMap) -> Result<Json<User>, ApiError> {
    Ok(Json(authenticate(&hub, &headers, &Method::GET)?.user))
}

#[derive(Deserialize)]
struct SetupBody {
    name: String,
    password: String,
    pin: Option<String>,
}

/// Création du premier administrateur (assistant de premier démarrage).
/// Refusée dès qu'un compte existe.
async fn setup_admin(
    State(hub): State<Arc<Hub>>,
    Json(b): Json<SetupBody>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let h = hub.clone();
    let user = tokio::task::spawn_blocking(move || {
        if h.accounts.has_users()? {
            return Err(ApiError::Forbidden("already_setup"));
        }
        Ok(h.accounts.create_user(
            &mjq_core::accounts::NewUser {
                name: &b.name,
                role: Role::Admin,
                password: Some(&b.password),
                pin: b.pin.as_deref(),
            },
            None,
        )?)
    })
    .await
    .map_err(|_| ApiError::Internal)??;
    Ok((StatusCode::CREATED, Json(user)))
}
