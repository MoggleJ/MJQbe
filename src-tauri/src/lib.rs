//! Application Tauri : démarrage, fenêtre et câblage des modules.
//!
//! Les commandes Tauri se limitent à la fenêtre (voir docs/architecture.md) :
//! les données passent par l'API locale (`mjq-api`), servie en HTTPS
//! seulement, avec certificat client exigé sur le LAN (docs/securite-pki.md).

use std::sync::Arc;

use mjq_core::Core;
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
    let core = Arc::new(Core::new(Hal::new(kind)));
    let info = core.info();
    eprintln!(
        "{} {} démarre (MJQ_HAL={})",
        info.name, info.version, info.hal
    );

    start_lan(Arc::clone(&core));

    tauri::Builder::default()
        .manage(core)
        .run(tauri::generate_context!())
        .expect("impossible de démarrer la fenêtre MJQbe");
}
