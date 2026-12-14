//! Point d'extension des fonctionnalités.
//!
//! Chaque fonctionnalité (Ma conso, Pour vous, état PS4, Majordome, serveur…)
//! est un module autonome qui implémente [`Feature`] et s'enregistre dans le
//! [`FeatureRegistry`] au démarrage. Le cœur ne la connaît pas autrement : il
//! sait seulement qui peut la voir et de quoi elle dépend, ce qui suffit pour
//! la masquer quand le serveur ou le Majordome sont absents.
//!
//! Côté interface, le même identifiant relie la fonctionnalité à son dossier
//! `ui/src/features/<id>/`. Voir `docs/ajouter-une-fonctionnalite.md`.

use serde::Serialize;

/// Qui peut utiliser une fonctionnalité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    /// Tout profil, y compris enfant.
    Everyone,
    /// Utilisateur avec un compte (pas invité).
    User,
    /// Administrateur seulement.
    Admin,
}

/// Élément facultatif dont dépend une fonctionnalité. S'il manque, la
/// fonctionnalité est masquée, jamais en erreur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Requirement {
    /// Serveur maison configuré.
    Server,
    /// Majordome associé.
    Majordome,
    /// PS4 détectée sur le réseau.
    Ps4,
}

/// Mode d'affichage où la fonctionnalité apparaît.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// MJTV, télécommande.
    Tv,
    /// MJDesktop, souris et clavier.
    Desktop,
}

/// Description statique d'une fonctionnalité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeatureManifest {
    /// Identifiant stable en kebab-case, identique au dossier `ui/src/features/<id>`.
    pub id: &'static str,
    /// Permission minimale.
    pub permission: Permission,
    /// Dépendances facultatives : absentes = fonctionnalité masquée.
    pub requires: &'static [Requirement],
    /// Modes où elle apparaît.
    pub modes: &'static [Mode],
}

/// Contrat d'une fonctionnalité côté Rust.
pub trait Feature: Send + Sync {
    fn manifest(&self) -> FeatureManifest;
}

/// Ce qui est disponible maintenant sur ce hub.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Availability {
    pub server: bool,
    pub majordome: bool,
    pub ps4: bool,
}

impl Availability {
    pub fn has(&self, requirement: Requirement) -> bool {
        match requirement {
            Requirement::Server => self.server,
            Requirement::Majordome => self.majordome,
            Requirement::Ps4 => self.ps4,
        }
    }
}

/// Erreurs d'enregistrement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateId(&'static str),
    InvalidId(&'static str),
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "fonctionnalité « {id} » déjà enregistrée"),
            Self::InvalidId(id) => write!(f, "identifiant « {id} » invalide (kebab-case attendu)"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// Registre des fonctionnalités, rempli une fois au démarrage.
#[derive(Default)]
pub struct FeatureRegistry {
    features: Vec<Box<dyn Feature>>,
}

impl FeatureRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute une fonctionnalité. Refuse un identifiant mal formé ou en double.
    pub fn register(&mut self, feature: impl Feature + 'static) -> Result<(), RegistryError> {
        let id = feature.manifest().id;
        if !is_kebab_case(id) {
            return Err(RegistryError::InvalidId(id));
        }
        if self.features.iter().any(|f| f.manifest().id == id) {
            return Err(RegistryError::DuplicateId(id));
        }
        self.features.push(Box::new(feature));
        Ok(())
    }

    /// Tous les manifestes, dans l'ordre d'enregistrement.
    pub fn manifests(&self) -> Vec<FeatureManifest> {
        self.features.iter().map(|f| f.manifest()).collect()
    }

    /// Manifestes visibles pour une permission et une disponibilité données.
    pub fn visible(&self, permission: Permission, available: Availability) -> Vec<FeatureManifest> {
        self.manifests()
            .into_iter()
            .filter(|m| m.permission <= permission)
            .filter(|m| m.requires.iter().all(|r| available.has(*r)))
            .collect()
    }
}

fn is_kebab_case(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(FeatureManifest);
    impl Feature for Fake {
        fn manifest(&self) -> FeatureManifest {
            self.0.clone()
        }
    }

    fn fake(id: &'static str, permission: Permission, requires: &'static [Requirement]) -> Fake {
        Fake(FeatureManifest {
            id,
            permission,
            requires,
            modes: &[Mode::Tv, Mode::Desktop],
        })
    }

    #[test]
    fn rejects_duplicates_and_bad_ids() {
        let mut reg = FeatureRegistry::new();
        reg.register(fake("ma-conso", Permission::User, &[]))
            .unwrap();
        assert_eq!(
            reg.register(fake("ma-conso", Permission::User, &[])),
            Err(RegistryError::DuplicateId("ma-conso"))
        );
        assert_eq!(
            reg.register(fake("Ma Conso", Permission::User, &[])),
            Err(RegistryError::InvalidId("Ma Conso"))
        );
    }

    #[test]
    fn hides_by_permission_and_requirement() {
        let mut reg = FeatureRegistry::new();
        reg.register(fake("about", Permission::Everyone, &[]))
            .unwrap();
        reg.register(fake("supervision", Permission::Admin, &[]))
            .unwrap();
        reg.register(fake("ps4", Permission::Everyone, &[Requirement::Ps4]))
            .unwrap();

        let ids = |v: Vec<FeatureManifest>| v.into_iter().map(|m| m.id).collect::<Vec<_>>();
        let none = Availability::default();
        assert_eq!(ids(reg.visible(Permission::User, none)), ["about"]);
        assert_eq!(
            ids(reg.visible(Permission::Admin, none)),
            ["about", "supervision"]
        );
        let with_ps4 = Availability { ps4: true, ..none };
        assert_eq!(
            ids(reg.visible(Permission::Everyone, with_ps4)),
            ["about", "ps4"]
        );
    }
}
