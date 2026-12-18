//! Simulateur de Majordome (issues #24 et #25) : il s'associe avec le code,
//! ouvre YouTube, met en pause, lit l'état, puis se fait révoquer.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use mjq_api::{Hub, router_with};
use mjq_core::Core;
use mjq_core::clock::Clock;
use mjq_core::db::{Db, seed_sample_catalog};
use mjq_hal::{Hal, HalKind};
use serde_json::{Value, json};
use tower::ServiceExt;

const PW: &str = concat!("test", "-", "valide", "-1");

struct Env {
    app: Router,
    hub: Arc<Hub>,
}

fn env() -> Env {
    let db = Arc::new(Db::open_in_memory().unwrap());
    seed_sample_catalog(&db.conn()).unwrap();
    let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
    // Horloge figée : la limite de débit (10/s) devient déterministe.
    let hub = Hub::new(core, db, Clock::from_fn(|| 1_797_292_800), false);
    hub.set_cert_sha256(Some("AB:CD".into()));
    Env {
        app: router_with(hub.clone()),
        hub,
    }
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    auth: Option<(&str, &str)>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    match auth {
        Some(("cookie", v)) => req = req.header(header::COOKIE, v).header("x-mjq-csrf", "1"),
        Some((_, v)) => req = req.header(header::AUTHORIZATION, format!("Bearer {v}")),
        None => {}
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
    let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
    let mut v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    if let (Some(c), Value::Null) = (cookie, &v) {
        v = json!({ "cookie": c });
    }
    (status, v)
}

async fn admin_cookie(app: &Router) -> String {
    call(
        app,
        "POST",
        "/api/v1/setup/admin",
        None,
        Some(json!({"name":"Jade","password":PW})),
    )
    .await;
    let req = Request::post("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"name":"Jade","password":PW}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let c = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = c.split(';').next().unwrap().to_string();
    let (s, _) = call(
        app,
        "POST",
        "/api/v1/auth/admin",
        Some(("cookie", &cookie)),
        Some(json!({"password":PW})),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    cookie
}

async fn pair(e: &Env, admin: &str, name: &str) -> (String, String) {
    let (s, code) = call(
        &e.app,
        "POST",
        "/api/v1/admin/majordome/pairing",
        Some(("cookie", admin)),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, r) = call(
        &e.app,
        "POST",
        "/api/v1/majordome/pair",
        None,
        Some(json!({"code":code["code"],"client_name":name})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["cert_sha256"], "AB:CD");
    assert_eq!(r["api_version"], 1);
    assert_eq!(r["hub_name"], "mjqbe");
    let token = r["token"].as_str().unwrap().to_string();
    let (_, list) = call(
        &e.app,
        "GET",
        "/api/v1/admin/majordome",
        Some(("cookie", admin)),
        None,
    )
    .await;
    let id = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    (token, id)
}

#[tokio::test]
async fn simulator_pairs_opens_youtube_pauses_reads_state() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (token, _) = pair(&e, &admin, "Majordome salon").await;
    let b = Some(("bearer", token.as_str()));

    let (s, apps) = call(&e.app, "GET", "/api/v1/majordome/apps", b, None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(
        apps.as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == "youtube")
    );
    // Liste fermée : GitHub n'est pas marquée « ouvrable à la voix ».
    assert!(!apps.as_array().unwrap().iter().any(|a| a["id"] == "github"));

    let (s, _) = call(&e.app, "POST", "/api/v1/majordome/media/pause", b, None).await;
    assert_eq!(s, StatusCode::CONFLICT, "aucune app en cours");

    let (s, _) = call(
        &e.app,
        "POST",
        "/api/v1/majordome/apps/youtube/open",
        b,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let (_, st) = call(&e.app, "GET", "/api/v1/majordome/state", b, None).await;
    assert_eq!(st["screen"], "app");
    assert_eq!(st["app_id"], "youtube");
    assert_eq!(st["playing"], true);

    let (s, _) = call(&e.app, "POST", "/api/v1/majordome/media/pause", b, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", b, None)
            .await
            .1["playing"],
        false
    );
    let (s, _) = call(&e.app, "POST", "/api/v1/majordome/media/play", b, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = call(&e.app, "POST", "/api/v1/majordome/home", b, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", b, None)
            .await
            .1["screen"],
        "home"
    );
}

#[tokio::test]
async fn closed_list_refuses_other_or_unknown_apps() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (token, _) = pair(&e, &admin, "Maj").await;
    let b = Some(("bearer", token.as_str()));
    let (s, _) = call(
        &e.app,
        "POST",
        "/api/v1/majordome/apps/github/open",
        b,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(
        &e.app,
        "POST",
        "/api/v1/majordome/apps/inconnue/open",
        b,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(e.hub.control.state().screen, "home");
}

#[tokio::test]
async fn revoked_token_is_401_and_missing_token_is_401() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (token, id) = pair(&e, &admin, "Maj").await;
    let b = Some(("bearer", token.as_str()));
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", b, None)
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", None, None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (s, _) = call(
        &e.app,
        "DELETE",
        &format!("/api/v1/admin/majordome/{id}"),
        Some(("cookie", &admin)),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", b, None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn wrong_code_five_times_cancels_pairing() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (_, code) = call(
        &e.app,
        "POST",
        "/api/v1/admin/majordome/pairing",
        Some(("cookie", &admin)),
        None,
    )
    .await;
    let wrong = if code["code"] == "000000" {
        "111111"
    } else {
        "000000"
    };
    for i in 1..=5 {
        let (s, _) = call(
            &e.app,
            "POST",
            "/api/v1/majordome/pair",
            None,
            Some(json!({"code":wrong,"client_name":"x"})),
        )
        .await;
        assert_eq!(
            s,
            if i < 5 {
                StatusCode::UNAUTHORIZED
            } else {
                StatusCode::TOO_MANY_REQUESTS
            }
        );
    }
    let (s, _) = call(
        &e.app,
        "POST",
        "/api/v1/majordome/pair",
        None,
        Some(json!({"code":code["code"],"client_name":"x"})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn eleventh_request_in_a_second_is_429() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (token, _) = pair(&e, &admin, "Maj").await;
    let b = Some(("bearer", token.as_str()));
    for _ in 0..10 {
        assert_eq!(
            call(&e.app, "GET", "/api/v1/majordome/state", b, None)
                .await
                .0,
            StatusCode::OK
        );
    }
    assert_eq!(
        call(&e.app, "GET", "/api/v1/majordome/state", b, None)
            .await
            .0,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn pairing_requires_admin_and_unconfigured_indicator_is_hidden_without_errors() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (s, _) = call(
        &e.app,
        "POST",
        "/api/v1/admin/majordome/pairing",
        None,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, ind) = call(
        &e.app,
        "GET",
        "/api/v1/integrations",
        Some(("cookie", &admin)),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(ind["majordome"]["configured"], false);
    // Zéro erreur au journal : aucune entrée « majordome » sans Majordome.
    let (_, log) = call(
        &e.app,
        "GET",
        "/api/v1/admin/log",
        Some(("cookie", &admin)),
        None,
    )
    .await;
    assert!(
        !log.as_array()
            .unwrap()
            .iter()
            .any(|l| l["source"] == "majordome")
    );
    pair(&e, &admin, "Maj").await;
    let (_, ind) = call(
        &e.app,
        "GET",
        "/api/v1/integrations",
        Some(("cookie", &admin)),
        None,
    )
    .await;
    assert_eq!(ind["majordome"]["status"], "ok");
}

#[tokio::test]
async fn every_call_is_logged_with_source_majordome() {
    let e = env();
    let admin = admin_cookie(&e.app).await;
    let (token, _) = pair(&e, &admin, "Salon").await;
    let b = Some(("bearer", token.as_str()));
    call(
        &e.app,
        "POST",
        "/api/v1/majordome/apps/youtube/open",
        b,
        None,
    )
    .await;
    let (_, log) = call(
        &e.app,
        "GET",
        "/api/v1/admin/log?action=majordome_open",
        Some(("cookie", &admin)),
        None,
    )
    .await;
    let l = &log.as_array().unwrap()[0];
    assert_eq!(l["source"], "majordome");
    assert!(l["detail"].as_str().unwrap().contains("Salon"));
}
