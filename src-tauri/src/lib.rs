//! Application Tauri : démarrage, fenêtre et câblage des modules.
//!
//! Les commandes Tauri se limitent à la fenêtre (voir docs/architecture.md) :
//! les données passeront par l'API HTTP locale (`mjq-api`, issue #14).

use mjq_core::Core;
use mjq_hal::{Hal, HalKind};

pub fn run() {
    let kind = HalKind::from_env().unwrap_or_else(|err| {
        eprintln!("mjqbe : {err}. Retour au backend mock.");
        HalKind::Mock
    });
    let path = mjq_core::data_dir().join(mjq_core::DB_FILE_NAME);
    // Le hub doit toujours démarrer : si la base est inaccessible, on continue
    // sur une base en mémoire (catalogue d'exemple, rien n'est enregistré).
    let core = Core::open(Hal::new(kind), &path).unwrap_or_else(|err| {
        eprintln!(
            "mjqbe : base {} inutilisable ({err}). Base en mémoire pour cette session.",
            path.display()
        );
        Core::new(Hal::new(kind))
    });
    let info = core.info();
    eprintln!(
        "{} {} démarre (MJQ_HAL={})",
        info.name, info.version, info.hal
    );

    tauri::Builder::default()
        .manage(core)
        .run(tauri::generate_context!())
        .expect("impossible de démarrer la fenêtre MJQbe");
}
