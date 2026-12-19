//! TLS : configurations rustls, rechargement à chaud et écoute pour axum.
//!
//! Le serveur exige TLS sur toutes les connexions (aucune écoute en clair).
//! Le certificat client est **demandé** à chaque poignée de main et vérifié
//! (chaîne vers l'AC MJQbe, CRL) ; son absence n'est tolérée qu'au niveau
//! TLS, pour l'enrôlement : la garde HTTP ([`crate::api::guard`]) refuse
//! ensuite tout le reste sans certificat valide.
//!
//! Renouvellement sans coupure : chaque nouvelle connexion lit la
//! configuration courante ; remplacer celle-ci n'interrompt pas les
//! connexions ouvertes.

use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use rustls::crypto::CryptoProvider;
use rustls::server::WebPkiClientVerifier;
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use rustls_pki_types::CertificateDer;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

use crate::Error;
use crate::ca::{HubIdentity, HubNames, Pki};

/// Intervalle entre deux contrôles (certificat du hub, CRL).
pub const MAINTENANCE_INTERVAL: Duration = Duration::from_secs(6 * 3600);
/// Délai maximal d'une poignée de main TLS.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// Poignées de main simultanées au plus (Pi 4 2 Go).
pub const MAX_PENDING_HANDSHAKES: usize = 32;

/// Fournisseur `ring` : léger, sans C++ ni cmake, simple à compiler pour
/// arm64. (rustls le marque obsolète faute d'échange de clés post-quantique ;
/// passage à `aws-lc-rs` envisageable plus tard, voir docs/securite-pki.md.)
#[allow(deprecated)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn roots(pki: &Pki) -> Result<RootCertStore, Error> {
    let mut roots = RootCertStore::empty();
    roots.add(pki.root_der().clone())?;
    Ok(roots)
}

fn build_server_config(pki: &Pki, id: &HubIdentity) -> Result<ServerConfig, Error> {
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots(pki)?), provider())
        .with_crls([pki.crl()])
        .only_check_end_entity_revocation()
        .allow_unauthenticated()
        .build()
        .map_err(|e| Error::Tls(e.to_string()))?;
    let mut cfg = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()?
        .with_client_cert_verifier(verifier)
        .with_single_cert(id.chain.clone(), id.key.clone_key())?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(cfg)
}

/// État TLS partagé : PKI, noms du hub, configuration serveur courante.
pub struct TlsState {
    pki: Arc<Pki>,
    names: RwLock<HubNames>,
    identity: RwLock<HubIdentity>,
    server: RwLock<Arc<ServerConfig>>,
}

impl TlsState {
    /// Prépare l'identité du hub (la crée ou la renouvelle si besoin).
    pub fn new(pki: Arc<Pki>, names: HubNames) -> Result<Arc<Self>, Error> {
        let (identity, _) = pki.hub_identity(&names)?;
        let server = Arc::new(build_server_config(&pki, &identity)?);
        Ok(Arc::new(Self {
            pki,
            names: RwLock::new(names),
            identity: RwLock::new(identity),
            server: RwLock::new(server),
        }))
    }

    pub fn pki(&self) -> &Arc<Pki> {
        &self.pki
    }

    /// Configuration à utiliser pour la prochaine connexion.
    pub fn server_config(&self) -> Arc<ServerConfig> {
        self.server
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|p| p.into_inner().clone())
    }

    /// Échéance du certificat du hub actuellement servi.
    pub fn hub_expires_at(&self) -> i64 {
        self.identity.read().map(|i| i.expires_at).unwrap_or(0)
    }

    /// Reconstruit la configuration (après une révocation, par exemple).
    pub fn reload(&self) -> Result<(), Error> {
        let id = self.identity.read().map_err(|_| Error::Poisoned)?.clone();
        let cfg = Arc::new(build_server_config(&self.pki, &id)?);
        *self.server.write().map_err(|_| Error::Poisoned)? = cfg;
        Ok(())
    }

    /// Change les noms du hub (nouvelle adresse IP…) : le certificat sera
    /// réémis au prochain [`TlsState::maintain`].
    pub fn set_names(&self, names: HubNames) {
        if let Ok(mut n) = self.names.write() {
            *n = names;
        }
    }

    /// Contrôle périodique : CRL à rafraîchir, certificat du hub à
    /// renouveler. Renvoie `true` si la configuration a changé.
    pub fn maintain(&self) -> Result<bool, Error> {
        let crl_changed = self.pki.refresh_crl_if_due()?;
        let names = self.names.read().map_err(|_| Error::Poisoned)?.clone();
        let (id, renewed) = self.pki.hub_identity(&names)?;
        if renewed {
            *self.identity.write().map_err(|_| Error::Poisoned)? = id;
        }
        if renewed || crl_changed {
            self.reload()?;
        }
        Ok(renewed || crl_changed)
    }

    /// Lance le contrôle périodique en tâche de fond.
    pub fn spawn_maintenance(self: &Arc<Self>, every: Duration) -> tokio::task::JoinHandle<()> {
        let state = Arc::clone(self);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(every);
            loop {
                tick.tick().await;
                let s = Arc::clone(&state);
                match tokio::task::spawn_blocking(move || s.maintain()).await {
                    Ok(Ok(true)) => eprintln!("mjqbe : certificat ou CRL renouvelé"),
                    Ok(Ok(false)) => {}
                    Ok(Err(e)) => eprintln!("mjqbe : renouvellement TLS impossible : {e}"),
                    Err(e) => eprintln!("mjqbe : tâche de renouvellement : {e}"),
                }
            }
        })
    }

    /// Configuration client du hub vers un appareil de la PKI (serveur
    /// maison) : seule l'AC MJQbe est de confiance, et le hub présente son
    /// propre certificat (TLS mutuel).
    pub fn client_config(&self) -> Result<Arc<ClientConfig>, Error> {
        let id = self.identity.read().map_err(|_| Error::Poisoned)?.clone();
        let cfg = ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots(&self.pki)?)
            .with_client_auth_cert(id.chain, id.key)?;
        Ok(Arc::new(cfg))
    }
}

/// Pair TLS : adresse et certificat client présenté (s'il y en a un).
#[derive(Debug, Clone)]
pub struct TlsPeer {
    pub addr: SocketAddr,
    pub client_cert: Option<CertificateDer<'static>>,
}

/// Écoute TCP + poignées de main TLS en parallèle, utilisable par
/// `axum::serve`. Une poignée de main lente ne bloque pas les autres.
pub struct TlsListener {
    local: SocketAddr,
    rx: mpsc::Receiver<(TlsStream<TcpStream>, TlsPeer)>,
}

impl TlsListener {
    pub async fn bind(addr: SocketAddr, state: Arc<TlsState>) -> std::io::Result<Self> {
        let tcp = TcpListener::bind(addr).await?;
        let local = tcp.local_addr()?;
        let (tx, rx) = mpsc::channel(MAX_PENDING_HANDSHAKES);
        let permits = Arc::new(Semaphore::new(MAX_PENDING_HANDSHAKES));
        tokio::spawn(async move {
            loop {
                let (sock, addr) = match tcp.accept().await {
                    Ok(x) => x,
                    Err(_) => {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                };
                let Ok(permit) = permits.clone().acquire_owned().await else {
                    return;
                };
                if tx.is_closed() {
                    return;
                }
                let acceptor = TlsAcceptor::from(state.server_config());
                let tx = tx.clone();
                tokio::spawn(async move {
                    let _permit = permit;
                    let Ok(Ok(stream)) =
                        tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(sock)).await
                    else {
                        return;
                    };
                    let client_cert = stream
                        .get_ref()
                        .1
                        .peer_certificates()
                        .and_then(|c| c.first())
                        .map(|c| c.clone().into_owned());
                    let _ = tx.send((stream, TlsPeer { addr, client_cert })).await;
                });
            }
        });
        Ok(Self { local, rx })
    }
}

impl Listener for TlsListener {
    type Io = TlsStream<TcpStream>;
    type Addr = TlsPeer;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.rx.recv().await {
            Some(x) => x,
            // L'écoute TCP s'est arrêtée : plus rien n'arrivera.
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        Ok(TlsPeer {
            addr: self.local,
            client_cert: None,
        })
    }
}

impl Connected<IncomingStream<'_, TlsListener>> for TlsPeer {
    fn connect_info(stream: IncomingStream<'_, TlsListener>) -> Self {
        stream.remote_addr().clone()
    }
}

/// Sert `router` en HTTPS sur `addr`. Ne revient qu'en cas d'erreur.
pub async fn serve(
    addr: SocketAddr,
    state: Arc<TlsState>,
    router: axum::Router,
) -> std::io::Result<()> {
    let listener = TlsListener::bind(addr, state).await?;
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<TlsPeer>(),
    )
    .await
}
