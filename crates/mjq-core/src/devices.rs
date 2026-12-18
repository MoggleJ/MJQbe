//! Appareils du réseau local vus par MJQbe, en lecture seule (PS4 pour l'instant).
//!
//! Compare la version système de la PS4 à la dernière version connue (docs/13).
//! Aucune commande n'est envoyée à la console au-delà de la découverte.

use std::time::{SystemTime, UNIX_EPOCH};

use mjq_hal::ps4::{Ps4Power, Ps4Reading, RunningApp};
use serde::Serialize;

/// Dernière version système PS4 connue au moment de la publication de MJQbe
/// (option 2 de docs/13). Remplaçable par l'admin ; la lecture de la liste de
/// mise à jour de Sony viendra après validation sur une vraie PS4.
pub const EMBEDDED_LATEST_VERSION: &str = "14.04";
/// Date de publication de cette version (information affichée).
pub const EMBEDDED_LATEST_DATE: &str = "2026-12-03";

/// D'où vient la « dernière version connue ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LatestSource {
    /// Valeur livrée avec MJQbe.
    Embedded,
    /// Saisie par l'admin.
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LatestVersion {
    pub version: String,
    pub source: LatestSource,
}

impl LatestVersion {
    pub fn embedded() -> Self {
        Self {
            version: EMBEDDED_LATEST_VERSION.to_owned(),
            source: LatestSource::Embedded,
        }
    }
}

/// Résultat de la comparaison de versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateState {
    UpToDate,
    UpdateAvailable,
    /// Version installée illisible : on n'affirme rien.
    Unknown,
}

/// Couleur du badge : vert, orange (mise à jour disponible), rouge (introuvable, réservé à une PS4 enregistrée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Warn,
    Crit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ps4Status {
    pub host_id: String,
    pub host_name: String,
    pub power: Ps4Power,
    pub running_app: Option<RunningApp>,
    pub system_version: Option<String>,
    pub latest_version: String,
    pub latest_source: LatestSource,
    pub update: UpdateState,
    pub level: Level,
    /// Dernière vérification (secondes Unix).
    pub checked_at: u64,
}

/// `"14.04"` donne `(14, 4)`. `None` si le format n'est pas `majeur.mineur`.
pub fn parse_version(text: &str) -> Option<(u32, u32)> {
    let (major, minor) = text.trim().split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Compare la version installée à la dernière connue.
pub fn compare(installed: Option<&str>, latest: &str) -> UpdateState {
    match (installed.and_then(parse_version), parse_version(latest)) {
        (Some(installed), Some(latest)) if installed < latest => UpdateState::UpdateAvailable,
        (Some(_), Some(_)) => UpdateState::UpToDate,
        _ => UpdateState::Unknown,
    }
}

/// État d'une PS4 trouvée sur le réseau.
pub fn evaluate(reading: &Ps4Reading, latest: &LatestVersion, now: u64) -> Ps4Status {
    let update = compare(reading.system_version.as_deref(), &latest.version);
    Ps4Status {
        host_id: reading.host_id.clone(),
        host_name: reading.host_name.clone(),
        power: reading.power,
        running_app: reading.running_app.clone(),
        system_version: reading.system_version.clone(),
        latest_version: latest.version.clone(),
        latest_source: latest.source,
        update,
        level: match update {
            UpdateState::UpdateAvailable => Level::Warn,
            UpdateState::UpToDate | UpdateState::Unknown => Level::Ok,
        },
        checked_at: now,
    }
}

/// Heure courante en secondes Unix.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(version: Option<&str>) -> Ps4Reading {
        Ps4Reading {
            host_id: "ABC".into(),
            host_name: "PS4".into(),
            power: Ps4Power::On,
            system_version: version.map(str::to_owned),
            running_app: None,
        }
    }

    #[test]
    fn compares_numerically_not_as_text() {
        assert_eq!(compare(Some("9.00"), "14.04"), UpdateState::UpdateAvailable);
        assert_eq!(
            compare(Some("13.02"), "14.04"),
            UpdateState::UpdateAvailable
        );
        assert_eq!(
            compare(Some("14.03"), "14.04"),
            UpdateState::UpdateAvailable
        );
        assert_eq!(compare(Some("14.04"), "14.04"), UpdateState::UpToDate);
        assert_eq!(compare(Some("14.10"), "14.04"), UpdateState::UpToDate);
    }

    #[test]
    fn unreadable_versions_are_unknown() {
        assert_eq!(compare(None, "14.04"), UpdateState::Unknown);
        assert_eq!(compare(Some("x"), "14.04"), UpdateState::Unknown);
        assert_eq!(compare(Some("14.04"), "?"), UpdateState::Unknown);
    }

    #[test]
    fn old_version_triggers_orange_badge() {
        let s = evaluate(&reading(Some("4.55")), &LatestVersion::embedded(), 100);
        assert_eq!(s.update, UpdateState::UpdateAvailable);
        assert_eq!(s.level, Level::Warn);
        assert_eq!((s.latest_version.as_str(), s.checked_at), ("14.04", 100));
    }

    #[test]
    fn current_version_is_green() {
        let s = evaluate(&reading(Some("14.04")), &LatestVersion::embedded(), 0);
        assert_eq!((s.update, s.level), (UpdateState::UpToDate, Level::Ok));
    }

    #[test]
    fn admin_override_changes_result() {
        let latest = LatestVersion {
            version: "13.00".into(),
            source: LatestSource::Admin,
        };
        let s = evaluate(&reading(Some("13.02")), &latest, 0);
        assert_eq!(
            (s.update, s.latest_source),
            (UpdateState::UpToDate, LatestSource::Admin)
        );
    }

    #[test]
    fn embedded_constant_is_parseable() {
        assert!(parse_version(EMBEDDED_LATEST_VERSION).is_some());
    }
}
