//! Lancement des apps et retour à MJTV (issue #9).
//!
//! - `web` : fenêtre plein écran « app », **sans accès aux commandes MJQbe**
//!   (hors de la capacité `main`). La touche Accueil, captée par un script
//!   injecté, navigue vers `mjqbe-home://home` ; `on_navigation` l'intercepte
//!   et ferme la fenêtre. Pas de raccourci global : il ne marche pas sous
//!   Wayland (Cage sur le Pi).
//! - `web-drm` : Chromium en kiosque (voir `mjq_core::features::launcher`),
//!   dont l'extension ferme la fenêtre sur Accueil. Un guetteur prévient MJTV
//!   quand il s'est fermé.

use std::time::Duration;

use std::sync::Arc;

use mjq_core::Core;
use mjq_core::features::launcher::{AppSession, LaunchError, LaunchRequest, Plan, Status};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const APP_WINDOW: &str = "app";
const HOME_SCHEME: &str = "mjqbe-home";
/// Événement envoyé à l'interface quand l'app ouverte s'est fermée.
pub const APP_CLOSED_EVENT: &str = "mjqbe://app-closed";

/// Script injecté dans les pages web : Accueil, BrowserHome et F1 ramènent à MJTV.
/// « Home » seul reste utilisable dans un champ de saisie.
const HOME_SCRIPT: &str = r#"
window.addEventListener('keydown', function (e) {
  var k = e.key;
  if (k !== 'BrowserHome' && k !== 'F1' && k !== 'Home') return;
  var a = document.activeElement;
  if (k === 'Home' && a && (a.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(a.tagName))) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  window.location.href = 'mjqbe-home://home';
}, true);
"#;

/// Erreur renvoyée à l'interface : un code stable (traduit côté UI) et le détail.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
    message: String,
}

impl From<LaunchError> for CommandError {
    fn from(err: LaunchError) -> Self {
        Self {
            code: err.code(),
            message: err.to_string(),
        }
    }
}

impl CommandError {
    fn failed(message: impl ToString) -> Self {
        Self {
            code: "launch-failed",
            message: message.to_string(),
        }
    }
}

#[tauri::command]
pub fn launch_app(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    session: State<'_, AppSession>,
    request: LaunchRequest,
) -> Result<Plan, CommandError> {
    let plan = session.launch(core.hal(), &request)?;
    if let Plan::Window { url } = &plan {
        open_window(&app, url).map_err(CommandError::failed)?;
    }
    Ok(plan)
}

/// Ferme l'app ouverte (fenêtre ou Chromium) et redonne la main à MJTV.
#[tauri::command]
pub fn close_app(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    session: State<'_, AppSession>,
) -> Result<(), CommandError> {
    session.close(core.hal())?;
    close_window(&app);
    focus_main(&app);
    Ok(())
}

/// État et mémoire de l'app Chromium ouverte (supervision, mesure).
#[tauri::command]
pub fn app_status(core: State<'_, Arc<Core>>, session: State<'_, AppSession>) -> Status {
    session.status(core.hal())
}

fn open_window(app: &AppHandle, url: &str) -> tauri::Result<()> {
    close_window(app);
    let parsed = url
        .parse()
        .map_err(|e: url::ParseError| tauri::Error::Anyhow(e.into()))?;
    let handle = app.clone();
    let window = WebviewWindowBuilder::new(app, APP_WINDOW, WebviewUrl::External(parsed))
        .title("MJQbe")
        .fullscreen(true)
        .initialization_script(HOME_SCRIPT)
        .on_navigation(move |target| {
            if target.scheme() == HOME_SCHEME {
                let handle = handle.clone();
                // Fermer hors du rappel de navigation.
                std::thread::spawn(move || {
                    close_window(&handle);
                });
                return false;
            }
            true
        })
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            focus_main(&handle);
            let _ = handle.emit(APP_CLOSED_EVENT, ());
        }
    });
    Ok(())
}

fn close_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(APP_WINDOW) {
        let _ = window.destroy();
    }
}

fn focus_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_focus();
    }
}

/// Surveille Chromium : quand il se ferme (Accueil), MJTV reprend la main.
pub fn watch_chromium(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let core = app.state::<Arc<Core>>();
            let session = app.state::<AppSession>();
            if session.take_exited(core.hal()) {
                focus_main(&app);
                let _ = app.emit(APP_CLOSED_EVENT, ());
            }
        }
    });
}
