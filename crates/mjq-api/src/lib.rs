//! API HTTP de MJQbe (`/api/v1`).
//!
//! Routeur (`GET /api/v1/health`, `/api/v1/features`) et écoute réseau
//! [`lan`] : HTTPS seulement, TLS mutuel avec la PKI de `mjq-pki` (#45, #46).
//! Les sessions et l'API Majordome arrivent avec #14 et #25.

pub mod lan;

use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use mjq_core::catalog::Catalog;
use mjq_core::feature::{FeatureManifest, Permission};
use mjq_core::features::supervision::Health;
use mjq_core::{AppInfo, Core};

/// Construit le routeur de l'API.
pub fn router(core: Arc<Core>) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/features", get(features))
        .route("/api/v1/catalog", get(catalog))
        .route(
            "/api/v1/features/supervision/health",
            get(supervision_health),
        )
        .with_state(core)
}

/// Santé du hub. TODO(#14, #19) : réserver à la session admin ; tant que le
/// serveur n'écoute que sur 127.0.0.1 et n'est pas démarré, rien n'est exposé.
async fn supervision_health(State(core): State<Arc<Core>>) -> Result<Json<Health>, StatusCode> {
    core.health()
        .map(Json)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

/// Une fonctionnalité qui expose des routes les ajoute ici, dans son propre
/// préfixe `/api/v1/features/<id>/…` (voir `docs/ajouter-une-fonctionnalite.md`).
async fn features(State(core): State<Arc<Core>>) -> Json<Vec<FeatureManifest>> {
    // Les sessions arrivent avec #14 : d'ici là, vue « tout le monde ».
    Json(core.visible_features(Permission::Everyone))
}

/// Catalogue d'apps, au format `Catalog` de `ui/src/lib/catalog/types.ts`.
/// Catégories et favoris personnels : avec les comptes (#12).
async fn catalog(State(core): State<Arc<Core>>) -> Result<Json<Catalog>, StatusCode> {
    core.catalog().map(Json).map_err(|err| {
        eprintln!("mjq-api : lecture du catalogue impossible : {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn health(State(core): State<Arc<Core>>) -> Json<AppInfo> {
    Json(core.info())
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

    #[tokio::test]
    async fn supervision_health_returns_levels() {
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
        let response = router(core)
            .oneshot(
                Request::get("/api/v1/features/supervision/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 8192).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["level"], "ok");
        assert!(json["memory"]["used_percent"].as_f64().unwrap() > 0.0);
        assert_eq!(json["services"][0]["name"], "mjqbe");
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
}
