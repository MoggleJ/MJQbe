//! PKI personnelle de MJQbe et TLS mutuel.
//!
//! - [`ca`] : AC racine (clé scellée par la phrase de secours) et AC
//!   intermédiaire, certificat du hub renouvelé automatiquement, certificats
//!   clients (navigateurs, export PKCS#12) et appareils, révocation (CRL).
//! - [`tls`] : configurations rustls (serveur à certificat client, client
//!   vers le serveur maison), rechargement à chaud et écoute axum en TLS.
//! - [`api`] : garde « certificat client obligatoire » et routes
//!   d'administration `/api/v1/features/certificats/…`.
//!
//! Aucune dépendance réseau : tout fonctionne hors ligne. Voir
//! `docs/securite-pki.md`.

pub mod api;
pub mod bootstrap;
pub mod ca;
mod seal;
pub mod tls;
mod util;

pub use ca::{
    CertKind, CertStatus, HubIdentity, HubNames, IssuedCert, NewClientCert, NewDeviceCert, Opened,
    Pki,
};
pub use util::{fingerprint, now};

/// Erreurs de la PKI.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("entrée/sortie : {0}")]
    Io(String),
    #[error("fichier de la PKI illisible ou corrompu : {0}")]
    Corrupt(String),
    #[error("une PKI existe déjà dans ce dossier")]
    AlreadyExists,
    #[error("phrase de secours trop courte (12 caractères minimum)")]
    WeakPassphrase,
    #[error("phrase de secours incorrecte")]
    BadPassphrase,
    #[error("certificat introuvable")]
    NotFound,
    #[error("valeur refusée : {0}")]
    Invalid(&'static str),
    #[error("cryptographie : {0}")]
    Crypto(&'static str),
    #[error("certificat : {0}")]
    Cert(#[from] rcgen::Error),
    #[error("PKCS#12 : {0}")]
    P12(String),
    #[error("TLS : {0}")]
    Tls(String),
    #[error("JSON : {0}")]
    Json(#[from] serde_json::Error),
    #[error("verrou interne empoisonné")]
    Poisoned,
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

impl From<rustls::Error> for Error {
    fn from(e: rustls::Error) -> Self {
        Self::Tls(e.to_string())
    }
}
