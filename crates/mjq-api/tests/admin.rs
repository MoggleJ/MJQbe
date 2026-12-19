//! Tests d'intégration : comptes, sessions, routes admin (issues #12, #19, #20).

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use mjq_api::{Hub, router_with};
use mjq_core::Core;
use mjq_core::clock::Clock;
use mjq_hal::{Hal, HalKind};
use serde_json::{Value, json};
use tower::ServiceExt;

const PW: &str = concat!("test", "-", "valide", "-1"); // ggignore

fn app() -> Router {
    let dir = std::env::temp_dir().join(format!("mjqbe-admin-{}", std::process::id()));
    let core = Arc::new(Core::with_data_dir(Hal::new(HalKind::Mock), dir));
    router_with(Hub::new(core, Clock::system(), false))
}

struct Resp {
    status: StatusCode,
    cookie: Option<String>,
    body: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c).header("x-mjq-csrf", "1");
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap().to_string());
    let body = to_bytes(res.into_body(), 1 << 20).await.unwrap().to_vec();
    Resp {
        status,
        cookie,
        body,
    }
}

/// Premier admin + connexion + réauthentification : renvoie le cookie.
async fn admin_cookie(app: &Router) -> String {
    let r = call(
        app,
        "POST",
        "/api/v1/setup/admin",
        None,
        Some(json!({"name":"Jade","password":PW,"pin":"1234"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let r = call(
        app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({"name":"Jade","password":PW})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    let cookie = r.cookie.unwrap();
    let r = call(
        app,
        "POST",
        "/api/v1/auth/admin",
        Some(&cookie),
        Some(json!({"password":PW})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    cookie
}

async fn user_cookie(app: &Router, admin: &str, name: &str) -> (String, String) {
    let r = call(
        app,
        "POST",
        "/api/v1/admin/users",
        Some(admin),
        Some(json!({"name":name,"role":"user","password":PW})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let id = r.json()["id"].as_str().unwrap().to_string();
    let r = call(
        app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({"name":name,"password":PW})),
    )
    .await;
    (r.cookie.unwrap(), id)
}

#[tokio::test]
async fn setup_only_once_and_login_sets_secure_cookie_flags() {
    let app = app();
    let r = call(
        &app,
        "POST",
        "/api/v1/setup/admin",
        None,
        Some(json!({"name":"Jade","password":PW})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let r = call(
        &app,
        "POST",
        "/api/v1/setup/admin",
        None,
        Some(json!({"name":"Autre","password":PW})),
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    let req = Request::post("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"name":"Jade","password":PW}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let c = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        c.contains("HttpOnly") && c.contains("SameSite=Strict"),
        "{c}"
    );
}

#[tokio::test]
async fn wrong_password_is_401_and_me_needs_session() {
    let app = app();
    admin_cookie(&app).await;
    let r = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({"name":"Jade","password":"autre-valeur-9"})), // ggignore
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        call(&app, "GET", "/api/v1/me", None, None).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn non_admin_gets_403_on_every_admin_route() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let (user, uid) = user_cookie(&app, &admin, "Léo").await;
    let routes: &[(&str, String)] = &[
        ("GET", "/api/v1/admin/users".into()),
        ("POST", "/api/v1/admin/users".into()),
        ("PUT", format!("/api/v1/admin/users/{uid}")),
        ("DELETE", format!("/api/v1/admin/users/{uid}")),
        ("PUT", format!("/api/v1/admin/users/{uid}/pin")),
        ("PUT", format!("/api/v1/admin/users/{uid}/password")),
        ("GET", "/api/v1/admin/categories".into()),
        ("POST", "/api/v1/admin/categories".into()),
        ("PUT", "/api/v1/admin/categories/outils".into()),
        ("DELETE", "/api/v1/admin/categories/outils".into()),
        ("GET", "/api/v1/admin/apps".into()),
        ("POST", "/api/v1/admin/apps".into()),
        ("PUT", "/api/v1/admin/apps/netflix".into()),
        ("DELETE", "/api/v1/admin/apps/netflix".into()),
        ("GET", "/api/v1/admin/log".into()),
        ("GET", "/api/v1/admin/log.csv".into()),
    ];
    for (m, uri) in routes {
        let r = call(&app, m, uri, Some(&user), Some(json!({}))).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{m} {uri}");
        let r = call(&app, m, uri, None, Some(json!({}))).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{m} {uri} sans session");
    }
}

#[tokio::test]
async fn admin_session_without_recent_reauth_is_refused() {
    let app = app();
    admin_cookie(&app).await;
    let r = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({"name":"Jade","password":PW})),
    )
    .await;
    let fresh = r.cookie.unwrap();
    let r = call(&app, "GET", "/api/v1/admin/users", Some(&fresh), None).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.json()["error"], "admin_reauth");
}

#[tokio::test]
async fn csrf_header_is_required_to_modify() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let req = Request::post("/api/v1/admin/categories")
        .header(header::COOKIE, &admin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"name_fr":"X","name_en":"X"}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn admin_adds_web_app_visible_immediately_to_allowed_users() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let (leo, leo_id) = user_cookie(&app, &admin, "Léo").await;
    let (zoe, _) = user_cookie(&app, &admin, "Zoé").await;
    let r = call(
        &app,
        "POST",
        "/api/v1/admin/apps",
        Some(&admin),
        Some(json!({
            "id":"mon-site","name":"Mon site","type":"web","target":"https://exemple.fr",
            "default_category_id":"outils","enabled":true,"voice_openable":false,
            "visible_to":[leo_id]
        })),
    )
    .await;
    assert_eq!(
        r.status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let has = |v: Value| v.as_array().unwrap().iter().any(|a| a["id"] == "mon-site");
    assert!(has(call(&app, "GET", "/api/v1/apps", Some(&leo), None)
        .await
        .json()));
    assert!(!has(call(&app, "GET", "/api/v1/apps", Some(&zoe), None)
        .await
        .json()));
    // Adresse non http(s) refusée.
    let r = call(
        &app,
        "POST",
        "/api/v1/admin/apps",
        Some(&admin),
        Some(json!({
            "id":"mal","name":"Mal","type":"web","target":"file:///etc/passwd"
        })),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn pin_lockout_through_api_shows_in_admin_log() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let r = call(
        &app,
        "POST",
        "/api/v1/admin/users",
        Some(&admin),
        Some(json!({"name":"Léo","role":"user","pin":"4321"})),
    )
    .await;
    let id = r.json()["id"].as_str().unwrap().to_string();
    for i in 1..=5 {
        let r = call(
            &app,
            "POST",
            "/api/v1/auth/pin",
            None,
            Some(json!({"user_id":id,"pin":"0000"})),
        )
        .await;
        assert_eq!(
            r.status,
            if i < 5 {
                StatusCode::UNAUTHORIZED
            } else {
                StatusCode::LOCKED
            }
        );
    }
    let r = call(
        &app,
        "POST",
        "/api/v1/auth/pin",
        None,
        Some(json!({"user_id":id,"pin":"4321"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::LOCKED);
    let log = call(
        &app,
        "GET",
        "/api/v1/admin/log?action=pin_locked",
        Some(&admin),
        None,
    )
    .await
    .json();
    assert_eq!(log.as_array().unwrap().len(), 1);
    let csv = call(&app, "GET", "/api/v1/admin/log.csv", Some(&admin), None).await;
    assert_eq!(csv.status, StatusCode::OK);
    assert!(String::from_utf8(csv.body).unwrap().contains("pin_locked"));
}

#[tokio::test]
async fn last_admin_cannot_be_removed_and_logout_ends_session() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let me = call(&app, "GET", "/api/v1/me", Some(&admin), None)
        .await
        .json();
    let id = me["id"].as_str().unwrap();
    let r = call(
        &app,
        "DELETE",
        &format!("/api/v1/admin/users/{id}"),
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = call(&app, "POST", "/api/v1/auth/logout", Some(&admin), None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&app, "GET", "/api/v1/me", Some(&admin), None)
            .await
            .status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn profiles_list_hides_secrets() {
    let app = app();
    admin_cookie(&app).await;
    let r = call(&app, "GET", "/api/v1/auth/profiles", None, None).await;
    let text = String::from_utf8(r.body).unwrap();
    assert!(text.contains("Jade") && !text.contains("hash"));
}

#[tokio::test]
async fn supervision_health_is_admin_only() {
    let app = app();
    let admin = admin_cookie(&app).await;
    let (user, _) = user_cookie(&app, &admin, "Léo").await;
    let uri = "/api/v1/features/supervision/health";
    assert_eq!(
        call(&app, "GET", uri, None, None).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(&app, "GET", uri, Some(&user), None).await.status,
        StatusCode::FORBIDDEN
    );
    let r = call(&app, "GET", uri, Some(&admin), None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["level"], "ok");
    assert_eq!(r.json()["services"][0]["name"], "mjqbe");
}

#[tokio::test]
async fn local_and_lan_routers_share_one_hub() {
    let dir = std::env::temp_dir().join(format!("mjqbe-shared-{}", std::process::id()));
    let core = Arc::new(Core::with_data_dir(Hal::new(HalKind::Mock), dir));
    let a = mjq_api::shared_hub(&core);
    let b = mjq_api::shared_hub(&core);
    assert!(Arc::ptr_eq(&a, &b));
    let _ = mjq_api::router(core);
}
