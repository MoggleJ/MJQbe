//! Interfaces lues dans `/sys/class/net`.

use std::path::Path;

use crate::network::{NetworkInfo, NetworkInterface, NetworkKind};

const SYS_NET: &str = "/sys/class/net";

#[derive(Debug, Clone, Default)]
pub struct LinuxNetwork;

impl NetworkInfo for LinuxNetwork {
    fn interfaces(&self) -> Vec<NetworkInterface> {
        let Ok(entries) = std::fs::read_dir(SYS_NET) else {
            return Vec::new();
        };
        let mut out: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                // Interfaces physiques seulement : elles ont un lien `device`.
                if !path.join("device").exists() {
                    return None;
                }
                Some(NetworkInterface {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    kind: kind_of(&path),
                    up: is_up(&std::fs::read_to_string(path.join("operstate")).unwrap_or_default()),
                })
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }
}

fn kind_of(path: &Path) -> NetworkKind {
    if path.join("wireless").exists() || path.join("phy80211").exists() {
        NetworkKind::Wifi
    } else {
        NetworkKind::Ethernet
    }
}

fn is_up(operstate: &str) -> bool {
    operstate.trim() == "up"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_operstate() {
        assert!(is_up("up\n"));
        assert!(!is_up("down\n"));
        assert!(!is_up(""));
    }
}
