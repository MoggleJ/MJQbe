//! Accueil MJTV (#7) : recherche, catégories, favoris, grille ou liste et
//! rangée « Pour vous ». Côté Rust, seulement le manifeste pour l'instant :
//! le catalogue vient de la base (#6) et de l'API locale (#14).

use crate::feature::{Feature, FeatureManifest, Mode, Permission};

pub struct Home;

impl Feature for Home {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "home",
            permission: Permission::Everyone,
            requires: &[],
            modes: &[Mode::Tv],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_tv_only_and_for_everyone() {
        let m = Home.manifest();
        assert_eq!(m.id, "home");
        assert_eq!(m.permission, Permission::Everyone);
        assert_eq!(m.modes, &[Mode::Tv]);
        assert!(m.requires.is_empty());
    }
}
