//! Touches que MJQbe doit connaître, et normalisation des keymaps.

use serde::{Deserialize, Serialize};

/// Touche de navigation apprise ou reconnue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteKey {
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
}

impl RemoteKey {
    /// Ordre d'apprentissage.
    pub const ALL: [RemoteKey; 10] = [
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Ok,
        Self::Back,
        Self::Home,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
    ];

    /// Indispensable pour naviguer dans MJQbe. Les autres peuvent être passées.
    pub fn required(self) -> bool {
        matches!(
            self,
            Self::Up | Self::Down | Self::Left | Self::Right | Self::Ok | Self::Back
        )
    }

    /// Touche Linux produite : ce que la WebView reçoit.
    /// OK = Entrée, Retour = Échap, Accueil = `KEY_HOMEPAGE` (écouté par le cœur).
    pub fn linux_key(self) -> &'static str {
        match self {
            Self::Up => "KEY_UP",
            Self::Down => "KEY_DOWN",
            Self::Left => "KEY_LEFT",
            Self::Right => "KEY_RIGHT",
            Self::Ok => "KEY_ENTER",
            Self::Back => "KEY_ESC",
            Self::Home => "KEY_HOMEPAGE",
            Self::VolumeUp => "KEY_VOLUMEUP",
            Self::VolumeDown => "KEY_VOLUMEDOWN",
            Self::Mute => "KEY_MUTE",
        }
    }
}

/// Adapte une touche d'une keymap de marque à ce qu'attend MJQbe.
///
/// - OK/Select → Entrée, Back/Exit → Échap, Home → `KEY_HOMEPAGE` ;
/// - touches d'alimentation et de veille **retirées** : MJQbe ne pilote pas
///   l'alimentation (Majordome), et `KEY_POWER` éteindrait le hub via logind.
pub fn normalize(key: &str) -> Option<&str> {
    match key {
        "KEY_OK" | "KEY_SELECT" | "KEY_ENTER" | "KEY_KPENTER" => Some("KEY_ENTER"),
        "KEY_BACK" | "KEY_EXIT" | "KEY_ESC" => Some("KEY_ESC"),
        "KEY_HOME" | "KEY_HOMEPAGE" => Some("KEY_HOMEPAGE"),
        "KEY_POWER" | "KEY_POWER2" | "KEY_SLEEP" | "KEY_SUSPEND" | "KEY_WAKEUP" => None,
        other => Some(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_drops_power() {
        assert_eq!(normalize("KEY_OK"), Some("KEY_ENTER"));
        assert_eq!(normalize("KEY_EXIT"), Some("KEY_ESC"));
        assert_eq!(normalize("KEY_HOME"), Some("KEY_HOMEPAGE"));
        assert_eq!(normalize("KEY_POWER"), None);
        assert_eq!(normalize("KEY_RED"), Some("KEY_RED"));
    }

    #[test]
    fn six_keys_are_required() {
        assert_eq!(RemoteKey::ALL.iter().filter(|k| k.required()).count(), 6);
    }
}
