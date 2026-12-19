//! Pilotage de l'affichage (ouvrir une app, pause, accueil) et état courant.
//!
//! Le vrai lanceur (issue #9) et l'injection de touches média `uinput`
//! implémenteront [`HubControl`]. D'ici là, [`InMemoryControl`] garde l'état
//! en mémoire : l'API Majordome et ses tests fonctionnent sans matériel.

use std::sync::Mutex;

use serde::Serialize;

use crate::catalog_admin::App;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HubState {
    /// `home` ou `app`.
    pub screen: &'static str,
    pub app_id: Option<String>,
    pub user: Option<String>,
    pub playing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKey {
    Play,
    Pause,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ControlError {
    /// Aucune app au premier plan.
    NoApp,
    Failed(String),
}

pub trait HubControl: Send + Sync {
    fn state(&self) -> HubState;
    fn open_app(&self, app: &App) -> Result<(), ControlError>;
    fn media_key(&self, key: MediaKey) -> Result<(), ControlError>;
    fn go_home(&self) -> Result<(), ControlError>;
    /// Utilisateur actif (profil choisi) pour l'état exposé.
    fn set_user(&self, name: Option<String>);
}

pub struct InMemoryControl {
    state: Mutex<HubState>,
}

impl Default for InMemoryControl {
    fn default() -> Self {
        Self {
            state: Mutex::new(HubState {
                screen: "home",
                app_id: None,
                user: None,
                playing: false,
            }),
        }
    }
}

impl InMemoryControl {
    fn lock(&self) -> std::sync::MutexGuard<'_, HubState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl HubControl for InMemoryControl {
    fn state(&self) -> HubState {
        self.lock().clone()
    }

    fn open_app(&self, app: &App) -> Result<(), ControlError> {
        let mut s = self.lock();
        s.screen = "app";
        s.app_id = Some(app.id.clone());
        s.playing = true;
        Ok(())
    }

    fn media_key(&self, key: MediaKey) -> Result<(), ControlError> {
        let mut s = self.lock();
        if s.app_id.is_none() {
            return Err(ControlError::NoApp);
        }
        s.playing = key == MediaKey::Play;
        Ok(())
    }

    fn go_home(&self) -> Result<(), ControlError> {
        let mut s = self.lock();
        s.screen = "home";
        s.app_id = None;
        s.playing = false;
        Ok(())
    }

    fn set_user(&self, name: Option<String>) {
        self.lock().user = name;
    }
}
