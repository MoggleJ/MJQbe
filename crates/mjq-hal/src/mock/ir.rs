//! Télécommande simulée : le clavier du PC de dev joue la télécommande.
//!
//! `MJQ_MOCK_REMOTE` choisit la télécommande simulée :
//! - `samsung` (défaut) : codes d'une télécommande Samsung, reconnue dès la
//!   première touche ;
//! - `inconnue` : codes d'une marque absente des tables, pour tester
//!   l'apprentissage touche par touche.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::HalError;
use crate::ir::{IrCapture, IrEvent, IrInput, IrStatus, Keymap, MockButton};

/// Variable qui choisit la télécommande simulée.
pub const MOCK_REMOTE_ENV: &str = "MJQ_MOCK_REMOTE";

/// Télécommande simulée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MockRemote {
    #[default]
    Samsung,
    Unknown,
}

impl MockRemote {
    pub fn from_env() -> Self {
        match std::env::var(MOCK_REMOTE_ENV).as_deref().map(str::trim) {
            Ok("inconnue" | "unknown") => Self::Unknown,
            _ => Self::Samsung,
        }
    }

    /// Protocole et scancode d'un bouton.
    pub fn code(self, button: MockButton) -> (&'static str, u32) {
        let command = match button {
            MockButton::Up => 0x60,
            MockButton::Down => 0x61,
            MockButton::Left => 0x65,
            MockButton::Right => 0x62,
            MockButton::Ok => 0x68,
            MockButton::Back => 0x58,
            MockButton::Home => 0x79,
            MockButton::VolumeUp => 0x07,
            MockButton::VolumeDown => 0x0b,
            MockButton::Mute => 0x0f,
            MockButton::Other => 0x04,
        };
        match self {
            // Samsung : NEC étendu, adresse 0x0707.
            Self::Samsung => ("necx", 0x0007_0700 | command),
            // Marque inventée : NEC, adresse 0x7a.
            Self::Unknown => ("nec", 0x7a00 | command),
        }
    }
}

/// Récepteur simulé.
pub struct MockIr {
    remote: MockRemote,
    started: Instant,
    sender: Arc<Mutex<Option<Sender<IrEvent>>>>,
    loaded: Mutex<Option<PathBuf>>,
}

impl MockIr {
    pub fn new(remote: MockRemote) -> Self {
        Self {
            remote,
            started: Instant::now(),
            sender: Arc::default(),
            loaded: Mutex::default(),
        }
    }

    /// Dernier fichier de keymap « chargé ».
    pub fn loaded(&self) -> Option<PathBuf> {
        self.loaded.lock().ok().and_then(|k| k.clone())
    }
}

impl Default for MockIr {
    fn default() -> Self {
        Self::new(MockRemote::from_env())
    }
}

impl IrInput for MockIr {
    fn status(&self) -> IrStatus {
        IrStatus {
            receiver: true,
            device: Some("mock".into()),
            simulated: true,
        }
    }

    fn start_capture(&self) -> Result<IrCapture, HalError> {
        let (tx, rx) = mpsc::channel();
        *self.sender.lock().map_err(|_| HalError::Poisoned)? = Some(tx);
        let sender = Arc::clone(&self.sender);
        Ok(IrCapture::new(rx, move || {
            if let Ok(mut s) = sender.lock() {
                *s = None;
            }
        }))
    }

    fn load_keymap(&self, file: &Path) -> Result<(), HalError> {
        *self.loaded.lock().map_err(|_| HalError::Poisoned)? = Some(file.to_path_buf());
        Ok(())
    }

    fn system_keymaps(&self) -> Vec<Keymap> {
        Vec::new()
    }

    fn simulate(&self, button: MockButton) -> Result<(), HalError> {
        let (protocol, scancode) = self.remote.code(button);
        let guard = self.sender.lock().map_err(|_| HalError::Poisoned)?;
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(IrEvent {
                protocol: protocol.into(),
                scancode,
                repeat: false,
                at_ms: self.started.elapsed().as_millis() as u64,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_presses_reach_the_capture() {
        let ir = MockIr::new(MockRemote::Samsung);
        // Hors capture : ignoré sans erreur.
        ir.simulate(MockButton::Up).unwrap();
        let capture = ir.start_capture().unwrap();
        ir.simulate(MockButton::Ok).unwrap();
        let ev = capture.events().try_recv().unwrap();
        assert_eq!((ev.protocol.as_str(), ev.scancode), ("necx", 0x070768));
        assert_eq!(ev.device(), 0x0707);
        drop(capture);
        assert!(ir.sender.lock().unwrap().is_none());
    }

    #[test]
    fn unknown_remote_uses_another_address() {
        let (protocol, code) = MockRemote::Unknown.code(MockButton::Up);
        assert_eq!((protocol, code), ("nec", 0x7a60));
    }
}
