//! Garde « certificat client obligatoire » et routes d'administration des
//! certificats.
//!
//! Routes publiques (sans certificat client, pour l'enrôlement) :
//! - `GET /ca.crt` : AC racine à installer comme autorité ;
//! - `GET /crl.pem` : liste de révocation ;
//! - `GET /enroll/{jeton}` : fichier .p12, une seule fois, 15 minutes.
//!
//! Tout le reste exige un certificat client valide (connu, non révoqué, non
//! expiré). Exception : la boucle locale (écran du hub), en TLS aussi.
//!
//! Routes de la fonctionnalité `certificats` (`/api/v1/features/certificats`) :
//! - `GET /moi` : mon certificat ;
//! - `GET /` (admin) : liste ;
//! - `POST /` (admin) : création ;
//! - `POST /{serial}/revoke` (admin) : révocation.
//!
//! Un certificat client est envoyé automatiquement par le navigateur, comme
//! un cookie : toute requête qui modifie exige l'en-tête `X-MJQ-CSRF`, qu'une
//! page d'un autre site ne peut pas ajouter sans autorisation CORS.

use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Path, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::{Deserialize, Serialize};

use crate::ca::{CertKind, CertStatus, IssuedCert};
use crate::tls::{TlsPeer, TlsState};
use crate::util::now;

/// Préfixe des routes de la fonctionnalité.
pub const PREFIX: &str = "/api/v1/features/certificats";
/// En-tête anti-CSRF exigé sur toute requête qui modifie.
pub const CSRF_HEADER: &str = "x-mjq-csrf";

/// Annuaire des comptes : branché sur les comptes locaux (#12). Tant qu'ils
/// n'existent pas, [`StaticDirectory`] sert de remplaçant.
pub trait Directory: Send + Sync {
    /// Le compte existe-t-il ?
    fn exists(&self, owner: &str) -> bool;
    /// Le compte est-il administrateur ?
    fn is_admin(&self, owner: &str) -> bool;
}

/// Annuaire minimal : une liste fixe d'administrateurs, tout autre nom est
/// un utilisateur simple. Choix temporaire en attendant #12.
pub struct StaticDirectory {
    pub admins: Vec<String>,
}

impl Directory for StaticDirectory {
    fn exists(&self, _owner: &str) -> bool {
        true
    }
    fn is_admin(&self, owner: &str) -> bool {
        self.admins.iter().any(|a| a == owner)
    }
}

/// Qui fait la requête.
#[derive(Debug, Clone)]
pub enum Caller {
    /// Navigateur ou appareil authentifié par certificat client.
    Cert(IssuedCert),
    /// Écran du hub (boucle locale). Les droits viendront de la session (#14).
    LocalScreen,
}

impl Caller {
    pub fn owner(&self) -> Option<&str> {
        match self {
            Caller::Cert(c) => Some(&c.owner),
            Caller::LocalScreen => None,
        }
    }
}

/// État de l'API des certificats.
#[derive(Clone)]
pub struct PkiApi {
    pub tls: Arc<TlsState>,
    pub directory: Arc<dyn Directory>,
    /// Accepter la boucle locale sans certificat client (écran du hub).
    /// `true` en production ; `false` dans les tests de bout en bout.
    pub trust_loopback: bool,
}

fn is_public(path: &str) -> bool {
    path == "/ca.crt" || path == "/crl.pem" || path.starts_with("/enroll/")
}

fn forbidden(msg_fr: &str, msg_en: &str) -> Response {
    (
        StatusCode::FORBIDDEN,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("{msg_fr}\n{msg_en}\n"),
    )
        .into_response()
}

/// Garde à poser sur **tout** le routeur LAN (`Router::layer`).
pub async fn guard(State(api): State<PkiApi>, mut req: Request, next: Next) -> Response {
    let peer = req
        .extensions()
        .get::<ConnectInfo<TlsPeer>>()
        .map(|c| c.0.clone());
    let path = req.uri().path().to_string();

    if req.method() != Method::GET
        && req.method() != Method::HEAD
        && !req.headers().contains_key(CSRF_HEADER)
    {
        return forbidden("En-tête X-MJQ-CSRF manquant.", "Missing X-MJQ-CSRF header.");
    }

    let caller = match peer {
        Some(TlsPeer {
            client_cert: Some(der),
            ..
        }) => match api.tls.pki().identify(&der) {
            Some(c) => Some(Caller::Cert(c)),
            None => {
                return forbidden(
                    "Certificat client inconnu, révoqué ou expiré. Demandez-en un nouveau à l'administrateur.",
                    "Unknown, revoked or expired client certificate. Ask the administrator for a new one.",
                );
            }
        },
        Some(TlsPeer {
            addr,
            client_cert: None,
        }) if api.trust_loopback && is_loopback(addr.ip()) => Some(Caller::LocalScreen),
        _ => None,
    };

    match caller {
        Some(c) => {
            req.extensions_mut().insert(c);
            next.run(req).await
        }
        None if is_public(&path) => next.run(req).await,
        None => forbidden(
            "Certificat client MJQbe requis. Importez le fichier .p12 remis par l'administrateur dans votre navigateur (voir le guide).",
            "MJQbe client certificate required. Import the .p12 file given by the administrator into your browser (see the guide).",
        ),
    }
}

fn is_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    }
}

/// Routes publiques et routes de la fonctionnalité. À fusionner dans le
/// routeur LAN, puis poser [`guard`] sur l'ensemble :
///
/// ```ignore
/// let app = mjq_api::router(core)
///     .merge(mjq_pki::api::router(api.clone()))
///     .layer(axum::middleware::from_fn_with_state(api, mjq_pki::api::guard));
/// ```
pub fn router(api: PkiApi) -> Router {
    Router::new()
        .route("/ca.crt", get(ca_crt))
        .route("/crl.pem", get(crl_pem))
        .route("/enroll/{token}", get(enroll))
        .route(PREFIX, get(list).post(create))
        .route(&format!("{PREFIX}/moi"), get(me))
        .route(&format!("{PREFIX}/{{serial}}/revoke"), post(revoke))
        .with_state(api)
}

async fn ca_crt(State(api): State<PkiApi>) -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/x-x509-ca-cert"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"mjqbe-ac-racine.crt\""),
            ),
        ],
        api.tls.pki().root_pem().to_string(),
    )
        .into_response()
}

async fn crl_pem(State(api): State<PkiApi>) -> Response {
    (
        [(header::CONTENT_TYPE, "application/pkix-crl")],
        api.tls.pki().crl_pem(),
    )
        .into_response()
}

async fn enroll(State(api): State<PkiApi>, Path(token): Path<String>) -> Response {
    if token.len() != 48 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match api.tls.pki().take_enrollment(&token) {
        Some(p12) => (
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/x-pkcs12"),
                ),
                (
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("attachment; filename=\"mjqbe-certificat.p12\""),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
            p12,
        )
            .into_response(),
        None => (
            StatusCode::GONE,
            "Lien expiré ou déjà utilisé.\nLink expired or already used.\n",
        )
            .into_response(),
    }
}

/// Vue d'un certificat pour l'interface.
#[derive(Debug, Serialize)]
pub struct CertView {
    #[serde(flatten)]
    pub cert: IssuedCert,
    pub status: CertStatus,
}

impl From<IssuedCert> for CertView {
    fn from(cert: IssuedCert) -> Self {
        let status = cert.status(now());
        Self { cert, status }
    }
}

fn require_admin(api: &PkiApi, caller: &Caller) -> Result<(), Response> {
    match caller.owner() {
        Some(o) if api.directory.is_admin(o) => Ok(()),
        _ => Err(forbidden(
            "Réservé aux administrateurs.",
            "Administrators only.",
        )),
    }
}

async fn me(Extension(caller): Extension<Caller>) -> Response {
    match caller {
        Caller::Cert(c) => Json(CertView::from(c)).into_response(),
        Caller::LocalScreen => StatusCode::NO_CONTENT.into_response(),
    }
}

async fn list(State(api): State<PkiApi>, Extension(caller): Extension<Caller>) -> Response {
    if let Err(r) = require_admin(&api, &caller) {
        return r;
    }
    let mut certs: Vec<CertView> = api
        .tls
        .pki()
        .list()
        .into_iter()
        .map(CertView::from)
        .collect();
    certs.sort_by_key(|c| std::cmp::Reverse(c.cert.issued_at));
    Json(certs).into_response()
}

/// Demande de création.
#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    /// Compte (utilisateur) ou nom d'appareil.
    pub owner: String,
    /// Nom de l'appareil ou du navigateur.
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub days: Option<i64>,
    #[serde(default = "default_kind")]
    pub kind: CertKind,
    /// Appareil seulement : noms DNS (par ex. `serveur.local`).
    #[serde(default)]
    pub dns: Vec<String>,
    /// Appareil seulement : adresses IP.
    #[serde(default)]
    pub ips: Vec<IpAddr>,
}

fn default_kind() -> CertKind {
    CertKind::User
}

/// Réponse pour un certificat utilisateur : à afficher une seule fois.
#[derive(Debug, Serialize)]
pub struct CreatedUser {
    pub cert: CertView,
    /// Chemin du lien d'enrôlement (à préfixer par `https://<hub>:8443`).
    pub enroll_path: String,
    pub enroll_expires_at: i64,
    /// Mot de passe du fichier .p12.
    pub password: String,
}

/// Réponse pour un certificat d'appareil.
#[derive(Debug, Serialize)]
pub struct CreatedDevice {
    pub cert: CertView,
    pub chain_pem: String,
    pub key_pem: String,
    pub root_pem: String,
}

async fn create(
    State(api): State<PkiApi>,
    Extension(caller): Extension<Caller>,
    Json(req): Json<CreateRequest>,
) -> Response {
    if let Err(r) = require_admin(&api, &caller) {
        return r;
    }
    let by = caller.owner().unwrap_or("?").to_string();
    let pki = Arc::clone(api.tls.pki());
    match req.kind {
        CertKind::User => {
            if !api.directory.exists(req.owner.trim()) {
                return (
                    StatusCode::BAD_REQUEST,
                    "Compte inconnu.\nUnknown account.\n",
                )
                    .into_response();
            }
            let res = tokio::task::spawn_blocking(move || {
                let c = pki.issue_client(&req.owner, &req.label, req.days)?;
                let token = pki.create_enrollment(&c)?;
                Ok::<_, crate::Error>((c, token))
            })
            .await;
            match res {
                Ok(Ok((c, token))) => {
                    eprintln!(
                        "mjqbe : certificat {} créé pour {} par {by}",
                        c.info.serial, c.info.owner
                    );
                    let body = CreatedUser {
                        cert: c.info.into(),
                        enroll_path: format!("/enroll/{token}"),
                        enroll_expires_at: now() + crate::ca::validity::ENROLL_SECONDS,
                        password: c.password,
                    };
                    (StatusCode::CREATED, Json(body)).into_response()
                }
                Ok(Err(e)) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
                Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            }
        }
        CertKind::Device => {
            let res = tokio::task::spawn_blocking(move || {
                pki.issue_device(&req.owner, &req.label, &req.dns, &req.ips)
            })
            .await;
            match res {
                Ok(Ok(d)) => {
                    eprintln!(
                        "mjqbe : certificat d'appareil {} créé pour {} par {by}",
                        d.info.serial, d.info.owner
                    );
                    let body = CreatedDevice {
                        cert: d.info.into(),
                        chain_pem: d.chain_pem,
                        key_pem: d.key_pem,
                        root_pem: d.root_pem,
                    };
                    (StatusCode::CREATED, Json(body)).into_response()
                }
                Ok(Err(e)) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
                Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            }
        }
    }
}

async fn revoke(
    State(api): State<PkiApi>,
    Extension(caller): Extension<Caller>,
    Path(serial): Path<String>,
) -> Response {
    if let Err(r) = require_admin(&api, &caller) {
        return r;
    }
    let tls = Arc::clone(&api.tls);
    let res = tokio::task::spawn_blocking(move || {
        let c = tls.pki().revoke(&serial)?;
        tls.reload()?;
        Ok::<_, crate::Error>(c)
    })
    .await;
    match res {
        Ok(Ok(c)) => {
            eprintln!(
                "mjqbe : certificat {} de {} révoqué par {}",
                c.serial,
                c.owner,
                caller.owner().unwrap_or("?")
            );
            Json(CertView::from(c)).into_response()
        }
        Ok(Err(crate::Error::NotFound)) => StatusCode::NOT_FOUND.into_response(),
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
