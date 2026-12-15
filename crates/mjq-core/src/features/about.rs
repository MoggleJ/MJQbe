//! « À propos » : fonctionnalité d'exemple, la plus simple possible. Elle sert
//! de modèle pour les suivantes.

use crate::feature::{Feature, FeatureManifest, Mode, Permission};

pub struct About;

impl Feature for About {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "about",
            permission: Permission::Everyone,
            requires: &[],
            modes: &[Mode::Tv, Mode::Desktop],
        }
    }
}
