//! Déroulé d'un réglage de télécommande, sans matériel ni fil : chaque appui
//! fait avancer l'état. Tout se fait **à la télécommande** :
//!
//! 1. « Appuyez sur n'importe quelle touche » ;
//! 2. marque reconnue → « OK pour utiliser ce profil, une autre touche pour
//!    l'apprendre » ;
//! 3. apprentissage : une touche à la fois ; pour une touche facultative,
//!    OK (déjà apprise) la passe ;
//! 4. récapitulatif : OK enregistre, Retour recommence.
//!
//! Les mêmes actions existent en boutons pour le clavier et la souris.

use std::collections::{BTreeMap, VecDeque};

use mjq_hal::ir::{IrEvent, Keymap};
use serde::Serialize;

use super::brands::Candidate;
use super::keys::RemoteKey;

/// Écart minimal entre deux appuis identiques (rebonds, trames répétées).
const DEBOUNCE_MS: u64 = 350;

/// Étape du réglage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// En attente du premier appui.
    Listening,
    /// Marque reconnue, en attente de confirmation.
    Proposed,
    /// Apprentissage touche par touche.
    Learning,
    /// Tout est appris : OK enregistre, Retour recommence.
    Review,
    /// Prêt à enregistrer (le service enregistre aussitôt).
    Complete,
    /// Enregistré et chargé.
    Saved,
    /// Échec (récepteur perdu, `ir-keytable` en erreur…).
    Failed,
}

/// Remarque à afficher après un appui refusé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Notice {
    /// Cette touche sert déjà pour une autre.
    AlreadyUsed { key: RemoteKey },
    /// Appui d'une autre télécommande (protocole différent).
    OtherRemote,
    /// Une touche indispensable ne peut pas être passée.
    Required,
    /// Message d'erreur du matériel.
    Error { message: String },
}

/// Ce que l'interface affiche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionView {
    pub phase: Phase,
    pub brand: Option<Candidate>,
    pub protocol: Option<String>,
    /// Touche demandée maintenant (apprentissage).
    pub current: Option<RemoteKey>,
    pub current_required: bool,
    /// Touches restantes, courante comprise.
    pub remaining: Vec<RemoteKey>,
    /// Touches connues (profil ou apprises).
    pub learned: Vec<RemoteKey>,
    pub notice: Option<Notice>,
    /// Nombre d'appuis pris en compte (l'UI s'en sert pour animer).
    pub presses: u32,
}

/// Un réglage en cours.
#[derive(Debug, Clone)]
pub struct Session {
    phase: Phase,
    protocol: Option<String>,
    proposal: Option<Candidate>,
    /// Profil accepté (base de la keymap finale).
    accepted: Option<Candidate>,
    learned: BTreeMap<RemoteKey, u32>,
    queue: VecDeque<RemoteKey>,
    notice: Option<Notice>,
    last: Option<(u32, u64)>,
    presses: u32,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            phase: Phase::Listening,
            protocol: None,
            proposal: None,
            accepted: None,
            learned: BTreeMap::new(),
            queue: VecDeque::new(),
            notice: None,
            last: None,
            presses: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Un appui reçu. `detect` cherche un profil (seulement au premier appui).
    pub fn press(&mut self, event: &IrEvent, detect: impl FnOnce(&IrEvent) -> Option<Candidate>) {
        if self.is_bounce(event) {
            return;
        }
        self.presses += 1;
        self.notice = None;
        match self.phase {
            Phase::Listening => {
                self.protocol = Some(event.protocol.clone());
                match detect(event) {
                    Some(candidate) => {
                        self.proposal = Some(candidate);
                        self.phase = Phase::Proposed;
                    }
                    None => self.start_learning(),
                }
            }
            Phase::Proposed => {
                let ok = self
                    .proposal
                    .as_ref()
                    .and_then(|c| c.known_keys().get(&RemoteKey::Ok).copied());
                if ok == Some(event.scancode) && self.same_protocol(event) {
                    self.accept();
                } else {
                    self.reject();
                }
            }
            Phase::Learning => self.learn(event),
            Phase::Review => {
                if self.learned.get(&RemoteKey::Ok) == Some(&event.scancode) {
                    self.phase = Phase::Complete;
                } else if self.learned.get(&RemoteKey::Back) == Some(&event.scancode) {
                    self.restart();
                }
            }
            Phase::Complete | Phase::Saved | Phase::Failed => {}
        }
    }

    /// Accepte le profil proposé (OK à la télécommande ou bouton).
    pub fn accept(&mut self) {
        let Some(candidate) = self.proposal.take() else {
            return;
        };
        self.learned = candidate.known_keys();
        self.protocol = Some(candidate.keymap.protocol.clone());
        self.accepted = Some(candidate);
        self.queue = RemoteKey::ALL
            .into_iter()
            .filter(|k| k.required() && !self.learned.contains_key(k))
            .collect();
        self.phase = if self.queue.is_empty() {
            Phase::Complete
        } else {
            Phase::Learning
        };
    }

    /// Refuse le profil : apprentissage complet.
    pub fn reject(&mut self) {
        if self.phase == Phase::Proposed {
            self.proposal = None;
            self.start_learning();
        }
    }

    /// Passe la touche courante si elle est facultative.
    pub fn skip(&mut self) {
        if self.phase != Phase::Learning {
            return;
        }
        match self.queue.front() {
            Some(key) if key.required() => self.notice = Some(Notice::Required),
            Some(_) => {
                self.queue.pop_front();
                self.advance();
            }
            None => self.advance(),
        }
    }

    /// Valide le récapitulatif (bouton).
    pub fn confirm(&mut self) {
        if self.phase == Phase::Review {
            self.phase = Phase::Complete;
        }
    }

    /// Recommence l'apprentissage (le profil accepté reste la base).
    pub fn restart(&mut self) {
        match self.accepted.clone() {
            Some(c) => {
                self.proposal = Some(c);
                self.accepted = None;
                self.accept();
            }
            None => self.start_learning(),
        }
    }

    pub fn mark_saved(&mut self) {
        self.phase = Phase::Saved;
    }

    pub fn fail(&mut self, message: String) {
        self.phase = Phase::Failed;
        self.notice = Some(Notice::Error { message });
    }

    /// Keymap finale : profil accepté (normalisé) + touches apprises.
    pub fn keymap(&self) -> Option<Keymap> {
        let protocol = self.protocol.clone()?;
        let mut keymap = match &self.accepted {
            Some(c) => c.keymap.clone(),
            None => Keymap {
                name: "Télécommande apprise".into(),
                protocol,
                scancodes: BTreeMap::new(),
            },
        };
        for (key, code) in &self.learned {
            // Une touche apprise remplace ce que le profil associait à ce code.
            keymap.scancodes.insert(*code, key.linux_key().to_owned());
        }
        Some(keymap)
    }

    pub fn view(&self) -> SessionView {
        let current = (self.phase == Phase::Learning)
            .then(|| self.queue.front().copied())
            .flatten();
        SessionView {
            phase: self.phase,
            brand: self.proposal.clone().or_else(|| self.accepted.clone()),
            protocol: self.protocol.clone(),
            current,
            current_required: current.is_some_and(RemoteKey::required),
            remaining: self.queue.iter().copied().collect(),
            learned: self.learned.keys().copied().collect(),
            notice: self.notice.clone(),
            presses: self.presses,
        }
    }

    fn start_learning(&mut self) {
        self.accepted = None;
        self.learned.clear();
        self.queue = RemoteKey::ALL.into_iter().collect();
        self.phase = Phase::Learning;
    }

    fn learn(&mut self, event: &IrEvent) {
        let Some(&current) = self.queue.front() else {
            return self.advance();
        };
        if !self.same_protocol(event) {
            self.notice = Some(Notice::OtherRemote);
            return;
        }
        let used_by = self
            .learned
            .iter()
            .find(|(_, code)| **code == event.scancode)
            .map(|(key, _)| *key);
        match used_by {
            // OK sur une touche facultative : on la passe.
            Some(RemoteKey::Ok) if !current.required() => {
                self.queue.pop_front();
            }
            Some(key) => {
                self.notice = Some(Notice::AlreadyUsed { key });
                return;
            }
            None => {
                self.learned.insert(current, event.scancode);
                self.queue.pop_front();
            }
        }
        self.advance();
    }

    fn advance(&mut self) {
        if self.queue.is_empty() {
            self.phase = Phase::Review;
        }
    }

    fn same_protocol(&self, event: &IrEvent) -> bool {
        self.protocol.as_deref().is_none_or(|p| p == event.protocol)
    }

    fn is_bounce(&mut self, event: &IrEvent) -> bool {
        if event.repeat {
            return true;
        }
        let bounce = self.last.is_some_and(|(code, at)| {
            code == event.scancode && event.at_ms.saturating_sub(at) < DEBOUNCE_MS
        });
        self.last = Some((event.scancode, event.at_ms));
        bounce
    }
}

#[cfg(test)]
mod tests {
    use super::super::brands::detect;
    use super::*;

    struct Clock(u64);
    impl Clock {
        fn press(&mut self, protocol: &str, scancode: u32) -> IrEvent {
            self.0 += 1000;
            IrEvent {
                protocol: protocol.into(),
                scancode,
                repeat: false,
                at_ms: self.0,
            }
        }
    }

    fn feed(s: &mut Session, ev: IrEvent) {
        s.press(&ev, |e| detect(e, &[]));
    }

    #[test]
    fn known_brand_is_applied_in_one_confirmation() {
        let mut clock = Clock(0);
        let mut s = Session::new();
        feed(&mut s, clock.press("necx", 0x070760)); // Haut
        assert_eq!(s.phase(), Phase::Proposed);
        assert_eq!(s.view().brand.unwrap().name, "Samsung");
        feed(&mut s, clock.press("necx", 0x070768)); // OK
        assert_eq!(s.phase(), Phase::Complete);
        let map = s.keymap().unwrap();
        assert_eq!(map.protocol, "necx");
        assert_eq!(map.scancodes[&0x070768], "KEY_ENTER");
        assert_eq!(map.scancodes[&0x070758], "KEY_ESC");
        assert!(
            !map.scancodes.contains_key(&0x070702),
            "pas de touche d'alimentation"
        );
    }

    #[test]
    fn incomplete_profile_learns_only_missing_required_keys() {
        let mut clock = Clock(0);
        let mut s = Session::new();
        feed(&mut s, clock.press("sony-12", 0x010074));
        feed(&mut s, clock.press("sony-12", 0x010065)); // OK
        assert_eq!(s.phase(), Phase::Learning);
        assert_eq!(s.view().current, Some(RemoteKey::Back));
        feed(&mut s, clock.press("sony-12", 0x010023));
        assert_eq!(s.phase(), Phase::Review);
        feed(&mut s, clock.press("sony-12", 0x010065)); // OK = enregistrer
        assert_eq!(s.phase(), Phase::Complete);
        assert_eq!(s.keymap().unwrap().scancodes[&0x010023], "KEY_ESC");
    }

    #[test]
    fn other_key_rejects_the_profile() {
        let mut clock = Clock(0);
        let mut s = Session::new();
        feed(&mut s, clock.press("nec", 0x0440));
        assert_eq!(s.phase(), Phase::Proposed);
        feed(&mut s, clock.press("nec", 0x0441)); // pas OK
        assert_eq!(s.phase(), Phase::Learning);
        assert_eq!(s.view().current, Some(RemoteKey::Up));
        assert!(s.view().brand.is_none());
    }

    #[test]
    fn unknown_remote_is_learned_key_by_key() {
        let mut clock = Clock(0);
        let mut s = Session::new();
        feed(&mut s, clock.press("nec", 0x7a04)); // n'importe quelle touche
        assert_eq!(s.phase(), Phase::Learning);
        for (i, code) in [0x7a60, 0x7a61, 0x7a65, 0x7a62, 0x7a68, 0x7a58]
            .into_iter()
            .enumerate()
        {
            assert_eq!(s.view().current, Some(RemoteKey::ALL[i]));
            feed(&mut s, clock.press("nec", code));
        }
        // Touche déjà utilisée.
        feed(&mut s, clock.press("nec", 0x7a60));
        assert_eq!(
            s.view().notice,
            Some(Notice::AlreadyUsed { key: RemoteKey::Up })
        );
        // Autre télécommande.
        feed(&mut s, clock.press("rc-6-0", 0x0054));
        assert_eq!(s.view().notice, Some(Notice::OtherRemote));
        // Accueil appris, puis OK passe les trois touches de volume.
        feed(&mut s, clock.press("nec", 0x7a79));
        for _ in 0..3 {
            feed(&mut s, clock.press("nec", 0x7a68));
        }
        assert_eq!(s.phase(), Phase::Review);
        assert_eq!(s.view().learned.len(), 7);
        // Retour recommence, puis OK au récapitulatif enregistre.
        feed(&mut s, clock.press("nec", 0x7a58));
        assert_eq!(s.phase(), Phase::Learning);
        assert_eq!(s.view().learned.len(), 0);
    }

    #[test]
    fn required_keys_cannot_be_skipped_but_optional_can() {
        let mut clock = Clock(0);
        let mut s = Session::new();
        feed(&mut s, clock.press("nec", 0x7a04));
        s.skip();
        assert_eq!(s.view().notice, Some(Notice::Required));
        assert_eq!(s.view().current, Some(RemoteKey::Up));
        for code in [0x7a60, 0x7a61, 0x7a65, 0x7a62, 0x7a68, 0x7a58] {
            feed(&mut s, clock.press("nec", code));
        }
        for _ in 0..4 {
            s.skip();
        }
        assert_eq!(s.phase(), Phase::Review);
        s.confirm();
        assert_eq!(s.phase(), Phase::Complete);
        let map = s.keymap().unwrap();
        assert_eq!(map.scancodes.len(), 6);
        assert_eq!(map.name, "Télécommande apprise");
    }

    #[test]
    fn repeats_and_bounces_are_ignored() {
        let mut s = Session::new();
        let mut ev = IrEvent {
            protocol: "nec".into(),
            scancode: 0x7a04,
            repeat: false,
            at_ms: 10,
        };
        feed(&mut s, ev.clone());
        ev.at_ms = 100;
        feed(&mut s, ev.clone());
        ev.at_ms = 2000;
        ev.repeat = true;
        feed(&mut s, ev);
        assert_eq!(s.view().presses, 1);
    }
}
