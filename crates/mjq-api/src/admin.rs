//! Routes d'administration (`/api/v1/admin/*`) et liste des apps de l'utilisateur.
//! Toutes les routes `admin` exigent le rôle admin **et** une réauthentification
//! récente ; sinon 403.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderMap};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use mjq_core::accounts::{NewUser, Role, User};
use mjq_core::activity::{LogEntry, LogFilter};
use mjq_core::catalog_admin::{App, DefaultCategory};
use serde::Deserialize;

use crate::state::{ApiError, Hub, authenticate, require_admin};

/// Barrière d'accès : vérifie le rôle admin et la réauthentification **avant**
/// de lire le corps de la requête (un non-admin reçoit 401/403, jamais 422).
async fn admin_gate(
    State(hub): State<Arc<Hub>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<Response, ApiError> {
    require_admin(&hub, req.headers(), req.method())?;
    Ok(next.run(req).await)
}

pub fn routes(hub: Arc<Hub>) -> Router<Arc<Hub>> {
    let admin_routes = Router::new()
        .route("/api/v1/admin/users", get(list_users).post(create_user))
        .route(
            "/api/v1/admin/users/{id}",
            put(update_user).delete(delete_user),
        )
        .route("/api/v1/admin/users/{id}/pin", put(set_pin))
        .route("/api/v1/admin/users/{id}/password", put(set_password))
        .route("/api/v1/admin/categories", get(list_cats).post(create_cat))
        .route(
            "/api/v1/admin/categories/{id}",
            put(update_cat).delete(delete_cat),
        )
        .route("/api/v1/admin/apps", get(list_apps).post(create_app))
        .route(
            "/api/v1/admin/apps/{id}",
            put(update_app).delete(delete_app),
        )
        .route(
            "/api/v1/features/supervision/health",
            get(supervision_health),
        )
        .route("/api/v1/admin/log", get(log))
        .route("/api/v1/admin/log.csv", get(log_csv))
        .merge(crate::majordome::admin_routes())
        .layer(axum::middleware::from_fn_with_state(hub, admin_gate));
    Router::new()
        .route("/api/v1/apps", get(my_apps))
        .merge(admin_routes)
}

macro_rules! admin {
    ($hub:expr, $headers:expr, $method:expr) => {
        require_admin(&$hub, &$headers, &$method)?
    };
}

async fn my_apps(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
) -> Result<Json<Vec<App>>, ApiError> {
    let a = authenticate(&hub, &headers, &method)?;
    Ok(Json(hub.catalog.list_for_user(&a.user)?))
}

// ----- Utilisateurs -----

async fn list_users(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
) -> Result<Json<Vec<User>>, ApiError> {
    admin!(hub, headers, method);
    Ok(Json(hub.accounts.list_users()?))
}

#[derive(Deserialize)]
struct NewUserBody {
    name: String,
    role: Role2,
    password: Option<String>,
    pin: Option<String>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Role2 {
    Admin,
    User,
    Guest,
}

impl From<Role2> for Role {
    fn from(r: Role2) -> Role {
        match r {
            Role2::Admin => Role::Admin,
            Role2::User => Role::User,
            Role2::Guest => Role::Guest,
        }
    }
}

async fn create_user(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Json(b): Json<NewUserBody>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let a = admin!(hub, headers, method);
    let h = hub.clone();
    let actor = a.user.id.clone();
    let user = tokio::task::spawn_blocking(move || {
        h.accounts.create_user(
            &NewUser {
                name: &b.name,
                role: b.role.into(),
                password: b.password.as_deref(),
                pin: b.pin.as_deref(),
            },
            Some(&actor),
        )
    })
    .await
    .map_err(|_| ApiError::Internal)??;
    Ok((StatusCode::CREATED, Json(user)))
}

#[derive(Deserialize)]
struct UpdateUserBody {
    name: Option<String>,
    role: Option<Role2>,
    disabled: Option<bool>,
}

async fn update_user(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
    Json(b): Json<UpdateUserBody>,
) -> Result<Json<User>, ApiError> {
    let a = admin!(hub, headers, method);
    Ok(Json(hub.accounts.update_user(
        &id,
        b.name.as_deref(),
        b.role.map(Role::from),
        b.disabled,
        Some(&a.user.id),
    )?))
}

async fn delete_user(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    hub.accounts.delete_user(&id, Some(&a.user.id))?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct PinBody {
    pin: Option<String>,
}

async fn set_pin(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
    Json(b): Json<PinBody>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    let h = hub.clone();
    let actor = a.user.id.clone();
    tokio::task::spawn_blocking(move || h.accounts.set_pin(&id, b.pin.as_deref(), Some(&actor)))
        .await
        .map_err(|_| ApiError::Internal)??;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct PasswordBody {
    password: String,
}

async fn set_password(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
    Json(b): Json<PasswordBody>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    let h = hub.clone();
    let actor = a.user.id.clone();
    tokio::task::spawn_blocking(move || h.accounts.set_password(&id, &b.password, Some(&actor)))
        .await
        .map_err(|_| ApiError::Internal)??;
    Ok(StatusCode::NO_CONTENT)
}

// ----- Catégories par défaut -----

#[derive(Deserialize)]
struct CatBody {
    name_fr: String,
    name_en: String,
    #[serde(default)]
    position: i64,
}

async fn list_cats(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
) -> Result<Json<Vec<DefaultCategory>>, ApiError> {
    admin!(hub, headers, method);
    Ok(Json(hub.catalog.list_categories()?))
}

async fn create_cat(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Json(b): Json<CatBody>,
) -> Result<(StatusCode, Json<DefaultCategory>), ApiError> {
    let a = admin!(hub, headers, method);
    let c = hub.catalog.create_category(&b.name_fr, &b.name_en)?;
    hub.log.record(
        Some(&a.user.id),
        "category_created",
        &c.name_fr,
        mjq_core::activity::Source::System,
    );
    Ok((StatusCode::CREATED, Json(c)))
}

async fn update_cat(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
    Json(b): Json<CatBody>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    hub.catalog
        .update_category(&id, &b.name_fr, &b.name_en, b.position)?;
    hub.log.record(
        Some(&a.user.id),
        "category_updated",
        &id,
        mjq_core::activity::Source::System,
    );
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_cat(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    hub.catalog.delete_category(&id)?;
    hub.log.record(
        Some(&a.user.id),
        "category_deleted",
        &id,
        mjq_core::activity::Source::System,
    );
    Ok(StatusCode::NO_CONTENT)
}

// ----- Applications -----

async fn list_apps(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
) -> Result<Json<Vec<App>>, ApiError> {
    admin!(hub, headers, method);
    Ok(Json(hub.catalog.list_all()?))
}

async fn create_app(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Json(app): Json<App>,
) -> Result<(StatusCode, Json<App>), ApiError> {
    let a = admin!(hub, headers, method);
    let created = hub.catalog.create(&app)?;
    hub.log.record(
        Some(&a.user.id),
        "app_created",
        &created.name,
        mjq_core::activity::Source::System,
    );
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_app(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
    Json(mut app): Json<App>,
) -> Result<Json<App>, ApiError> {
    let a = admin!(hub, headers, method);
    app.id = id;
    let updated = hub.catalog.update(&app)?;
    hub.log.record(
        Some(&a.user.id),
        "app_updated",
        &updated.name,
        mjq_core::activity::Source::System,
    );
    Ok(Json(updated))
}

async fn delete_app(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let a = admin!(hub, headers, method);
    let name = hub.catalog.get(&id)?.name;
    hub.catalog.delete(&id)?;
    hub.log.record(
        Some(&a.user.id),
        "app_deleted",
        &name,
        mjq_core::activity::Source::System,
    );
    Ok(StatusCode::NO_CONTENT)
}

// ----- Supervision -----

/// Santé du hub, réservée à l'admin (barrière `admin_gate`).
async fn supervision_health(
    State(hub): State<Arc<Hub>>,
) -> Result<Json<mjq_core::features::supervision::Health>, StatusCode> {
    hub.core
        .health()
        .map(Json)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

// ----- Journal -----

#[derive(Deserialize, Default)]
struct LogQuery {
    user_id: Option<String>,
    action: Option<String>,
    from: Option<String>,
    to: Option<String>,
    limit: Option<u32>,
}

impl From<LogQuery> for LogFilter {
    fn from(q: LogQuery) -> Self {
        LogFilter {
            user_id: q.user_id,
            action: q.action,
            from: q.from,
            to: q.to,
            limit: q.limit,
        }
    }
}

async fn log(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Query(q): Query<LogQuery>,
) -> Result<Json<Vec<LogEntry>>, ApiError> {
    admin!(hub, headers, method);
    Ok(Json(hub.log.query(&q.into())?))
}

async fn log_csv(
    State(hub): State<Arc<Hub>>,
    headers: HeaderMap,
    method: Method,
    Query(q): Query<LogQuery>,
) -> Result<Response, ApiError> {
    admin!(hub, headers, method);
    let csv = hub.log.export_csv(&q.into())?;
    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                CONTENT_DISPOSITION,
                "attachment; filename=\"journal-mjqbe.csv\"",
            ),
        ],
        csv,
    )
        .into_response())
}
