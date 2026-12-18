//! Une seule app externe à la fois : lancement, suivi, fermeture, mémoire.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use mjq_hal::{Hal, HalError, ProcessSpec};
use serde::{Deserialize, Serialize};

use super::chromium::{CHROMIUM_NAMES, chromium_args, install_extension};

/// Délai laissé à Chromium pour se fermer proprement avant d'être forcé.
const GRACE: Duration = Duration::from_millis(1500);

/// Type d'app (comme `AppKind` côté interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LaunchKind {
    Web,
    WebDrm,
    /// Service du serveur maison : s'ouvre comme un site web.
    Server,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LaunchRequest {
    pub kind: LaunchKind,
    pub url: String,
}

/// Ce que le shell doit faire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum Plan {
    /// Ouvrir une fenêtre plein écran sur cette adresse.
    Window { url: String },
    /// Chromium a été lancé (processus suivi par la session).
    Chromium { pid: u32 },
}

/// État de l'app ouverte (pour la supervision et la mesure mémoire).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    pub running: bool,
    pub memory_kib: Option<u64>,
}

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("adresse refusée : seules les adresses http(s) sont ouvertes")]
    InvalidUrl,
    #[error("Chromium n'est pas installé : cette app (lecture protégée) ne peut pas s'ouvrir")]
    ChromiumMissing,
    #[error("préparation de Chromium impossible : {0}")]
    Setup(#[from] std::io::Error),
    #[error(transparent)]
    Hal(#[from] HalError),
}

impl LaunchError {
    /// Code stable pour l'interface (qui traduit le message).
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl => "invalid-url",
            Self::ChromiumMissing => "chromium-missing",
            Self::Setup(_) | Self::Hal(_) => "launch-failed",
        }
    }
}

/// Accepte uniquement `http://` et `https://` avec un hôte.
fn validate(url: &str) -> Result<(), LaunchError> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or(LaunchError::InvalidUrl)?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.is_empty() || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(LaunchError::InvalidUrl);
    }
    Ok(())
}

/// Session de lancement : au plus un Chromium suivi à la fois.
pub struct AppSession {
    /// Dossier de travail de Chromium (profil + extension).
    work_dir: PathBuf,
    chromium: Mutex<Option<u32>>,
}

impl AppSession {
    pub fn new(work_dir: PathBuf) -> Self {
        Self {
            work_dir,
            chromium: Mutex::new(None),
        }
    }

    /// Dossier de travail par défaut : `$XDG_RUNTIME_DIR` (en mémoire) sinon `/tmp`.
    pub fn default_work_dir() -> PathBuf {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("mjqbe-kiosk")
    }

    /// Prépare l'ouverture d'une app. `web`/`server` : le shell ouvre la fenêtre.
    /// `web-drm` : Chromium est lancé ici, après avoir fermé une éventuelle app précédente.
    pub fn launch(&self, hal: &Hal, request: &LaunchRequest) -> Result<Plan, LaunchError> {
        validate(&request.url)?;
        match request.kind {
            LaunchKind::Web | LaunchKind::Server => Ok(Plan::Window {
                url: request.url.clone(),
            }),
            LaunchKind::WebDrm => self.launch_chromium(hal, &request.url),
        }
    }

    fn launch_chromium(&self, hal: &Hal, url: &str) -> Result<Plan, LaunchError> {
        let procs = hal.processes();
        let program = procs
            .find_program(CHROMIUM_NAMES)
            .ok_or(LaunchError::ChromiumMissing)?;
        self.close(hal)?;
        let extension = self.work_dir.join("extension");
        install_extension(&extension)?;
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let args = chromium_args(url, &self.work_dir.join("profile"), &extension, wayland);
        let pid = procs.spawn(&ProcessSpec { program, args })?;
        *self.chromium.lock().expect("verrou session") = Some(pid);
        Ok(Plan::Chromium { pid })
    }

    /// Ferme Chromium s'il tourne.
    pub fn close(&self, hal: &Hal) -> Result<(), LaunchError> {
        let pid = self.chromium.lock().expect("verrou session").take();
        if let Some(pid) = pid {
            hal.processes().terminate(pid, GRACE)?;
        }
        Ok(())
    }

    /// Vrai si Chromium vient de se fermer tout seul (Accueil dans l'extension) :
    /// le shell doit alors réafficher MJTV. Oublie le processus terminé.
    pub fn take_exited(&self, hal: &Hal) -> bool {
        let mut slot = self.chromium.lock().expect("verrou session");
        match *slot {
            Some(pid) if !hal.processes().is_running(pid) => {
                *slot = None;
                true
            }
            _ => false,
        }
    }

    /// État et mémoire de Chromium (à noter dans la PR et la supervision).
    pub fn status(&self, hal: &Hal) -> Status {
        let pid = *self.chromium.lock().expect("verrou session");
        match pid {
            Some(pid) if hal.processes().is_running(pid) => Status {
                running: true,
                memory_kib: hal.processes().memory_kib(pid),
            },
            _ => Status {
                running: false,
                memory_kib: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mjq_hal::{HalKind, ProcessRunner};
    use std::path::Path;
    use std::sync::Arc;

    /// Lanceur factice partagé : `find_program` configurable, état observable.
    #[derive(Default)]
    struct Fake {
        installed: bool,
        spawned: Mutex<Vec<ProcessSpec>>,
        running: Mutex<Vec<u32>>,
    }
    struct Shared(Arc<Fake>);
    impl ProcessRunner for Shared {
        fn find_program(&self, names: &[&str]) -> Option<PathBuf> {
            self.0
                .installed
                .then(|| PathBuf::from("/usr/bin").join(names[0]))
        }
        fn spawn(&self, spec: &ProcessSpec) -> Result<u32, HalError> {
            let mut s = self.0.spawned.lock().unwrap();
            s.push(spec.clone());
            let pid = 500 + s.len() as u32;
            self.0.running.lock().unwrap().push(pid);
            Ok(pid)
        }
        fn is_running(&self, pid: u32) -> bool {
            self.0.running.lock().unwrap().contains(&pid)
        }
        fn terminate(&self, pid: u32, _: Duration) -> Result<(), HalError> {
            self.0.running.lock().unwrap().retain(|p| *p != pid);
            Ok(())
        }
        fn memory_kib(&self, pid: u32) -> Option<u64> {
            self.is_running(pid).then_some(1)
        }
    }

    fn setup(installed: bool) -> (Hal, Arc<Fake>, AppSession) {
        let fake = Arc::new(Fake {
            installed,
            ..Fake::default()
        });
        let hal = Hal::new(HalKind::Mock).with_processes(Box::new(Shared(fake.clone())));
        let dir =
            std::env::temp_dir().join(format!("mjqbe-session-{}-{installed}", std::process::id()));
        (hal, fake, AppSession::new(dir))
    }

    fn req(kind: LaunchKind, url: &str) -> LaunchRequest {
        LaunchRequest {
            kind,
            url: url.to_owned(),
        }
    }

    #[test]
    fn web_apps_open_in_a_window() {
        let (hal, fake, session) = setup(false);
        let plan = session
            .launch(&hal, &req(LaunchKind::Web, "https://www.youtube.com/tv"))
            .unwrap();
        assert_eq!(
            plan,
            Plan::Window {
                url: "https://www.youtube.com/tv".into()
            }
        );
        assert!(fake.spawned.lock().unwrap().is_empty());
    }

    #[test]
    fn rejects_non_http_urls() {
        let (hal, _, session) = setup(true);
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://",
            "ftp://x",
            "https://a b",
            "--kiosk",
            "",
        ] {
            let err = session
                .launch(&hal, &req(LaunchKind::WebDrm, bad))
                .unwrap_err();
            assert_eq!(err.code(), "invalid-url", "{bad}");
        }
    }

    #[test]
    fn drm_without_chromium_is_a_clear_error() {
        let (hal, fake, session) = setup(false);
        let err = session
            .launch(&hal, &req(LaunchKind::WebDrm, "https://www.netflix.com"))
            .unwrap_err();
        assert_eq!(err.code(), "chromium-missing");
        assert!(fake.spawned.lock().unwrap().is_empty());
    }

    #[test]
    fn drm_launches_closes_and_detects_exit() {
        let (hal, fake, session) = setup(true);
        let plan = session
            .launch(&hal, &req(LaunchKind::WebDrm, "https://www.netflix.com"))
            .unwrap();
        let Plan::Chromium { pid } = plan else {
            panic!("Chromium attendu")
        };
        let spec = fake.spawned.lock().unwrap()[0].clone();
        assert!(spec.args.contains(&"--kiosk".to_owned()));
        assert!(Path::new(&spec.program).ends_with("chromium"));
        assert_eq!(
            session.status(&hal),
            Status {
                running: true,
                memory_kib: Some(1)
            }
        );
        assert!(!session.take_exited(&hal));

        // Accueil dans l'extension : Chromium se ferme tout seul.
        fake.running.lock().unwrap().retain(|p| *p != pid);
        assert!(session.take_exited(&hal));
        assert!(!session.take_exited(&hal));
        assert!(!session.status(&hal).running);
    }

    #[test]
    fn new_launch_replaces_previous_chromium() {
        let (hal, fake, session) = setup(true);
        session
            .launch(&hal, &req(LaunchKind::WebDrm, "https://a.fr"))
            .unwrap();
        session
            .launch(&hal, &req(LaunchKind::WebDrm, "https://b.fr"))
            .unwrap();
        assert_eq!(fake.running.lock().unwrap().len(), 1);
        session.close(&hal).unwrap();
        assert!(fake.running.lock().unwrap().is_empty());
    }
}
