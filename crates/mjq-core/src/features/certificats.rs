//! « Certificats » : PKI personnelle et TLS mutuel. La logique vit dans la
//! crate `mjq-pki` (routes `/api/v1/features/certificats/…`) ; ici, seulement
//! le manifeste. L'écran arrive avec #49, après validation de la maquette.

use crate::feature::{Feature, FeatureManifest, Mode, Permission};

pub struct Certificats;

impl Feature for Certificats {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "certificats",
            permission: Permission::Admin,
            requires: &[],
            modes: &[Mode::Tv, Mode::Desktop],
        }
    }
}
