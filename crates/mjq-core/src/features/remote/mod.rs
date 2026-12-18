//! « Télécommande » : détection de la marque dès la première touche, sinon
//! apprentissage touche par touche (#22). Refaisable depuis Paramètres ›
//! Télécommande et depuis l'assistant de premier démarrage (#23).
//!
//! Le matériel passe par `mjq_hal::IrInput` : `ir-keytable` sous Linux,
//! clavier du PC en mock. La keymap retenue est écrite dans
//! `<données>/ir/mjqbe.toml` puis rechargée à chaque démarrage.

pub mod brands;
pub mod keys;
pub mod session;

use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use mjq_hal::HalError;
use mjq_hal::ir::{CaptureGuard, IrInput, IrStatus, Keymap, MockButton};
use serde::{Deserialize, Serialize};

use crate::feature::{Feature, FeatureManifest, Mode, Permission};
use crate::store::write_atomic;
use session::Session;
pub use session::{Phase, SessionView};

/// Sans nouvelles de l'interface pendant ce délai, le réglage est annulé et
/// l'ancienne keymap rétablie : la télécommande ne reste jamais muette.
const ABANDON_AFTER: Duration = Duration::from_secs(15);
const KEYMAP_FILE: &str = "ir/mjqbe.toml";

/// Manifeste de la fonctionnalité.
pub struct Remote;

impl Feature for Remote {
    fn manifest(&self) -> FeatureManifest {
        FeatureManifest {
            id: "remote",
            permission: Permission::Everyone,
            requires: &[],
            modes: &[Mode::Tv],
        }
    }
}

/// Action de l'interface pendant un réglage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Accept,
    Reject,
    Skip,
    Confirm,
    Restart,
}

/// Profil actuellement chargé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Profile {
    pub name: String,
    pub protocol: String,
    pub keys: usize,
}

/// État complet pour l'interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteStatus {
    pub receiver: IrStatus,
    pub profile: Option<Profile>,
    pub session: Option<SessionView>,
}

/// Erreurs du service.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    #[error("aucun réglage en cours")]
    NoSession,
    #[error(transparent)]
    Hal(#[from] HalError),
}

#[derive(Default)]
struct Inner {
    session: Option<Session>,
    capture: Option<CaptureGuard>,
    /// Change à chaque démarrage : un ancien fil de lecture s'arrête seul.
    generation: u64,
    last_seen: Option<Instant>,
}

/// Service de la télécommande, partagé par l'API.
pub struct RemoteService {
    ir: Arc<dyn IrInput>,
    keymap_file: PathBuf,
    inner: Arc<Mutex<Inner>>,
}

impl RemoteService {
    /// Crée le service et recharge la keymap enregistrée, s'il y en a une.
    pub fn new(ir: Arc<dyn IrInput>, data_dir: &Path) -> Self {
        let service = Self {
            ir,
            keymap_file: data_dir.join(KEYMAP_FILE),
            inner: Arc::default(),
        };
        if service.keymap_file.exists()
            && let Err(err) = service.ir.load_keymap(&service.keymap_file)
        {
            eprintln!("mjqbe : keymap IR non chargée : {err}");
        }
        service
    }

    pub fn status(&self) -> RemoteStatus {
        let session = self.lock().ok().and_then(|mut inner| {
            inner.last_seen = Some(Instant::now());
            inner.session.as_ref().map(Session::view)
        });
        RemoteStatus {
            receiver: self.ir.status(),
            profile: self.profile(),
            session,
        }
    }

    fn profile(&self) -> Option<Profile> {
        let text = std::fs::read_to_string(&self.keymap_file).ok()?;
        let map = Keymap::parse_toml(&text).ok()?.into_iter().next()?;
        Some(Profile {
            name: map.name,
            protocol: map.protocol,
            keys: map.scancodes.len(),
        })
    }

    /// Démarre (ou redémarre) un réglage.
    pub fn start(&self) -> Result<SessionView, RemoteError> {
        let mut inner = self.lock()?;
        // Arrête une capture précédente avant d'en ouvrir une autre.
        inner.capture = None;
        let capture = self.ir.start_capture()?;
        let (events, guard) = capture.split();
        inner.generation += 1;
        inner.session = Some(Session::new());
        inner.capture = Some(guard);
        inner.last_seen = Some(Instant::now());
        let view = inner.session.as_ref().map(Session::view);
        drop(inner);

        let generation = self.generation()?;
        let system = Arc::new(Mutex::new(None::<Vec<Keymap>>));
        let worker = Worker {
            ir: Arc::clone(&self.ir),
            inner: Arc::clone(&self.inner),
            keymap_file: self.keymap_file.clone(),
            generation,
        };
        std::thread::Builder::new()
            .name("mjq-remote".into())
            .spawn(move || {
                loop {
                    match events.recv_timeout(Duration::from_millis(500)) {
                        Ok(event) => {
                            let ir = Arc::clone(&worker.ir);
                            let system = Arc::clone(&system);
                            let done = worker.with_session(|s| {
                                s.press(&event, |e| {
                                    // Keymaps système lues au premier appui seulement.
                                    let mut cache = system.lock().ok()?;
                                    let maps = cache.get_or_insert_with(|| ir.system_keymaps());
                                    brands::detect(e, maps)
                                });
                            });
                            if done {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            if worker.abandoned() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Disconnected) => {
                            worker.fail("le récepteur IR ne répond plus");
                            break;
                        }
                    }
                }
            })
            .map_err(|e| HalError::Io {
                path: "mjq-remote",
                source: e,
            })?;
        Ok(view.expect("session créée juste au-dessus"))
    }

    /// Action d'un bouton de l'interface.
    pub fn act(&self, action: Action) -> Result<SessionView, RemoteError> {
        let worker = self.worker()?;
        let mut view = None;
        worker.with_session(|s| {
            match action {
                Action::Accept => s.accept(),
                Action::Reject => s.reject(),
                Action::Skip => s.skip(),
                Action::Confirm => s.confirm(),
                Action::Restart => s.restart(),
            }
            view = Some(s.view());
        });
        let inner = self.lock()?;
        inner
            .session
            .as_ref()
            .map(Session::view)
            .or(view)
            .ok_or(RemoteError::NoSession)
    }

    /// Annule : arrête la capture et rétablit la keymap enregistrée.
    pub fn cancel(&self) -> Result<(), RemoteError> {
        let mut inner = self.lock()?;
        let was_capturing = inner.capture.take().is_some();
        inner.session = None;
        inner.generation += 1;
        drop(inner);
        if was_capturing {
            restore(&*self.ir, &self.keymap_file);
        }
        Ok(())
    }

    /// Simule un appui (backend mock).
    pub fn simulate(&self, button: MockButton) -> Result<(), RemoteError> {
        Ok(self.ir.simulate(button)?)
    }

    fn worker(&self) -> Result<Worker, RemoteError> {
        Ok(Worker {
            ir: Arc::clone(&self.ir),
            inner: Arc::clone(&self.inner),
            keymap_file: self.keymap_file.clone(),
            generation: self.generation()?,
        })
    }

    fn generation(&self) -> Result<u64, RemoteError> {
        Ok(self.lock()?.generation)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Inner>, RemoteError> {
        self.inner
            .lock()
            .map_err(|_| RemoteError::Hal(HalError::Poisoned))
    }
}

/// Recharge la keymap enregistrée après une capture (qui l'avait vidée).
fn restore(ir: &dyn IrInput, file: &Path) {
    if file.exists()
        && let Err(err) = ir.load_keymap(file)
    {
        eprintln!("mjqbe : keymap IR non rétablie : {err}");
    }
}

/// Ce dont le fil de lecture a besoin.
struct Worker {
    ir: Arc<dyn IrInput>,
    inner: Arc<Mutex<Inner>>,
    keymap_file: PathBuf,
    generation: u64,
}

impl Worker {
    /// Applique `f` à la session courante puis enregistre si elle est
    /// complète. Renvoie `true` quand le fil doit s'arrêter.
    fn with_session(&self, f: impl FnOnce(&mut Session)) -> bool {
        let Ok(mut inner) = self.inner.lock() else {
            return true;
        };
        if inner.generation != self.generation {
            return true;
        }
        let Some(session) = inner.session.as_mut() else {
            return true;
        };
        f(session);
        if session.phase() != Phase::Complete {
            return false;
        }
        let keymap = session.keymap();
        // La capture doit être arrêtée avant de recharger une keymap.
        inner.capture = None;
        let result = keymap
            .ok_or_else(|| "aucune touche".to_owned())
            .and_then(|k| {
                write_atomic(&self.keymap_file, k.to_toml().as_bytes()).map_err(|e| e.to_string())
            })
            .and_then(|()| {
                self.ir
                    .load_keymap(&self.keymap_file)
                    .map_err(|e| e.to_string())
            });
        if let Some(session) = inner.session.as_mut() {
            match result {
                Ok(()) => session.mark_saved(),
                Err(message) => session.fail(message),
            }
        }
        true
    }

    fn fail(&self, message: &str) {
        if let Ok(mut inner) = self.inner.lock() {
            if inner.generation != self.generation {
                return;
            }
            inner.capture = None;
            if let Some(s) = inner.session.as_mut()
                && !matches!(s.phase(), Phase::Saved | Phase::Failed)
            {
                s.fail(message.to_owned());
            }
        }
        restore(&*self.ir, &self.keymap_file);
    }

    /// L'interface ne demande plus l'état : on annule et on rétablit.
    fn abandoned(&self) -> bool {
        let Ok(mut inner) = self.inner.lock() else {
            return true;
        };
        if inner.generation != self.generation {
            return true;
        }
        let idle = inner.last_seen.is_none_or(|t| t.elapsed() > ABANDON_AFTER);
        if idle {
            inner.capture = None;
            inner.session = None;
            drop(inner);
            restore(&*self.ir, &self.keymap_file);
        }
        idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::temp_dir;
    use mjq_hal::mock::{MockIr, MockRemote};

    fn wait_for(service: &RemoteService, phase: Phase) -> SessionView {
        for _ in 0..100 {
            if let Some(view) = service.status().session
                && view.phase == phase
            {
                return view;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("phase {phase:?} jamais atteinte : {:?}", service.status());
    }

    #[test]
    fn samsung_mock_is_saved_after_one_confirmation() {
        let dir = temp_dir("remote-samsung");
        let ir = Arc::new(MockIr::new(MockRemote::Samsung));
        let service = RemoteService::new(ir.clone(), &dir);
        assert!(service.status().profile.is_none());
        service.start().unwrap();
        service.simulate(MockButton::Down).unwrap();
        assert_eq!(
            wait_for(&service, Phase::Proposed).brand.unwrap().id,
            "samsung"
        );
        // 2 s plus tard (anti-rebond).
        std::thread::sleep(Duration::from_millis(400));
        service.simulate(MockButton::Ok).unwrap();
        wait_for(&service, Phase::Saved);
        let profile = service.status().profile.unwrap();
        assert_eq!(
            (profile.name.as_str(), profile.protocol.as_str()),
            ("Samsung", "necx")
        );
        assert_eq!(ir.loaded().unwrap(), dir.join(KEYMAP_FILE));
        // Rechargée au démarrage suivant.
        let ir2 = Arc::new(MockIr::new(MockRemote::Samsung));
        let _again = RemoteService::new(ir2.clone(), &dir);
        assert!(ir2.loaded().is_some());
    }

    #[test]
    fn unknown_mock_learns_with_buttons_and_cancel_restores() {
        let dir = temp_dir("remote-unknown");
        let ir = Arc::new(MockIr::new(MockRemote::Unknown));
        let service = RemoteService::new(ir.clone(), &dir);
        assert!(matches!(
            service.act(Action::Skip),
            Err(RemoteError::NoSession)
        ));
        service.start().unwrap();
        service.simulate(MockButton::Other).unwrap();
        wait_for(&service, Phase::Learning);
        for b in [
            MockButton::Up,
            MockButton::Down,
            MockButton::Left,
            MockButton::Right,
            MockButton::Ok,
            MockButton::Back,
        ] {
            service.simulate(b).unwrap();
        }
        let view = wait_for(&service, Phase::Learning);
        for _ in 0..50 {
            if service.status().session.unwrap().current == Some(keys::RemoteKey::Home) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(view.learned.len() <= 6);
        for _ in 0..4 {
            service.act(Action::Skip).unwrap();
        }
        assert_eq!(service.status().session.unwrap().phase, Phase::Review);
        service.act(Action::Confirm).unwrap();
        wait_for(&service, Phase::Saved);
        assert_eq!(service.status().profile.unwrap().keys, 6);

        // Nouveau réglage annulé : la keymap enregistrée est rechargée.
        service.start().unwrap();
        service.cancel().unwrap();
        assert!(service.status().session.is_none());
        assert!(ir.loaded().is_some());
    }
}
