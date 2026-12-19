//! Écoute réseau de MJQbe : **HTTPS uniquement**, certificat client exigé
//! (TLS mutuel) pour tout appareil du LAN. Aucune écoute HTTP en clair, ni
//! sur le LAN ni sur la boucle locale.
//!
//! Démarrage : ouvre (ou crée au premier démarrage) la PKI dans le dossier
//! de données, prépare le certificat du hub, lance son renouvellement
//! automatique et sert l'API et l'interface sur `0.0.0.0:8443`.

use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::middleware;
use mjq_core::Core;
use mjq_pki::HubNames;
use mjq_pki::api::{PkiApi, StaticDirectory};
use mjq_pki::bootstrap::{FIRST_ADMIN, FirstStart, open_or_bootstrap};
use mjq_pki::tls::{MAINTENANCE_INTERVAL, TlsListener, TlsPeer, TlsState};

/// Port HTTPS par défaut.
pub const DEFAULT_PORT: u16 = 8443;
/// Intervalle de contrôle de l'adresse IP du hub.
const NAMES_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// Réglages de l'écoute.
#[derive(Debug, Clone)]
pub struct LanConfig {
    /// Dossier des données (`MJQ_DATA_DIR`, sinon `~/.local/share/mjqbe`).
    pub data_dir: PathBuf,
    pub addr: SocketAddr,
}

impl LanConfig {
    /// Réglages depuis l'environnement : `MJQ_DATA_DIR`, `MJQ_LAN_ADDR`.
    pub fn from_env() -> Self {
        let data_dir = std::env::var_os("MJQ_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("XDG_DATA_HOME").map(|d| PathBuf::from(d).join("mjqbe")))
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/mjqbe"))
            })
            .unwrap_or_else(|| PathBuf::from("/var/lib/mjqbe"));
        let addr = std::env::var("MJQ_LAN_ADDR")
            .ok()
            .and_then(|a| a.parse().ok())
            .unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT)));
        Self { data_dir, addr }
    }
}

/// Erreur de démarrage.
#[derive(Debug)]
pub enum LanError {
    Pki(mjq_pki::Error),
    Io(std::io::Error),
}

impl std::fmt::Display for LanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pki(e) => write!(f, "PKI : {e}"),
            Self::Io(e) => write!(f, "écoute réseau : {e}"),
        }
    }
}

impl std::error::Error for LanError {}

/// Serveur démarré.
pub struct Lan {
    pub tls: Arc<TlsState>,
    pub local_addr: SocketAddr,
    /// `Some` au premier démarrage : où trouver la phrase de secours et le
    /// premier certificat admin.
    pub first_start: Option<FirstStart>,
}

/// Noms actuels du hub : nom d'hôte, adresse IP principale.
pub fn current_names() -> HubNames {
    let hostname = std::fs::read_to_string("/etc/hostname").ok();
    HubNames::with_defaults(hostname.as_deref(), primary_ip())
}

/// Adresse IP de sortie par défaut. `connect` sur UDP ne transmet aucun
/// paquet : il choisit seulement l'interface. Fonctionne hors ligne tant
/// qu'une route par défaut existe ; sinon, rien.
fn primary_ip() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then_some(ip)
}

/// Démarre l'écoute HTTPS (à appeler dans un runtime tokio).
pub async fn start(core: Arc<Core>, cfg: LanConfig) -> Result<Lan, LanError> {
    let data_dir = cfg.data_dir.clone();
    let (pki, first_start) = tokio::task::spawn_blocking(move || open_or_bootstrap(&data_dir))
        .await
        .map_err(|e| LanError::Io(std::io::Error::other(e)))?
        .map_err(LanError::Pki)?;
    let tls = TlsState::new(pki, current_names()).map_err(LanError::Pki)?;
    tls.spawn_maintenance(MAINTENANCE_INTERVAL);

    // Adresse IP changée (box redémarrée…) : certificat réémis à chaud.
    let watch = Arc::clone(&tls);
    tokio::spawn(async move {
        let mut last = current_names();
        let mut tick = tokio::time::interval(NAMES_INTERVAL);
        loop {
            tick.tick().await;
            let names = current_names();
            if names != last {
                watch.set_names(names.clone());
                last = names;
                let w = Arc::clone(&watch);
                if let Ok(Err(e)) = tokio::task::spawn_blocking(move || w.maintain()).await {
                    eprintln!("mjqbe : certificat du hub non réémis : {e}");
                }
            }
        }
    });

    let api = PkiApi {
        tls: Arc::clone(&tls),
        // Choix temporaire : en attendant les comptes (#12), seul le compte
        // créé au premier démarrage est administrateur.
        directory: Arc::new(StaticDirectory {
            admins: vec![FIRST_ADMIN.to_string()],
        }),
        trust_loopback: true,
    };
    let app = crate::router(core)
        .merge(mjq_pki::api::router(api.clone()))
        .layer(middleware::from_fn_with_state(api, mjq_pki::api::guard));

    let listener = TlsListener::bind(cfg.addr, Arc::clone(&tls))
        .await
        .map_err(LanError::Io)?;
    let local_addr = axum::serve::Listener::local_addr(&listener)
        .map_err(LanError::Io)?
        .addr;
    tokio::spawn(async move {
        if let Err(e) = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<TlsPeer>(),
        )
        .await
        {
            eprintln!("mjqbe : serveur HTTPS arrêté : {e}");
        }
    });
    Ok(Lan {
        tls,
        local_addr,
        first_start,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mjq_hal::{Hal, HalKind};

    #[tokio::test]
    async fn starts_offline_and_bootstraps_once() {
        let dir = tempfile::tempdir().unwrap();
        let core = Arc::new(Core::new(Hal::new(HalKind::Mock)));
        let cfg = LanConfig {
            data_dir: dir.path().to_path_buf(),
            addr: "127.0.0.1:0".parse().unwrap(),
        };
        let lan = start(Arc::clone(&core), cfg.clone()).await.unwrap();
        assert_ne!(lan.local_addr.port(), 0);
        let first = lan.first_start.expect("premier démarrage");
        assert!(first.dir.join("admin.p12").exists());
        assert!(lan.tls.hub_expires_at() > mjq_pki::now());
        // Plain HTTP : jamais de réponse HTTP.
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut tcp = tokio::net::TcpStream::connect(lan.local_addr)
            .await
            .unwrap();
        tcp.write_all(b"GET /api/v1/health HTTP/1.1\r\nHost: x\r\n\r\n")
            .await
            .unwrap();
        let mut buf = Vec::new();
        let _ = tcp.read_to_end(&mut buf).await;
        assert!(!String::from_utf8_lossy(&buf).starts_with("HTTP/1.1 200"));

        let again = start(core, cfg).await.unwrap();
        assert!(again.first_start.is_none());
    }
}
