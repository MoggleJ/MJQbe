//! Réseau simulé : un port Ethernet connecté.

use crate::network::{NetworkInfo, NetworkInterface, NetworkKind};

#[derive(Debug, Clone, Default)]
pub struct MockNetwork;

impl NetworkInfo for MockNetwork {
    fn interfaces(&self) -> Vec<NetworkInterface> {
        vec![NetworkInterface {
            name: "eth0".into(),
            kind: NetworkKind::Ethernet,
            up: true,
        }]
    }
}
