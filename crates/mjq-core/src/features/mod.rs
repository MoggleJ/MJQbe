//! Fonctionnalités intégrées. Une fonctionnalité = un sous-module ici (ou une
//! crate à part si elle grossit) + son dossier `ui/src/features/<id>/`.

mod about;
mod home;
pub mod remote;

pub use about::About;
pub use home::Home;
pub use remote::Remote;

use crate::feature::{FeatureRegistry, RegistryError};

/// Enregistre toutes les fonctionnalités intégrées. C'est la seule ligne à
/// ajouter dans le cœur pour une nouvelle fonctionnalité.
pub fn register_builtin(registry: &mut FeatureRegistry) -> Result<(), RegistryError> {
    registry.register(About)?;
    registry.register(Home)?;
    registry.register(Remote)?;
    Ok(())
}
