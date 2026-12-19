//! API HTTP de MJQbe (`/api/v1`).
//!
//! Routeur (`GET /api/v1/health`, `/api/v1/features`) et écoute réseau
//! [`lan`] : HTTPS seulement, TLS mutuel avec la PKI de `mjq-pki` (#45, #46).
//! Les sessions et l'API Majordome arrivent avec #14 et #25.

pub mod lan;

pub mod admin;
pub mod auth;
pub mod majordome;
pub mod state;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use mjq_core::catalog::Catalog;
use mjq_core::clock::Clock;
use mjq_core::devices::Ps4Status;
use mjq_core::feature::{FeatureManifest, Permission};
use mjq_core::features::remote::{Action, RemoteError, RemoteStatus, SessionView};
use mjq_core::{AppInfo, Core};

use mjq_hal::ir::MockButton;
use serde::{Deserialize, Serialize};
pub use state::Hub;

/// Adresse d'écoute locale (la fenêtre TV). L'accès LAN en HTTPS arrive avec #14.
pub const LOCAL_ADDR: &str = "127.0.0.1:8080";

/// Sert l'API sur `addr` (boucle locale seulement). Ne rend la main qu'à l'arrêt.
pub async fn serve(core: Arc<Core>, addr: &str) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(core)).await
}

/// Origines autorisées : la fenêtre de l'application (Tauri) et le serveur de
/// dev Vite, toutes en boucle locale.
fn allowed_origin(origin: &str) -> bool {
    let local = |o: &str| {
        let rest = o
            .strip_prefix("http://")
            .or_else(|| o.strip_prefix("https://"));
        rest.is_some_and(|h| {
            let host = h.split(':').next().unwrap_or("");
            host == "localhost" || host == "127.0.0.1" || host == "tauri.localhost"
        })
    };
    o_is_tauri(origin) || local(origin)
}

fn o_is_tauri(origin: &str) -> bool {
    origin == "tauri://localhost"
}

async fn cors(req: Request<Body>, next: Next) -> Response {
    let origin = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .filter(|o| allowed_origin(o))
        .map(str::to_owned);
    let mut response = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    if let Some(origin) = origin.and_then(|o| HeaderValue::from_str(&o).ok()) {
        let h = response.headers_mut();
        h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        h.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
        );
        h.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("content-type, x-mjq-csrf"),
        );
        h.insert(
            header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
        h.insert(header::VARY, HeaderValue::from_static("Origin"));
    }
    response
}

/// Construit le routeur de l'API (cœur + comptes, sur la base du cœur).
pub fn router(core: Arc<Core>) -> Router {
    router_with(shared_hub(&core))
}

/// Le [`Hub`] unique du cœur : l'écoute locale et l'écoute LAN partagent les
/// mêmes sessions, la même réauthentification admin et le même code
/// d'association du Majordome.
pub fn shared_hub(core: &Arc<Core>) -> Arc<Hub> {
    (*core.service(|| Hub::new(core.clone(), Clock::system(), false))).clone()
}

/// Construit le routeur de l'API sur un [`Hub`] (cœur + services SQLite).
pub fn router_with(hub: Arc<Hub>) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/features", get(features))
        .route("/api/v1/features/remote", get(remote_status))
        .route("/api/v1/features/remote/start", post(remote_start))
        .route("/api/v1/features/remote/action", post(remote_action))
        .route("/api/v1/features/remote/cancel", post(remote_cancel))
        .route("/api/v1/features/remote/simulate", post(remote_simulate))
        .route("/api/v1/network", get(network))
        .route("/api/v1/wizard", get(wizard_get).post(wizard_set))
        .route("/api/v1/catalog", get(catalog))
        .route("/api/v1/devices", get(devices))
        .merge(auth::routes())
        .merge(admin::routes(hub.clone()))
        .merge(majordome::routes(hub.clone()))
        .layer(middleware::from_fn(cors))
        .with_state(hub)
}

/// Appareils du réseau (PS4, lecture seule). La découverte attend les
/// réponses environ une seconde : elle tourne hors du fil asynchrone.
async fn devices(State(hub): State<Arc<Hub>>) -> Result<Json<Devices>, StatusCode> {
    let core = hub.core.clone();
    let ps4 = tokio::task::spawn_blocking(move || core.ps4_status())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(Devices { ps4 }))
}

/// Réponse de `GET /api/v1/devices`.
#[derive(Serialize)]
struct Devices {
    ps4: Vec<Ps4Status>,
}

/// Une fonctionnalité qui expose des routes les ajoute ici, dans son propre
/// préfixe `/api/v1/features/<id>/…` (voir `docs/ajouter-une-fonctionnalite.md`).
async fn features(State(hub): State<Arc<Hub>>) -> Json<Vec<FeatureManifest>> {
    // Les sessions arrivent avec #14 : d'ici là, vue « tout le monde ».
    Json(hub.core.visible_features(Permission::Everyone))
}

type ApiResult<T> = Result<Json<T>, (StatusCode, String)>;

fn remote_error(err: RemoteError) -> (StatusCode, String) {
    let status = match err {
        RemoteError::NoSession => StatusCode::CONFLICT,
        RemoteError::Hal(_) => StatusCode::SERVICE_UNAVAILABLE,
    };
    (status, err.to_string())
}

async fn remote_status(State(hub): State<Arc<Hub>>) -> Json<RemoteStatus> {
    Json(hub.core.remote().status())
}

async fn remote_start(State(hub): State<Arc<Hub>>) -> ApiResult<SessionView> {
    hub.core.remote().start().map(Json).map_err(remote_error)
}

#[derive(Deserialize)]
struct ActionBody {
    action: Action,
}

async fn remote_action(
    State(hub): State<Arc<Hub>>,
    Json(body): Json<ActionBody>,
) -> ApiResult<SessionView> {
    hub.core
        .remote()
        .act(body.action)
        .map(Json)
        .map_err(remote_error)
}

async fn remote_cancel(State(hub): State<Arc<Hub>>) -> Result<StatusCode, (StatusCode, String)> {
    hub.core
        .remote()
        .cancel()
        .map(|()| StatusCode::NO_CONTENT)
        .map_err(remote_error)
}

#[derive(Deserialize)]
struct SimulateBody {
    button: MockButton,
}

/// Le clavier du PC de dev joue la télécommande (backend `mock` seulement).
async fn remote_simulate(
    State(hub): State<Arc<Hub>>,
    Json(body): Json<SimulateBody>,
) -> Result<StatusCode, (StatusCode, String)> {
    hub.core
        .remote()
        .simulate(body.button)
        .map(|()| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::NOT_IMPLEMENTED, e.to_string()))
}

async fn network(State(hub): State<Arc<Hub>>) -> Json<Vec<mjq_hal::network::NetworkInterface>> {
    Json(hub.core.hal().network().interfaces())
}

#[derive(Serialize, Deserialize)]
struct WizardState {
    done: bool,
}

async fn wizard_get(State(hub): State<Arc<Hub>>) -> Json<WizardState> {
    Json(WizardState {
        done: hub.core.store().get_bool("wizard_done"),
    })
}

/// Marque l'assistant terminé, ou le relance (`done: false`, admin : #12).
async fn wizard_set(
    State(hub): State<Arc<Hub>>,
    Json(body): Json<WizardState>,
) -> ApiResult<WizardState> {
    hub.core
        .store()
        .set("wizard_done", body.done.into())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(body))
}

/// Catalogue d'apps, au format `Catalog` de `ui/src/lib/catalog/types.ts`.
/// Catégories et favoris personnels : avec les comptes (#12).
async fn catalog(State(hub): State<Arc<Hub>>) -> Result<Json<Catalog>, StatusCode> {
    hub.core.catalog().map(Json).map_err(|err| {
        eprintln!("mjq-api : lecture du catalogue impossible : {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn health(State(hub): State<Arc<Hub>>) -> Json<AppInfo> {
    Json(hub.core.info())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use mjq_hal::{Hal, HalKind};
    use tower::ServiceExt;

    fn test_core(name: &str) -> Arc<Core> {
        let dir = std::env::temp_dir().join(format!("mjqbe-api-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Arc::new(Core::with_data_dir(Hal::new(HalKind::Mock), dir))
    }

    #[tokio::test]
    async fn health_returns_app_info() {
        let core = test_core("api");
        let response = router(core)
            .oneshot(Request::get("/api/v1/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["name"], "MJQbe");
        assert_eq!(json["hal"], "mock");
    }

    #[tokio::test]
    async fn features_lists_builtin() {
        let core = test_core("api");
        let response = router(core)
            .oneshot(
                Request::get("/api/v1/features")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json.as_array().unwrap().iter().any(|f| f["id"] == "about"));
    }

    #[tokio::test]
    async fn remote_flow_over_http() {
        let core = test_core("remote");
        let app = router(core);
        let post = |uri: &str, body: &str| {
            Request::post(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap()
        };
        let r = app
            .clone()
            .oneshot(post(
                "/api/v1/features/remote/action",
                r#"{"action":"skip"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CONFLICT);
        let r = app
            .clone()
            .oneshot(post("/api/v1/features/remote/start", ""))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        let r = app
            .clone()
            .oneshot(post(
                "/api/v1/features/remote/simulate",
                r#"{"button":"up"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NO_CONTENT);
        let mut phase = String::new();
        for _ in 0..100 {
            let r = app
                .clone()
                .oneshot(
                    Request::get("/api/v1/features/remote")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let body = to_bytes(r.into_body(), 65536).await.unwrap();
            let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
            phase = json["session"]["phase"].as_str().unwrap_or("").to_owned();
            if phase == "proposed" {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(phase, "proposed");
        let r = app
            .oneshot(post("/api/v1/features/remote/cancel", ""))
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn wizard_state_persists_and_cors_is_local_only() {
        let core = test_core("wizard");
        let app = router(core);
        let r = app
            .clone()
            .oneshot(
                Request::post("/api/v1/wizard")
                    .header("content-type", "application/json")
                    .header("origin", "http://localhost:1420")
                    .body(Body::from(r#"{"done":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(
            r.headers()["access-control-allow-origin"],
            "http://localhost:1420"
        );
        let r = app
            .oneshot(
                Request::get("/api/v1/wizard")
                    .header("origin", "https://evil.example")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(r.headers().get("access-control-allow-origin").is_none());
        let body = to_bytes(r.into_body(), 1024).await.unwrap();
        assert_eq!(&body[..], br#"{"done":true}"#);
    }

    #[tokio::test]
    async fn catalog_returns_sample_apps() {
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
        let response = router(core)
            .oneshot(Request::get("/api/v1/catalog").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["apps"].as_array().unwrap().len(), 10);
        assert_eq!(json["apps"][0]["id"], "netflix");
        assert_eq!(json["apps"][0]["logo"]["kind"], "brand");
        assert_eq!(json["categories"][0]["id"], "streaming");
    }

    #[tokio::test]
    async fn devices_lists_ps4_with_update_badge() {
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
        let response = router(core)
            .oneshot(Request::get("/api/v1/devices").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 8192).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let ps4 = &json["ps4"][0];
        assert_eq!(ps4["power"], "standby");
        assert_eq!(ps4["update"], "update_available");
        assert_eq!(ps4["level"], "warn");
    }
}
