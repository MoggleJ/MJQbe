//! Application Tauri : démarrage, fenêtre et câblage des modules.
//!
//! Les commandes Tauri se limitent à la fenêtre (voir docs/architecture.md) :
//! les données passent par l'API de `mjq-api` :
//! - HTTPS seulement sur le réseau, certificat client exigé (`start_lan`,
//!   docs/securite-pki.md) ;
//! - provisoire : API en clair sur 127.0.0.1 pour la fenêtre (voir
//!   `serve_local_api` et docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md, P-C10).

mod launch;
use std::sync::Arc;

use mjq_core::Core;
use mjq_core::features::launcher::AppSession;
use mjq_hal::{Hal, HalKind};

/// Lance l'écoute HTTPS dans son propre fil (runtime tokio à 2 fils, léger
/// pour le Pi 4 2 Go). Une erreur n'empêche pas la fenêtre de s'ouvrir.
fn start_lan(core: Arc<Core>) {
    let cfg = mjq_api::lan::LanConfig::from_env();
    std::thread::Builder::new()
        .name("mjq-lan".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => return eprintln!("mjqbe : runtime réseau indisponible : {e}"),
            };
            rt.block_on(async move {
                match mjq_api::lan::start(core, cfg).await {
                    Ok(lan) => {
                        eprintln!("mjqbe : HTTPS (TLS mutuel) sur {}", lan.local_addr);
                        if let Some(first) = lan.first_start {
                            eprintln!(
                                "mjqbe : premier démarrage, phrase de secours et certificat admin dans {}",
                                first.dir.display()
                            );
                        }
                        std::future::pending::<()>().await;
                    }
                    Err(e) => eprintln!("mjqbe : écoute HTTPS impossible : {e}"),
                }
            });
        })
        .map(drop)
        .unwrap_or_else(|e| eprintln!("mjqbe : fil réseau impossible : {e}"));
}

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

    start_lan(Arc::clone(&core));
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

/// Sert l'API **en clair sur 127.0.0.1 uniquement** pour la fenêtre (jamais
/// joignable depuis le réseau). Exception provisoire à « HTTPS seulement » :
/// la fenêtre n'a pas encore de moyen d'approuver l'AC MJQbe (P-C10). Provisoire : le serveur complet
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
