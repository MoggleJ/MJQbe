//! API HTTP de MJQbe (`/api/v1`).
//!
//! Jalon M0 : seulement le routeur et `GET /api/v1/health`. Le serveur n'est
//! pas encore démarré par l'application : l'écoute sur 127.0.0.1 et le LAN,
//! les sessions et l'API Majordome arrivent avec l'issue #14.

pub mod admin;
pub mod auth;
pub mod majordome;
pub mod state;

use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::get};
use mjq_core::clock::Clock;
use mjq_core::db::Db;
use mjq_core::feature::{FeatureManifest, Permission};
use mjq_core::{AppInfo, Core};

pub use state::Hub;

/// Routeur avec une base en mémoire (tests de l'API de base).
pub fn router(core: Arc<Core>) -> Router {
    let db = Arc::new(Db::open_in_memory().expect("base en mémoire"));
    router_with(Hub::new(core, db, Clock::system(), false))
}

/// Construit le routeur de l'API sur un [`Hub`] (cœur + base + services).
pub fn router_with(hub: Arc<Hub>) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/features", get(features))
        .merge(auth::routes())
        .merge(admin::routes(hub.clone()))
        .merge(majordome::routes(hub.clone()))
        .with_state(hub)
}

/// Une fonctionnalité qui expose des routes les ajoute ici, dans son propre
/// préfixe `/api/v1/features/<id>/…` (voir `docs/ajouter-une-fonctionnalite.md`).
async fn features(State(hub): State<Arc<Hub>>) -> Json<Vec<FeatureManifest>> {
    // Les sessions arrivent avec #14 : d'ici là, vue « tout le monde ».
    Json(hub.core.visible_features(Permission::Everyone))
}

async fn health(State(hub): State<Arc<Hub>>) -> Json<AppInfo> {
    Json(hub.core.info())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use mjq_hal::{Hal, HalKind};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_returns_app_info() {
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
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
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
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
}
