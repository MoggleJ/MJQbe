//! Sauvegarde chiffrée par mot de passe.
//!
//! Format : `MJQBK1` · sel Argon2id (16 o) · nonce (12 o) · texte chiffré
//! ChaCha20-Poly1305. L'en-tête (magie, sel, nonce) est authentifié : le
//! modifier fait échouer le déchiffrement.

use std::io::Write;
use std::path::Path;

use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

use super::{Db, DbError, DbResult};

const MAGIC: &[u8; 6] = b"MJQBK1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const HEADER_LEN: usize = MAGIC.len() + SALT_LEN + NONCE_LEN;
/// Longueur minimale du mot de passe de sauvegarde.
pub const MIN_PASSPHRASE_CHARS: usize = 8;

fn invalid(msg: &str) -> DbError {
    DbError::InvalidBackup(msg.to_owned())
}

/// Clé de 32 octets dérivée du mot de passe (Argon2id, 19 Mio, 2 passes).
fn derive_key(passphrase: &str, salt: &[u8]) -> DbResult<[u8; 32]> {
    let params =
        Params::new(19 * 1024, 2, 1, Some(32)).map_err(|_| invalid("paramètres Argon2"))?;
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|_| invalid("dérivation de la clé impossible"))?;
    Ok(key)
}

fn check_passphrase(passphrase: &str) -> DbResult<()> {
    if passphrase.chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(DbError::InvalidBackup(format!(
            "mot de passe trop court ({MIN_PASSPHRASE_CHARS} caractères minimum)"
        )));
    }
    Ok(())
}

/// Chiffre des octets. Sortie : en-tête + texte chiffré.
pub(super) fn encrypt(plain: &[u8], passphrase: &str) -> DbResult<Vec<u8>> {
    check_passphrase(passphrase)?;
    let mut header = [0u8; HEADER_LEN];
    header[..MAGIC.len()].copy_from_slice(MAGIC);
    OsRng.fill_bytes(&mut header[MAGIC.len()..]);
    let salt = &header[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce = &header[MAGIC.len() + SALT_LEN..];

    let key = derive_key(passphrase, salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let sealed = cipher
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: plain,
                aad: &header,
            },
        )
        .map_err(|_| invalid("chiffrement impossible"))?;
    let mut out = header.to_vec();
    out.extend(sealed);
    Ok(out)
}

/// Déchiffre. Mauvais mot de passe et fichier altéré donnent la même erreur.
pub(super) fn decrypt(data: &[u8], passphrase: &str) -> DbResult<Vec<u8>> {
    if data.len() < HEADER_LEN + 16 || &data[..MAGIC.len()] != MAGIC {
        return Err(invalid("ce n'est pas une sauvegarde chiffrée MJQbe"));
    }
    let (header, sealed) = data.split_at(HEADER_LEN);
    let salt = &header[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce = &header[MAGIC.len() + SALT_LEN..];
    let key = derive_key(passphrase, salt)?;
    ChaCha20Poly1305::new(Key::from_slice(&key))
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: sealed,
                aad: header,
            },
        )
        .map_err(|_| invalid("mot de passe incorrect ou fichier modifié"))
}

/// Fichier temporaire privé (0600 sous Unix) dans un dossier à nous.
struct PrivateTemp {
    dir: std::path::PathBuf,
}

impl PrivateTemp {
    fn new() -> DbResult<Self> {
        let mut id = [0u8; 8];
        OsRng.fill_bytes(&mut id);
        let name: String = id.iter().map(|b| format!("{b:02x}")).collect();
        let dir = std::env::temp_dir().join(format!("mjqbe-bk-{name}"));
        std::fs::create_dir(&dir).map_err(DbError::Io)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
                .map_err(DbError::Io)?;
        }
        Ok(Self { dir })
    }

    fn file(&self) -> std::path::PathBuf {
        self.dir.join("db.sqlite3")
    }
}

impl Drop for PrivateTemp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Db {
    /// Sauvegarde chiffrée par mot de passe. Refuse d'écraser un fichier.
    pub fn backup_encrypted_to(&self, dest: &Path, passphrase: &str) -> DbResult<()> {
        check_passphrase(passphrase)?;
        if dest.exists() {
            return Err(DbError::BackupExists(dest.display().to_string()));
        }
        let tmp = PrivateTemp::new()?;
        self.backup_to(&tmp.file())?;
        let plain = std::fs::read(tmp.file()).map_err(DbError::Io)?;
        let sealed = encrypt(&plain, passphrase)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dest)
            .map_err(DbError::Io)?;
        file.write_all(&sealed).map_err(DbError::Io)?;
        file.sync_all().map_err(DbError::Io)
    }

    /// Restaure une sauvegarde chiffrée. La base en service n'est touchée
    /// qu'après déchiffrement et contrôle du contenu.
    pub fn restore_encrypted_from(&self, src: &Path, passphrase: &str) -> DbResult<()> {
        let data = std::fs::read(src).map_err(DbError::Io)?;
        let plain = decrypt(&data, passphrase)?;
        let tmp = PrivateTemp::new()?;
        std::fs::write(tmp.file(), plain).map_err(DbError::Io)?;
        self.restore_from(&tmp.file())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::backup::tests::{dump, populate, temp_file};

    #[test]
    fn encrypted_backup_restores_identical_data_and_hides_it() {
        let original = Db::open_in_memory().unwrap();
        populate(&original);
        let before = dump(&original);
        let file = temp_file("enc.mjqbk");
        original
            .backup_encrypted_to(&file, "mot-de-passe-1")
            .unwrap();

        let raw = std::fs::read(&file).unwrap();
        assert!(raw.starts_with(MAGIC));
        assert!(
            !raw.windows(15).any(|w| w == b"SQLite format 3"),
            "pas de SQLite en clair"
        );
        assert!(!raw.windows(4).any(|w| w == b"Jade"), "pas de nom en clair");

        let fresh = Db::open_in_memory().unwrap();
        fresh
            .restore_encrypted_from(&file, "mot-de-passe-1")
            .unwrap();
        assert_eq!(dump(&fresh), before);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn wrong_password_leaves_the_database_untouched() {
        let db = Db::open_in_memory().unwrap();
        populate(&db);
        let before = dump(&db);
        let file = temp_file("enc-wrong.mjqbk");
        db.backup_encrypted_to(&file, "mot-de-passe-1").unwrap();
        db.conn().execute("DELETE FROM users", []).unwrap();
        let after_delete = dump(&db);
        assert!(
            db.restore_encrypted_from(&file, "mauvais-mot-de-passe")
                .is_err()
        );
        assert_eq!(dump(&db), after_delete, "rien n'a changé");
        db.restore_encrypted_from(&file, "mot-de-passe-1").unwrap();
        assert_eq!(dump(&db), before);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn encrypted_backup_refuses_overwrite_and_temp_dir_is_removed() {
        let db = Db::open_in_memory().unwrap();
        let file = temp_file("enc-exists.mjqbk");
        db.backup_encrypted_to(&file, "mot-de-passe-1").unwrap();
        assert!(matches!(
            db.backup_encrypted_to(&file, "mot-de-passe-1"),
            Err(DbError::BackupExists(_))
        ));
        assert!(
            db.backup_encrypted_to(&temp_file("short.mjqbk"), "court")
                .is_err()
        );
        let tmp = PrivateTemp::new().unwrap();
        let dir = tmp.dir.clone();
        assert!(dir.exists());
        drop(tmp);
        assert!(!dir.exists(), "dossier temporaire supprimé");
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn round_trip_and_wrong_password() {
        let sealed = encrypt(b"contenu secret", "un-bon-mot-de-passe").unwrap();
        assert_eq!(
            decrypt(&sealed, "un-bon-mot-de-passe").unwrap(),
            b"contenu secret"
        );
        assert!(decrypt(&sealed, "un-autre-mot-de-passe").is_err());
    }

    #[test]
    fn ciphertext_hides_plaintext_and_differs_each_time() {
        let a = encrypt(b"Jade administrateur", "mot-de-passe-1").unwrap();
        let b = encrypt(b"Jade administrateur", "mot-de-passe-1").unwrap();
        assert_ne!(a, b, "sel et nonce aléatoires");
        assert!(!a.windows(4).any(|w| w == b"Jade"));
    }

    #[test]
    fn any_tampering_is_detected() {
        let sealed = encrypt(b"abcdef", "mot-de-passe-1").unwrap();
        for i in [
            0,
            MAGIC.len() + 1,
            HEADER_LEN - 1,
            HEADER_LEN,
            sealed.len() - 1,
        ] {
            let mut bad = sealed.clone();
            bad[i] ^= 1;
            assert!(decrypt(&bad, "mot-de-passe-1").is_err(), "octet {i}");
        }
        assert!(decrypt(&sealed[..sealed.len() - 1], "mot-de-passe-1").is_err());
    }

    #[test]
    fn weak_or_foreign_input_is_refused() {
        assert!(encrypt(b"x", "court").is_err());
        assert!(
            decrypt(
                b"SQLite format 3\0 et le reste du fichier clair",
                "mot-de-passe-1"
            )
            .is_err()
        );
    }
}
