//! Reconnaissance de la marque dès la première touche.
//!
//! Deux sources :
//! 1. une petite table intégrée (marques de TV courantes, écrite à la main,
//!    sans dépendance ni licence externe) ;
//! 2. les keymaps installées sur le système (`rc_keymaps` de v4l-utils),
//!    lues à l'exécution.
//!
//! Les codes de la table intégrée viennent des codes NEC/RC-6/SIRC publiés
//! pour ces marques : **à vérifier sur de vraies télécommandes** (voir
//! docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md). Une touche absente d'un profil
//! est simplement apprise après la confirmation.

use std::collections::BTreeMap;

use mjq_hal::ir::{IrEvent, Keymap, device_of};
use serde::Serialize;

use super::keys::{RemoteKey, normalize};

struct Brand {
    id: &'static str,
    name: &'static str,
    protocol: &'static str,
    codes: &'static [(u32, &'static str)],
}

const BRANDS: &[Brand] = &[
    Brand {
        id: "samsung",
        name: "Samsung",
        protocol: "necx",
        codes: &[
            (0x070760, "KEY_UP"),
            (0x070761, "KEY_DOWN"),
            (0x070765, "KEY_LEFT"),
            (0x070762, "KEY_RIGHT"),
            (0x070768, "KEY_OK"),
            (0x070758, "KEY_BACK"),
            (0x07072d, "KEY_EXIT"),
            (0x070779, "KEY_HOME"),
            (0x070707, "KEY_VOLUMEUP"),
            (0x07070b, "KEY_VOLUMEDOWN"),
            (0x07070f, "KEY_MUTE"),
            (0x070702, "KEY_POWER"),
        ],
    },
    Brand {
        id: "lg",
        name: "LG",
        protocol: "nec",
        codes: &[
            (0x0440, "KEY_UP"),
            (0x0441, "KEY_DOWN"),
            (0x0407, "KEY_LEFT"),
            (0x0406, "KEY_RIGHT"),
            (0x0444, "KEY_OK"),
            (0x0428, "KEY_BACK"),
            (0x045b, "KEY_EXIT"),
            (0x047c, "KEY_HOME"),
            (0x0402, "KEY_VOLUMEUP"),
            (0x0403, "KEY_VOLUMEDOWN"),
            (0x0409, "KEY_MUTE"),
            (0x0408, "KEY_POWER"),
        ],
    },
    Brand {
        id: "sony",
        name: "Sony",
        protocol: "sony-12",
        codes: &[
            (0x010074, "KEY_UP"),
            (0x010075, "KEY_DOWN"),
            (0x010034, "KEY_LEFT"),
            (0x010033, "KEY_RIGHT"),
            (0x010065, "KEY_OK"),
            (0x010060, "KEY_HOME"),
            (0x010012, "KEY_VOLUMEUP"),
            (0x010013, "KEY_VOLUMEDOWN"),
            (0x010014, "KEY_MUTE"),
            (0x010015, "KEY_POWER"),
        ],
    },
    Brand {
        id: "philips",
        name: "Philips",
        protocol: "rc-6-0",
        codes: &[
            (0x0058, "KEY_UP"),
            (0x0059, "KEY_DOWN"),
            (0x005a, "KEY_LEFT"),
            (0x005b, "KEY_RIGHT"),
            (0x005c, "KEY_OK"),
            (0x000a, "KEY_BACK"),
            (0x0054, "KEY_HOME"),
            (0x0010, "KEY_VOLUMEUP"),
            (0x0011, "KEY_VOLUMEDOWN"),
            (0x000d, "KEY_MUTE"),
            (0x000c, "KEY_POWER"),
        ],
    },
];

/// Profil proposé après la première touche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub id: String,
    pub name: String,
    /// Keymap déjà normalisée (sans touches d'alimentation).
    #[serde(skip)]
    pub keymap: Keymap,
}

impl Candidate {
    fn from_keymap(id: String, keymap: &Keymap) -> Self {
        let scancodes: BTreeMap<u32, String> = keymap
            .scancodes
            .iter()
            .filter_map(|(code, key)| normalize(key).map(|k| (*code, k.to_owned())))
            .collect();
        Self {
            id,
            name: keymap.name.clone(),
            keymap: Keymap {
                name: keymap.name.clone(),
                protocol: keymap.protocol.clone(),
                scancodes,
            },
        }
    }

    /// Scancode de chaque touche MJQbe connue du profil.
    pub fn known_keys(&self) -> BTreeMap<RemoteKey, u32> {
        RemoteKey::ALL
            .iter()
            .filter_map(|k| {
                self.keymap
                    .scancodes
                    .iter()
                    .find(|(_, key)| key.as_str() == k.linux_key())
                    .map(|(code, _)| (*k, *code))
            })
            .collect()
    }
}

/// Keymaps de la table intégrée.
pub fn builtin() -> Vec<Keymap> {
    BRANDS
        .iter()
        .map(|b| Keymap {
            name: b.name.to_owned(),
            protocol: b.protocol.to_owned(),
            scancodes: b.codes.iter().map(|(c, k)| (*c, (*k).to_owned())).collect(),
        })
        .collect()
}

fn builtin_id(name: &str) -> Option<&'static str> {
    BRANDS.iter().find(|b| b.name == name).map(|b| b.id)
}

/// Cherche le profil le plus probable pour un premier appui.
///
/// - scancode exact présent dans une keymap du même protocole : sûr ;
/// - sinon même protocole et même adresse (table intégrée seulement : les
///   keymaps système viennent souvent de cartes TV sans rapport).
pub fn detect(event: &IrEvent, system: &[Keymap]) -> Option<Candidate> {
    let builtin = builtin();
    let same_protocol = |k: &&Keymap| k.protocol == event.protocol;
    let exact = |k: &&Keymap| k.scancodes.contains_key(&event.scancode);

    if let Some(k) = builtin.iter().filter(same_protocol).find(exact) {
        return Some(Candidate::from_keymap(
            builtin_id(&k.name).unwrap_or("builtin").into(),
            k,
        ));
    }
    if let Some(k) = system.iter().filter(same_protocol).find(exact) {
        return Some(Candidate::from_keymap(format!("system:{}", k.name), k));
    }
    builtin
        .iter()
        .filter(same_protocol)
        .find(|k| {
            k.scancodes
                .keys()
                .any(|code| device_of(*code) == event.device())
        })
        .map(|k| Candidate::from_keymap(builtin_id(&k.name).unwrap_or("builtin").into(), k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(protocol: &str, scancode: u32) -> IrEvent {
        IrEvent {
            protocol: protocol.into(),
            scancode,
            repeat: false,
            at_ms: 0,
        }
    }

    #[test]
    fn recognises_builtin_brand_from_any_key() {
        let c = detect(&press("necx", 0x070760), &[]).unwrap();
        assert_eq!((c.id.as_str(), c.name.as_str()), ("samsung", "Samsung"));
        // Touche inconnue de la table mais même adresse : toujours Samsung.
        let c = detect(&press("necx", 0x070701), &[]).unwrap();
        assert_eq!(c.id, "samsung");
        // Même adresse, autre protocole : rien.
        assert!(detect(&press("nec", 0x0760), &[]).is_none());
        assert!(detect(&press("nec", 0x7a60), &[]).is_none());
    }

    #[test]
    fn candidate_is_normalized_without_power() {
        let c = detect(&press("nec", 0x0444), &[]).unwrap();
        assert_eq!(c.id, "lg");
        assert!(c.keymap.scancodes.values().all(|k| k != "KEY_POWER"));
        let keys = c.known_keys();
        assert_eq!(keys[&RemoteKey::Ok], 0x0444);
        assert_eq!(keys[&RemoteKey::Back], 0x0428);
        assert_eq!(keys.len(), 10);
    }

    #[test]
    fn sony_profile_has_no_back_key() {
        let c = detect(&press("sony-12", 0x010074), &[]).unwrap();
        assert!(!c.known_keys().contains_key(&RemoteKey::Back));
    }

    #[test]
    fn uses_system_keymaps_on_exact_match_only() {
        let system = vec![Keymap {
            name: "rc6_mce".into(),
            protocol: "rc-6-mce".into(),
            scancodes: [(0x800f0422, "KEY_OK".to_owned())].into(),
        }];
        let c = detect(&press("rc-6-mce", 0x800f0422), &system).unwrap();
        assert_eq!(c.id, "system:rc6_mce");
        assert!(detect(&press("rc-6-mce", 0x800f0401), &system).is_none());
    }
}
