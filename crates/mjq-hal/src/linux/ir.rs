//! Récepteur IR réel, piloté par `ir-keytable` (paquet `v4l-utils`).
//!
//! - Détection : premier périphérique de `/sys/class/rc` (`gpio-ir` sur le Pi,
//!   récepteur USB sur le PC de dev).
//! - Capture : `ir-keytable -s rcN -c -p all -t` vide la keymap, active tous
//!   les décodeurs et affiche chaque appui (`lirc protocol(necx): scancode = 0x70760`).
//! - Chargement : `ir-keytable -s rcN -c -w fichier.toml`.
//!
//! Pas de code `unsafe` (pas d'ioctl direct) : on passe par l'outil standard.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use crate::HalError;
use crate::ir::{IrCapture, IrEvent, IrInput, IrStatus, Keymap};

const SYS_RC: &str = "/sys/class/rc";
const KEYTABLE: &str = "ir-keytable";
/// Keymaps installées par v4l-utils, puis celles de l'administrateur.
const KEYMAP_DIRS: &[&str] = &[
    "/lib/udev/rc_keymaps",
    "/usr/lib/udev/rc_keymaps",
    "/etc/rc_keymaps",
];

#[derive(Debug, Clone, Default)]
pub struct LinuxIr;

impl LinuxIr {
    /// Premier récepteur `rcN` qui accepte des protocoles.
    fn device() -> Option<String> {
        let mut names: Vec<String> = std::fs::read_dir(SYS_RC)
            .ok()?
            .flatten()
            .filter(|e| e.path().join("protocols").exists())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names.into_iter().next()
    }

    fn require_device() -> Result<String, HalError> {
        Self::device().ok_or(HalError::Unavailable("aucun récepteur IR (/sys/class/rc)"))
    }
}

fn keytable(args: &[&str]) -> Result<std::process::Output, HalError> {
    Command::new(KEYTABLE)
        .args(args)
        .output()
        .map_err(|_| HalError::Unavailable("ir-keytable absent (paquet v4l-utils)"))
}

impl IrInput for LinuxIr {
    fn status(&self) -> IrStatus {
        let device = Self::device();
        IrStatus {
            receiver: device.is_some(),
            device,
            simulated: false,
        }
    }

    fn start_capture(&self) -> Result<crate::ir::IrCapture, HalError> {
        let device = Self::require_device()?;
        let args = ["-s", device.as_str(), "-c", "-p", "all", "-t"];
        // stdbuf : sortie ligne par ligne même dans un tube.
        let spawn = |with_stdbuf: bool| {
            let mut cmd = if with_stdbuf {
                let mut c = Command::new("stdbuf");
                c.arg("-oL").arg(KEYTABLE);
                c
            } else {
                Command::new(KEYTABLE)
            };
            cmd.args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
        };
        let mut child: Child = spawn(true)
            .or_else(|_| spawn(false))
            .map_err(|_| HalError::Unavailable("ir-keytable absent (paquet v4l-utils)"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or(HalError::Unavailable("sortie d'ir-keytable illisible"))?;
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("mjq-ir-capture".into())
            .spawn(move || {
                let mut parser = TestOutputParser::default();
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if let Some(event) = parser.parse(&line)
                        && tx.send(event).is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|e| HalError::Io {
                path: "mjq-ir-capture",
                source: e,
            })?;
        let child = Arc::new(Mutex::new(child));
        Ok(IrCapture::new(rx, move || {
            if let Ok(mut child) = child.lock() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }))
    }

    fn load_keymap(&self, file: &Path) -> Result<(), HalError> {
        let device = Self::require_device()?;
        let file = file.to_string_lossy();
        let out = keytable(&["-s", &device, "-c", "-w", &file])?;
        if out.status.success() {
            Ok(())
        } else {
            Err(HalError::Command {
                command: KEYTABLE,
                message: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            })
        }
    }

    fn system_keymaps(&self) -> Vec<Keymap> {
        KEYMAP_DIRS
            .iter()
            .flat_map(|dir| toml_files(Path::new(dir)))
            .filter_map(|file| std::fs::read_to_string(file).ok())
            .filter_map(|text| Keymap::parse_toml(&text).ok())
            .flatten()
            .collect()
    }
}

fn toml_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    files
}

/// Lit la sortie de `ir-keytable -t`.
///
/// ```text
/// 5213.906384: lirc protocol(necx): scancode = 0x70760
/// 5213.906397: event type EV_MSC(0x04): scancode = 0x70760
/// 5214.012000: lirc protocol(necx): scancode = 0x70760 repeat
/// ```
///
/// Les lignes `lirc` donnent le protocole. Sans périphérique lirc, seules les
/// lignes `EV_MSC` arrivent : protocole `inconnu`.
#[derive(Debug, Default)]
struct TestOutputParser {
    seen_lirc: bool,
}

impl TestOutputParser {
    fn parse(&mut self, line: &str) -> Option<IrEvent> {
        let (stamp, rest) = line.split_once(": ")?;
        let at_ms = stamp
            .trim()
            .parse::<f64>()
            .map(|s| (s * 1000.0) as u64)
            .unwrap_or(0);
        let protocol = if let Some(after) = rest.strip_prefix("lirc protocol(") {
            self.seen_lirc = true;
            after.split_once(')')?.0.to_owned()
        } else if rest.contains("EV_MSC") && !self.seen_lirc {
            "inconnu".to_owned()
        } else {
            return None;
        };
        let code = rest.split_once("scancode = 0x")?.1;
        let hex: String = code.chars().take_while(char::is_ascii_hexdigit).collect();
        Some(IrEvent {
            protocol,
            scancode: u32::from_str_radix(&hex, 16).ok()?,
            repeat: code.contains("repeat"),
            at_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lirc_lines_and_ignores_duplicates() {
        let mut p = TestOutputParser::default();
        let ev = p
            .parse("5213.906384: lirc protocol(necx): scancode = 0x70760")
            .unwrap();
        assert_eq!(ev.protocol, "necx");
        assert_eq!(ev.scancode, 0x070760);
        assert_eq!(ev.at_ms, 5_213_906);
        assert!(!ev.repeat);
        assert!(
            p.parse("5213.906397: event type EV_MSC(0x04): scancode = 0x70760")
                .is_none()
        );
        let rep = p
            .parse("5214.0: lirc protocol(necx): scancode = 0x70760 repeat")
            .unwrap();
        assert!(rep.repeat);
        assert!(p.parse("5213.906397: event type EV_SYN(0x00).").is_none());
        assert!(
            p.parse("Testing events. Please, press CTRL-C to abort.")
                .is_none()
        );
    }

    #[test]
    fn falls_back_to_ev_msc_without_lirc() {
        let mut p = TestOutputParser::default();
        let ev = p
            .parse("10.5: event type EV_MSC(0x04): scancode = 0x58")
            .unwrap();
        assert_eq!((ev.protocol.as_str(), ev.scancode), ("inconnu", 0x58));
    }
}
