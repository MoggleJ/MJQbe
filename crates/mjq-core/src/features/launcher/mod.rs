//! Lancement des apps et retour à MJTV (issue #9).
//!
//! - `web` : fenêtre plein écran gérée par le shell Tauri (`Plan::Window`) ;
//! - `web-drm` : Chromium en mode kiosque lancé à la demande (`Plan::Chromium`),
//!   fermé au retour. Sans Chromium installé : erreur claire, jamais de plantage.
//!
//! Ce module ne touche pas au matériel directement : les processus passent par
//! `mjq-hal` (backend `mock` pour les tests).

mod chromium;
mod session;

pub use chromium::{CHROMIUM_NAMES, chromium_args, install_extension};
pub use session::{AppSession, LaunchError, LaunchKind, LaunchRequest, Plan, Status};

use crate::feature::{Feature, FeatureManifest, Mode, Permission};

pub struct Launcher;

impl Feature for Launcher {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "launcher",
            permission: Permission::Everyone,
            requires: &[],
            modes: &[Mode::Tv, Mode::Desktop],
        }
    }
}
