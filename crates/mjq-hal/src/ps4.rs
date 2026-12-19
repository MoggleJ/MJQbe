//! Découverte de la PS4 sur le réseau local (protocole DDP, UDP 987).
//!
//! Lecture seule : une seule requête de découverte (`SRCH`), sans compte PSN
//! ni appairage. Rien d'autre n'est envoyé à la console (docs/13).

use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::HalError;

/// Port DDP de la PS4.
pub const DDP_PORT: u16 = 987;
/// Version du protocole annoncée dans la requête.
const DDP_VERSION: &str = "00020020";
/// Durée d'écoute des réponses après la requête.
const LISTEN_FOR: Duration = Duration::from_millis(1200);

/// Alimentation vue du réseau : une PS4 éteinte ne répond pas du tout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ps4Power {
    On,
    Standby,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunningApp {
    pub title_id: String,
    pub name: String,
}

/// Ce que la PS4 dit d'elle-même.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ps4Reading {
    pub host_id: String,
    pub host_name: String,
    pub power: Ps4Power,
    /// Version système lisible, par ex. `4.55` (le brut `04550011` est converti).
    pub system_version: Option<String>,
    pub running_app: Option<RunningApp>,
}

/// Découverte des PS4 du réseau.
pub trait Ps4Discovery: Send + Sync {
    fn discover(&self) -> Result<Vec<Ps4Reading>, HalError>;
}

/// Requête de découverte DDP.
pub fn search_request() -> String {
    format!("SRCH * HTTP/1.1\ndevice-discovery-protocol-version:{DDP_VERSION}\n")
}

/// `04550011` donne `4.55`, `14040011` donne `14.04`.
pub fn format_system_version(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() < 4 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let major: u32 = raw[0..2].parse().ok()?;
    Some(format!("{major}.{}", &raw[2..4]))
}

/// Analyse une réponse DDP. `None` si ce n'est pas une réponse de PS4.
pub fn parse_ddp_response(text: &str) -> Option<Ps4Reading> {
    let mut lines = text.lines();
    let status = lines.next()?.strip_prefix("HTTP/1.1 ")?;
    let power = match status.split_whitespace().next()? {
        "200" => Ps4Power::On,
        "620" => Ps4Power::Standby,
        _ => return None,
    };
    let field = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    let title_id = field("running-app-titleid");
    Some(Ps4Reading {
        host_id: field("host-id")?,
        host_name: field("host-name").unwrap_or_default(),
        power,
        system_version: field("system-version").and_then(|v| format_system_version(&v)),
        running_app: title_id.map(|title_id| RunningApp {
            title_id,
            name: field("running-app-name").unwrap_or_default(),
        }),
    })
}

/// Découverte réelle par diffusion UDP.
#[derive(Debug, Clone, Copy)]
pub struct UdpPs4Discovery {
    target: SocketAddr,
}

impl UdpPs4Discovery {
    /// Diffusion sur le réseau local, port DDP.
    pub fn new() -> Self {
        Self::to(SocketAddr::from(([255, 255, 255, 255], DDP_PORT)))
    }

    /// Cible précise (tests avec une fausse console sur 127.0.0.1).
    pub fn to(target: SocketAddr) -> Self {
        Self { target }
    }
}

impl Default for UdpPs4Discovery {
    fn default() -> Self {
        Self::new()
    }
}

impl Ps4Discovery for UdpPs4Discovery {
    fn discover(&self) -> Result<Vec<Ps4Reading>, HalError> {
        let io = |source| HalError::Io {
            path: "udp:987",
            source,
        };
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(io)?;
        socket.set_broadcast(true).map_err(io)?;
        socket
            .send_to(search_request().as_bytes(), self.target)
            .map_err(io)?;

        let deadline = Instant::now() + LISTEN_FOR;
        let mut found: Vec<Ps4Reading> = Vec::new();
        let mut buf = [0u8; 2048];
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            socket.set_read_timeout(Some(left)).map_err(io)?;
            match socket.recv_from(&mut buf) {
                Ok((n, _)) => {
                    if let Some(reading) = parse_ddp_response(&String::from_utf8_lossy(&buf[..n]))
                        && !found.iter().any(|f| f.host_id == reading.host_id)
                    {
                        found.push(reading);
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(source) => return Err(io(source)),
            }
        }
        Ok(found)
    }
}

/// Découverte simulée (PC de dev, CI).
#[derive(Debug, Clone, Default)]
pub struct MockPs4Discovery {
    pub consoles: Vec<Ps4Reading>,
}

impl MockPs4Discovery {
    /// Une PS4 en veille avec un système ancien : le badge de mise à jour s'affiche.
    pub fn sample() -> Self {
        Self {
            consoles: vec![Ps4Reading {
                host_id: "00D9D14848C2".into(),
                host_name: "PS4-SALON".into(),
                power: Ps4Power::Standby,
                system_version: Some("13.02".into()),
                running_app: None,
            }],
        }
    }
}

impl Ps4Discovery for MockPs4Discovery {
    fn discover(&self) -> Result<Vec<Ps4Reading>, HalError> {
        Ok(self.consoles.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: &str = "HTTP/1.1 200 Ok\nhost-id:00D9D14848C2\nhost-type:PS4\nhost-name:PS4-140\nhost-request-port:997\ndevice-discovery-protocol-version:00020020\nsystem-version:04550011\nrunning-app-titleid:CUSA00127\nrunning-app-name:Netflix\n";
    const STANDBY: &str = "HTTP/1.1 620 Server Standby\nhost-id:00D9D14848C2\nhost-name:PS4-140\nsystem-version:14040011\n";

    #[test]
    fn converts_system_version() {
        assert_eq!(format_system_version("04550011").as_deref(), Some("4.55"));
        assert_eq!(format_system_version("14040011").as_deref(), Some("14.04"));
        assert_eq!(format_system_version("abc"), None);
        assert_eq!(format_system_version(""), None);
    }

    #[test]
    fn parses_running_console() {
        let r = parse_ddp_response(ON).unwrap();
        assert_eq!(r.power, Ps4Power::On);
        assert_eq!(r.host_name, "PS4-140");
        assert_eq!(r.system_version.as_deref(), Some("4.55"));
        let app = r.running_app.unwrap();
        assert_eq!(
            (app.title_id.as_str(), app.name.as_str()),
            ("CUSA00127", "Netflix")
        );
    }

    #[test]
    fn parses_standby_console() {
        let r = parse_ddp_response(STANDBY).unwrap();
        assert_eq!(r.power, Ps4Power::Standby);
        assert_eq!(r.system_version.as_deref(), Some("14.04"));
        assert!(r.running_app.is_none());
    }

    #[test]
    fn ignores_garbage() {
        assert!(parse_ddp_response("").is_none());
        assert!(parse_ddp_response("HTTP/1.1 404 Not Found\nhost-id:1\n").is_none());
        assert!(
            parse_ddp_response("HTTP/1.1 200 Ok\nhost-name:x\n").is_none(),
            "sans host-id"
        );
        assert!(parse_ddp_response("hello").is_none());
    }

    #[test]
    fn request_only_asks_for_discovery() {
        let request = search_request();
        assert!(request.starts_with("SRCH * HTTP/1.1\n"));
        assert!(!request.contains("WAKEUP") && !request.contains("LAUNCH"));
    }

    #[test]
    fn udp_discovery_reads_a_console_answer() {
        // Fausse console : répond à la requête SRCH comme une vraie PS4.
        let console = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr = console.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            let (n, from) = console.recv_from(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]).into_owned();
            console.send_to(ON.as_bytes(), from).unwrap();
            request
        });
        let found = UdpPs4Discovery::to(addr).discover().unwrap();
        let request = handle.join().unwrap();
        assert_eq!(
            request,
            search_request(),
            "seule la requête de découverte est envoyée"
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].system_version.as_deref(), Some("4.55"));
        assert_eq!(found[0].running_app.as_ref().unwrap().name, "Netflix");
    }

    #[test]
    fn udp_discovery_without_console_returns_nothing() {
        // Port local sans écouteur : aucune réponse, pas d'erreur.
        let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
        let found = UdpPs4Discovery::to(silent.local_addr().unwrap())
            .discover()
            .unwrap();
        assert!(found.is_empty());
    }

    #[test]
    fn mock_returns_its_consoles() {
        assert_eq!(MockPs4Discovery::default().discover().unwrap(), vec![]);
        assert_eq!(MockPs4Discovery::sample().discover().unwrap().len(), 1);
    }
}
