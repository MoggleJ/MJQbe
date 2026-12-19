//! Chiffrement au repos de la clé de l'AC racine par la phrase de secours.
//!
//! PBKDF2-HMAC-SHA256 (600 000 itérations, recommandation OWASP) puis
//! AES-256-GCM, avec `ring`. La clé racine ne sert qu'à signer l'AC
//! intermédiaire (tous les 10 ans) : le coût de dérivation (~1 s sur un Pi 4)
//! n'est payé qu'à ce moment-là.

use std::num::NonZeroU32;

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::pbkdf2;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::util::{hex, random_bytes, unhex};

const ITERATIONS: u32 = 600_000;

#[derive(Serialize, Deserialize)]
pub(crate) struct Sealed {
    v: u8,
    kdf: String,
    iterations: u32,
    salt: String,
    nonce: String,
    ciphertext: String,
}

fn derive(passphrase: &str, salt: &[u8], iterations: u32) -> Result<LessSafeKey, Error> {
    let iterations = NonZeroU32::new(iterations).ok_or(Error::Crypto("nombre d'itérations nul"))?;
    let mut key = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        salt,
        passphrase.trim().as_bytes(),
        &mut key,
    );
    let unbound =
        UnboundKey::new(&AES_256_GCM, &key).map_err(|_| Error::Crypto("clé AES invalide"))?;
    Ok(LessSafeKey::new(unbound))
}

pub(crate) fn seal(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, Error> {
    seal_with(plaintext, passphrase, ITERATIONS)
}

pub(crate) fn seal_with(
    plaintext: &[u8],
    passphrase: &str,
    iterations: u32,
) -> Result<Vec<u8>, Error> {
    let salt = random_bytes::<16>()?;
    let nonce = random_bytes::<NONCE_LEN>()?;
    let key = derive(passphrase, &salt, iterations)?;
    let mut buf = plaintext.to_vec();
    key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut buf)
        .map_err(|_| Error::Crypto("chiffrement impossible"))?;
    let sealed = Sealed {
        v: 1,
        kdf: "pbkdf2-hmac-sha256".into(),
        iterations,
        salt: hex(&salt),
        nonce: hex(&nonce),
        ciphertext: hex(&buf),
    };
    Ok(serde_json::to_vec_pretty(&sealed)?)
}

pub(crate) fn unseal(data: &[u8], passphrase: &str) -> Result<Vec<u8>, Error> {
    let sealed: Sealed = serde_json::from_slice(data)?;
    if sealed.v != 1 || sealed.kdf != "pbkdf2-hmac-sha256" {
        return Err(Error::Crypto("format de clé scellée inconnu"));
    }
    let bad = || Error::Crypto("fichier scellé corrompu");
    let salt = unhex(&sealed.salt).ok_or_else(bad)?;
    let nonce: [u8; NONCE_LEN] = unhex(&sealed.nonce)
        .and_then(|n| n.try_into().ok())
        .ok_or_else(bad)?;
    let mut buf = unhex(&sealed.ciphertext).ok_or_else(bad)?;
    let key = derive(passphrase, &salt, sealed.iterations)?;
    let plain = key
        .open_in_place(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut buf)
        .map_err(|_| Error::BadPassphrase)?;
    Ok(plain.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wrong_passphrase() {
        let sealed = seal_with(b"secret", "phrase de secours", 1000).unwrap();
        assert!(!String::from_utf8_lossy(&sealed).contains("secret"));
        assert_eq!(unseal(&sealed, "phrase de secours").unwrap(), b"secret");
        assert!(matches!(
            unseal(&sealed, "autre"),
            Err(Error::BadPassphrase)
        ));
    }
}
