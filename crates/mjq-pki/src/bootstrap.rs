//! Premier démarrage : création de la PKI et du premier certificat admin.
//!
//! Choix temporaire en attendant l'assistant de premier démarrage (#23, #49) :
//! la phrase de secours et le premier certificat admin (.p12 + mot de passe)
//! sont écrits dans `<données>/premier-demarrage/`, lisible par le seul
//! utilisateur `mjqbe` (0700/0600). L'assistant les affichera à la TV puis
//! supprimera ce dossier.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::util::{create_private_dir, write_atomic};
use crate::{Error, Opened, Pki};

/// Compte administrateur créé au premier démarrage, tant que les comptes
/// locaux (#12) n'existent pas.
pub const FIRST_ADMIN: &str = "admin";

/// Ce qui a été créé au premier démarrage.
#[derive(Debug, Clone)]
pub struct FirstStart {
    /// Dossier contenant `phrase-de-secours.txt`, `admin.p12`,
    /// `mot-de-passe-admin.txt` et `mjqbe-ac-racine.crt`.
    pub dir: PathBuf,
}

/// Ouvre la PKI de `data_dir/pki`, ou la crée avec le premier certificat
/// admin. Ne fait aucun accès réseau.
pub fn open_or_bootstrap(data_dir: &Path) -> Result<(Arc<Pki>, Option<FirstStart>), Error> {
    match Pki::open_or_create(data_dir.join("pki"))? {
        Opened::Loaded(pki) => Ok((Arc::new(pki), None)),
        Opened::Created {
            pki,
            recovery_passphrase,
        } => {
            let dir = data_dir.join("premier-demarrage");
            create_private_dir(&dir)?;
            write_atomic(
                &dir.join("phrase-de-secours.txt"),
                format!(
                    "Phrase de secours de l'autorité MJQbe / MJQbe authority recovery passphrase:\n\n    {recovery_passphrase}\n\n\
                     Notez-la sur papier et rangez-la : elle sert à renouveler l'AC intermédiaire (tous les 10 ans)\n\
                     ou à reconstruire la PKI. Supprimez ensuite ce fichier.\n\
                     Write it down on paper and keep it safe, then delete this file.\n"
                )
                .as_bytes(),
                true,
            )?;
            let admin = pki.issue_client(FIRST_ADMIN, "premier démarrage", None)?;
            write_atomic(&dir.join("admin.p12"), &admin.p12, true)?;
            write_atomic(
                &dir.join("mot-de-passe-admin.txt"),
                format!("{}\n", admin.password).as_bytes(),
                true,
            )?;
            write_atomic(
                &dir.join("mjqbe-ac-racine.crt"),
                pki.root_pem().as_bytes(),
                true,
            )?;
            Ok((Arc::new(pki), Some(FirstStart { dir })))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_once() {
        let dir = tempfile::tempdir().unwrap();
        let (pki, first) = open_or_bootstrap(dir.path()).unwrap();
        let first = first.unwrap();
        assert!(first.dir.join("admin.p12").exists());
        let pass = std::fs::read_to_string(first.dir.join("mot-de-passe-admin.txt")).unwrap();
        let p12 = std::fs::read(first.dir.join("admin.p12")).unwrap();
        p12_keystore::KeyStore::from_pkcs12(
            &p12,
            pass.trim(),
            p12_keystore::Pkcs12ImportPolicy::Relaxed,
        )
        .unwrap();
        assert_eq!(pki.list()[0].owner, FIRST_ADMIN);
        drop(pki);
        let (_, again) = open_or_bootstrap(dir.path()).unwrap();
        assert!(again.is_none());
    }
}
