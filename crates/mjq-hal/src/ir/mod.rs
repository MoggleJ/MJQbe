//! Télécommande infrarouge (récepteur seul).
//!
//! Le noyau Linux décode l'IR (`gpio-ir` sur le Pi, récepteur USB sur le PC
//! de dev) et applique une *keymap* : la télécommande devient un clavier et
//! l'interface ne voit que des touches. Ce module sert seulement à :
//!
//! - lire les **codes bruts** (protocole + scancode) pendant la détection de
//!   marque et l'apprentissage ([`IrInput::start_capture`]) ;
//! - charger la keymap retenue ([`IrInput::load_keymap`]) ;
//! - lire les keymaps installées sur le système (`rc_keymaps` de v4l-utils).
//!
//! Aucune commande d'alimentation TV/PS4 : hors périmètre (Majordome).

pub mod keymap;

use std::path::Path;
use std::sync::mpsc::Receiver;

use serde::Serialize;

pub use keymap::Keymap;

use crate::HalError;

/// Un appui reçu, tel que décodé par le noyau.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IrEvent {
    /// Nom du protocole côté noyau (`nec`, `necx`, `rc-6-0`, `sony-12`…).
    pub protocol: String,
    /// Scancode décodé (adresse + commande).
    pub scancode: u32,
    /// Répétition d'une touche maintenue.
    pub repeat: bool,
    /// Horodatage monotone en millisecondes.
    pub at_ms: u64,
}

impl IrEvent {
    /// Adresse de l'appareil (scancode sans l'octet de commande). Sert à
    /// reconnaître la marque dès la première touche.
    pub fn device(&self) -> u32 {
        device_of(self.scancode)
    }
}

/// Adresse de l'appareil pour un scancode noyau (`adresse << 8 | commande`
/// pour NEC, RC-5, RC-6 et Sony).
pub fn device_of(scancode: u32) -> u32 {
    scancode >> 8
}

/// Boutons d'une télécommande simulée (backend `mock`) : le clavier du PC de
/// dev joue la télécommande.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MockButton {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
    Home,
    VolumeUp,
    VolumeDown,
    Mute,
    /// Autre touche (chiffre, couleur…).
    Other,
}

/// État du récepteur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IrStatus {
    /// Un récepteur est présent (toujours vrai en mock).
    pub receiver: bool,
    /// Nom du périphérique (`rc0`, « Récepteur simulé »…).
    pub device: Option<String>,
    /// Backend simulé : le clavier joue la télécommande.
    pub simulated: bool,
}

/// Capture de codes bruts en cours. L'arrêter (ou la lâcher) rend la main.
pub struct IrCapture {
    events: Receiver<IrEvent>,
    guard: CaptureGuard,
}

impl IrCapture {
    pub fn new(events: Receiver<IrEvent>, stop: impl FnOnce() + Send + 'static) -> Self {
        Self {
            events,
            guard: CaptureGuard(Some(Box::new(stop))),
        }
    }

    /// Canal des appuis reçus. Il se ferme quand la capture s'arrête.
    pub fn events(&self) -> &Receiver<IrEvent> {
        &self.events
    }

    /// Sépare le canal (pour un fil de lecture) et le garde qui arrête la
    /// capture quand on le lâche.
    pub fn split(self) -> (Receiver<IrEvent>, CaptureGuard) {
        (self.events, self.guard)
    }
}

/// Arrête la capture quand il est lâché.
pub struct CaptureGuard(Option<Box<dyn FnOnce() + Send>>);

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        if let Some(stop) = self.0.take() {
            stop();
        }
    }
}

/// Récepteur infrarouge.
pub trait IrInput: Send + Sync {
    fn status(&self) -> IrStatus;

    /// Démarre la lecture des codes bruts. Pendant la capture, la keymap est
    /// vidée et tous les protocoles sont activés, pour reconnaître n'importe
    /// quelle télécommande.
    fn start_capture(&self) -> Result<IrCapture, HalError>;

    /// Fait charger par le noyau la keymap écrite dans `file` (format TOML
    /// de `ir-keytable`, voir [`Keymap::to_toml`]). Rétablit aussi les
    /// protocoles après une capture.
    fn load_keymap(&self, file: &Path) -> Result<(), HalError>;

    /// Keymaps fournies par le système (vide si aucune).
    fn system_keymaps(&self) -> Vec<Keymap>;

    /// Simule un appui (backend `mock` seulement).
    fn simulate(&self, _button: MockButton) -> Result<(), HalError> {
        Err(HalError::Unsupported("simulation de télécommande"))
    }
}
