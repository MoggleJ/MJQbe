//! État du réseau (étape « Réseau » de l'assistant, zone « Connecté »).

use serde::Serialize;

/// Type d'interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkKind {
    Ethernet,
    Wifi,
}

/// Interface réseau physique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NetworkInterface {
    pub name: String,
    pub kind: NetworkKind,
    /// Lien actif (câble branché ou Wi-Fi associé).
    pub up: bool,
}

/// Lecture de l'état du réseau.
pub trait NetworkInfo: Send + Sync {
    /// Interfaces physiques (sans `lo` ni interfaces virtuelles).
    fn interfaces(&self) -> Vec<NetworkInterface>;
}
