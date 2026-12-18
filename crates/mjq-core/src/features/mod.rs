//! Fonctionnalités intégrées. Une fonctionnalité = un sous-module ici (ou une
//! crate à part si elle grossit) + son dossier `ui/src/features/<id>/`.

mod about;
mod certificats;
mod home;
pub mod launcher;
pub mod remote;
pub mod supervision;

pub use about::About;
pub use certificats::Certificats;
pub use home::Home;
pub use launcher::Launcher;
pub use remote::Remote;
pub use supervision::Supervision;

use crate::feature::{FeatureRegistry, RegistryError};

/// Enregistre toutes les fonctionnalités intégrées. C'est la seule ligne à
/// ajouter dans le cœur pour une nouvelle fonctionnalité.
pub fn register_builtin(registry: &mut FeatureRegistry) -> Result<(), RegistryError> {
    registry.register(About)?;
    registry.register(Certificats)?;
    registry.register(Home)?;
    registry.register(Launcher)?;
    registry.register(Remote)?;
    registry.register(Supervision)?;
    Ok(())
}
