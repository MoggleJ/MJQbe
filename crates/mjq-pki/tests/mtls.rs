//! Tests de bout en bout : vrai serveur HTTPS sur 127.0.0.1, vrais clients
//! rustls, certificats émis par la PKI.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::routing::get;
use axum::{Router, middleware};
use mjq_pki::api::{self, PkiApi, StaticDirectory};
use mjq_pki::tls::{TlsListener, TlsState};
use mjq_pki::{HubNames, Pki};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, RootCertStore};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

struct Hub {
    _dir: tempfile::TempDir,
    addr: SocketAddr,
    state: Arc<TlsState>,
    pki: Arc<Pki>,
}

async fn start_hub() -> Hub {
    let dir = tempfile::tempdir().unwrap();
    let pki = Arc::new(Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap());
    let names = HubNames::with_defaults(Some("mjqbe-test"), std::iter::empty::<IpAddr>());
    let state = TlsState::new(Arc::clone(&pki), names).unwrap();
    let api_state = PkiApi {
        tls: Arc::clone(&state),
        directory: Arc::new(StaticDirectory {
            admins: vec!["admin".into()],
        }),
        trust_loopback: false,
    };
    let app = Router::new()
        .route("/api/v1/health", get(|| async { "ok" }))
        .merge(api::router(api_state.clone()))
        .layer(middleware::from_fn_with_state(api_state, api::guard));
    let listener = TlsListener::bind("127.0.0.1:0".parse().unwrap(), Arc::clone(&state))
        .await
        .unwrap();
    let addr = axum::serve::Listener::local_addr(&listener).unwrap().addr;
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<mjq_pki::tls::TlsPeer>(),
        )
        .await
        .unwrap();
    });
    Hub {
        _dir: dir,
        addr,
        state,
        pki,
    }
}

type Identity = (Vec<CertificateDer<'static>>, PrivateKeyDer<'static>);

/// Ouvre le .p12 comme le ferait un navigateur.
fn identity_from_p12(p12: &[u8], password: &str) -> Identity {
    let ks = p12_keystore::KeyStore::from_pkcs12(
        p12,
        password,
        p12_keystore::Pkcs12ImportPolicy::Relaxed,
    )
    .unwrap();
    let (_, chain) = ks.private_key_chain().unwrap();
    let certs = chain
        .certs()
        .iter()
        .map(|c| CertificateDer::from(c.as_der().to_vec()))
        .collect();
    let key = PrivateKeyDer::try_from(chain.key().as_der().to_vec()).unwrap();
    (certs, key)
}

fn client_config(pki: &Pki, id: Option<Identity>) -> Arc<ClientConfig> {
    let mut roots = RootCertStore::empty();
    roots.add(pki.root_der().clone()).unwrap();
    let b = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots);
    Arc::new(match id {
        Some((certs, key)) => b.with_client_auth_cert(certs, key).unwrap(),
        None => b.with_no_client_auth(),
    })
}

async fn connect(
    addr: SocketAddr,
    cfg: Arc<ClientConfig>,
) -> std::io::Result<tokio_rustls::client::TlsStream<TcpStream>> {
    let tcp = TcpStream::connect(addr).await?;
    TlsConnector::from(cfg)
        .connect(ServerName::try_from("mjqbe.local").unwrap(), tcp)
        .await
}

/// Une requête HTTP/1.1 sur une connexion TLS existante ; renvoie (statut, corps).
async fn request_on(
    s: &mut tokio_rustls::client::TlsStream<TcpStream>,
    method: &str,
    path: &str,
    body: Option<&str>,
    csrf: bool,
    close: bool,
) -> std::io::Result<(u16, Vec<u8>)> {
    let body = body.unwrap_or("");
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: mjqbe.local\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
        body.len()
    );
    if csrf {
        req.push_str("X-MJQ-CSRF: 1\r\n");
    }
    if close {
        req.push_str("Connection: close\r\n");
    }
    req.push_str("\r\n");
    req.push_str(body);
    s.write_all(req.as_bytes()).await?;
    // Lecture de l'en-tête puis du corps (Content-Length).
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = s.read(&mut tmp).await?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
            let len = head
                .lines()
                .find_map(|l| {
                    l.strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            if buf.len() >= pos + 4 + len {
                let status = head[9..12].parse().unwrap();
                return Ok((status, buf[pos + 4..pos + 4 + len].to_vec()));
            }
        }
    }
    Err(std::io::Error::other("connexion fermée"))
}

async fn request(
    addr: SocketAddr,
    cfg: Arc<ClientConfig>,
    method: &str,
    path: &str,
    body: Option<&str>,
    csrf: bool,
) -> std::io::Result<(u16, Vec<u8>)> {
    let mut s = connect(addr, cfg).await?;
    request_on(&mut s, method, path, body, csrf, true).await
}

#[tokio::test]
async fn full_client_certificate_flow() {
    let hub = start_hub().await;
    let anon = client_config(&hub.pki, None);

    // Sans certificat : seule l'AC et l'enrôlement répondent.
    let (st, _) = request(hub.addr, anon.clone(), "GET", "/api/v1/health", None, false)
        .await
        .unwrap();
    assert_eq!(st, 403);
    let (st, body) = request(hub.addr, anon.clone(), "GET", "/ca.crt", None, false)
        .await
        .unwrap();
    assert_eq!(st, 200);
    assert!(
        String::from_utf8(body)
            .unwrap()
            .contains("BEGIN CERTIFICATE")
    );
    let (st, _) = request(hub.addr, anon.clone(), "GET", "/crl.pem", None, false)
        .await
        .unwrap();
    assert_eq!(st, 200);

    // Premier certificat admin (créé au premier démarrage côté application).
    let admin = hub.pki.issue_client("admin", "test", None).unwrap();
    let admin_cfg = client_config(
        &hub.pki,
        Some(identity_from_p12(&admin.p12, &admin.password)),
    );
    let (st, _) = request(
        hub.addr,
        admin_cfg.clone(),
        "GET",
        "/api/v1/health",
        None,
        false,
    )
    .await
    .unwrap();
    assert_eq!(st, 200);

    // L'admin crée un certificat pour Jade ; sans en-tête CSRF, refus.
    let create = r#"{"owner":"jade","label":"Firefox du salon"}"#;
    let (st, _) = request(
        hub.addr,
        admin_cfg.clone(),
        "POST",
        api::PREFIX,
        Some(create),
        false,
    )
    .await
    .unwrap();
    assert_eq!(st, 403);
    let (st, body) = request(
        hub.addr,
        admin_cfg.clone(),
        "POST",
        api::PREFIX,
        Some(create),
        true,
    )
    .await
    .unwrap();
    assert_eq!(st, 201, "{}", String::from_utf8_lossy(&body));
    let created: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let path = created["enroll_path"].as_str().unwrap().to_string();
    let password = created["password"].as_str().unwrap().to_string();
    let serial = created["cert"]["serial"].as_str().unwrap().to_string();

    // Jade télécharge son .p12 sans certificat, une seule fois.
    let (st, p12) = request(hub.addr, anon.clone(), "GET", &path, None, false)
        .await
        .unwrap();
    assert_eq!(st, 200);
    let (st, _) = request(hub.addr, anon.clone(), "GET", &path, None, false)
        .await
        .unwrap();
    assert_eq!(st, 410);

    let jade_cfg = client_config(&hub.pki, Some(identity_from_p12(&p12, &password)));
    let (st, _) = request(
        hub.addr,
        jade_cfg.clone(),
        "GET",
        "/api/v1/health",
        None,
        false,
    )
    .await
    .unwrap();
    assert_eq!(st, 200);
    let (st, body) = request(
        hub.addr,
        jade_cfg.clone(),
        "GET",
        &format!("{}/moi", api::PREFIX),
        None,
        false,
    )
    .await
    .unwrap();
    assert_eq!(st, 200);
    assert!(String::from_utf8_lossy(&body).contains("\"owner\":\"jade\""));
    // Jade n'est pas admin.
    let (st, _) = request(hub.addr, jade_cfg.clone(), "GET", api::PREFIX, None, false)
        .await
        .unwrap();
    assert_eq!(st, 403);

    // Connexion ouverte avant la révocation…
    let mut open = connect(hub.addr, jade_cfg.clone()).await.unwrap();
    let (st, _) = request_on(&mut open, "GET", "/api/v1/health", None, false, false)
        .await
        .unwrap();
    assert_eq!(st, 200);

    // L'admin révoque le certificat de Jade.
    let (st, body) = request(
        hub.addr,
        admin_cfg.clone(),
        "POST",
        &format!("{}/{serial}/revoke", api::PREFIX),
        None,
        true,
    )
    .await
    .unwrap();
    assert_eq!(st, 200, "{}", String::from_utf8_lossy(&body));

    // …coupée à la requête suivante ; et les nouvelles connexions échouent
    // dès la poignée de main (CRL) ou au plus tard sur la garde.
    let (st, _) = request_on(&mut open, "GET", "/api/v1/health", None, false, true)
        .await
        .unwrap();
    assert_eq!(st, 403);
    match request(hub.addr, jade_cfg, "GET", "/api/v1/health", None, false).await {
        Err(_) => {}
        Ok((st, _)) => assert_eq!(st, 403),
    }

    // L'admin voit les deux certificats, dont un révoqué.
    let (st, body) = request(hub.addr, admin_cfg, "GET", api::PREFIX, None, false)
        .await
        .unwrap();
    assert_eq!(st, 200);
    let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|c| c["status"] == "revoked")
    );
}

#[tokio::test]
async fn foreign_client_certificate_is_rejected() {
    let hub = start_hub().await;
    // Un certificat émis par une autre PKI MJQbe (autre hub) est refusé.
    let other_dir = tempfile::tempdir().unwrap();
    let other = Pki::create(other_dir.path(), "phrase-de-secours-de-test").unwrap();
    let c = other.issue_client("admin", "intrus", None).unwrap();
    let cfg = client_config(&hub.pki, Some(identity_from_p12(&c.p12, &c.password)));
    match request(hub.addr, cfg, "GET", "/api/v1/health", None, false).await {
        Err(_) => {}
        Ok((st, _)) => panic!("certificat étranger accepté (statut {st})"),
    }
}

#[tokio::test]
async fn plain_http_is_never_served() {
    let hub = start_hub().await;
    let mut tcp = TcpStream::connect(hub.addr).await.unwrap();
    tcp.write_all(b"GET /api/v1/health HTTP/1.1\r\nHost: x\r\n\r\n")
        .await
        .unwrap();
    let mut buf = Vec::new();
    let _ = tcp.read_to_end(&mut buf).await;
    assert!(!String::from_utf8_lossy(&buf).contains("200 OK"));
    assert!(!String::from_utf8_lossy(&buf).contains("ok"));
}

#[tokio::test]
async fn server_certificate_rotates_without_downtime() {
    let hub = start_hub().await;
    let admin = hub.pki.issue_client("admin", "", None).unwrap();
    let cfg = client_config(
        &hub.pki,
        Some(identity_from_p12(&admin.p12, &admin.password)),
    );

    let mut kept = connect(hub.addr, cfg.clone()).await.unwrap();
    let before = kept.get_ref().1.peer_certificates().unwrap()[0].clone();
    let (st, _) = request_on(&mut kept, "GET", "/api/v1/health", None, false, false)
        .await
        .unwrap();
    assert_eq!(st, 200);

    // Nouvelle adresse IP : le certificat du hub est réémis à chaud.
    hub.state.set_names(HubNames::with_defaults(
        Some("mjqbe-test"),
        [IpAddr::from([192, 168, 1, 50])],
    ));
    assert!(hub.state.maintain().unwrap());
    assert!(!hub.state.maintain().unwrap());

    // La connexion déjà ouverte continue…
    let (st, _) = request_on(&mut kept, "GET", "/api/v1/health", None, false, true)
        .await
        .unwrap();
    assert_eq!(st, 200);
    // …et les nouvelles reçoivent le nouveau certificat.
    let fresh = connect(hub.addr, cfg).await.unwrap();
    let after = fresh.get_ref().1.peer_certificates().unwrap()[0].clone();
    assert_ne!(before, after);
}

#[tokio::test]
async fn home_server_link_is_mutual_tls() {
    // Le serveur maison reçoit un certificat d'appareil de la PKI et n'accepte
    // que les clients de la même PKI ; le hub s'y connecte avec son identité.
    let hub = start_hub().await;
    let dev = hub
        .pki
        .issue_device("serveur", "Serveur maison", &["serveur.local".into()], &[])
        .unwrap();
    use rustls::pki_types::pem::PemObject;
    let chain: Vec<CertificateDer<'static>> =
        CertificateDer::pem_slice_iter(dev.chain_pem.as_bytes())
            .collect::<Result<_, _>>()
            .unwrap();
    let key = PrivateKeyDer::from_pem_slice(dev.key_pem.as_bytes()).unwrap();
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(dev.root_pem.as_bytes()).unwrap())
        .unwrap();
    let verifier =
        rustls::server::WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider())
            .build()
            .unwrap();
    let server_cfg = rustls::ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_client_cert_verifier(verifier)
        .with_single_cert(chain, key)
        .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(server_cfg));
    let tcp = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = tcp.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (s, _) = tcp.accept().await.unwrap();
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                if let Ok(mut tls) = acceptor.accept(s).await {
                    let _ = tls.write_all(b"bonjour").await;
                    let _ = tls.shutdown().await;
                }
            });
        }
    });

    let name = ServerName::try_from("serveur.local").unwrap();
    // Le hub, avec son identité : accepté.
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut s = TlsConnector::from(hub.state.client_config().unwrap())
        .connect(name.clone(), tcp)
        .await
        .unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    assert_eq!(buf, b"bonjour");

    // Sans certificat client : refusé.
    let tcp = TcpStream::connect(addr).await.unwrap();
    let res = async {
        let mut s = TlsConnector::from(client_config(&hub.pki, None))
            .connect(name, tcp)
            .await?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await?;
        Ok::<_, std::io::Error>(buf)
    }
    .await;
    assert!(res.is_err() || res.unwrap().is_empty());
}
