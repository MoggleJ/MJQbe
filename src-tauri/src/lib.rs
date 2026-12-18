//! Application Tauri : démarrage, fenêtre et câblage des modules.
//!
//! Les commandes Tauri se limitent à la fenêtre (voir docs/architecture.md) :
//! les données passeront par l'API HTTP locale (`mjq-api`, issue #14).

mod launch;
use std::sync::Arc;

use mjq_core::Core;
use mjq_core::features::launcher::AppSession;
use mjq_hal::{Hal, HalKind};

pub fn run() {
    let kind = HalKind::from_env().unwrap_or_else(|err| {
        eprintln!("mjqbe : {err}. Retour au backend mock.");
        HalKind::Mock
    });
    let path = mjq_core::data_dir().join(mjq_core::DB_FILE_NAME);
    // Le hub doit toujours démarrer : si la base est inaccessible, on continue
    // sur une base en mémoire (catalogue d'exemple, rien n'est enregistré).
    let core = Arc::new(Core::open(Hal::new(kind), &path).unwrap_or_else(|err| {
        eprintln!(
            "mjqbe : base {} inutilisable ({err}). Base en mémoire pour cette session.",
            path.display()
        );
        Core::new(Hal::new(kind))
    }));
    let info = core.info();
    eprintln!(
        "{} {} démarre (MJQ_HAL={})",
        info.name, info.version, info.hal
    );

    serve_local_api(Arc::clone(&core));

    tauri::Builder::default()
        .manage(core)
        .manage(AppSession::new(AppSession::default_work_dir()))
        .invoke_handler(tauri::generate_handler![
            launch::launch_app,
            launch::close_app,
            launch::app_status
        ])
        .setup(|app| {
            launch::watch_chromium(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("impossible de démarrer la fenêtre MJQbe");
}

/// Sert l'API sur 127.0.0.1 pour la fenêtre. Provisoire : le serveur complet
/// (LAN, sessions, TLS) arrive avec #14, qui remplacera ce démarrage.
fn serve_local_api(core: Arc<Core>) {
    let spawned = std::thread::Builder::new()
        .name("mjq-api".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(err) => return eprintln!("mjqbe : runtime de l'API impossible : {err}"),
            };
            if let Err(err) = runtime.block_on(mjq_api::serve(core, mjq_api::LOCAL_ADDR)) {
                eprintln!(
                    "mjqbe : API locale arrêtée ({}) : {err}",
                    mjq_api::LOCAL_ADDR
                );
            }
        });
    if let Err(err) = spawned {
        eprintln!("mjqbe : fil de l'API impossible : {err}");
    }
}
