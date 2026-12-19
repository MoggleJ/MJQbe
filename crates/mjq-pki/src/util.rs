//! Petits outils : aléa, hexadécimal, horloge et écriture de fichiers privés.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use ring::rand::{SecureRandom, SystemRandom};

use crate::Error;

/// Octets aléatoires issus du générateur du système.
pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], Error> {
    let mut buf = [0u8; N];
    SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| Error::Crypto("générateur aléatoire indisponible"))?;
    Ok(buf)
}

/// Texte aléatoire lisible, sans caractères ambigus (0/O, 1/l/I), en groupes
/// de 4 séparés par des tirets. 5 bits par caractère.
pub(crate) fn random_code(groups: usize) -> Result<String, Error> {
    const SAFE: &[u8; 31] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut out = String::with_capacity(groups * 5);
    let mut i = 0;
    while i < groups * 4 {
        let [b] = random_bytes::<1>()?;
        // Rejet pour garder une distribution uniforme sur 31 symboles.
        let v = (b & 0x1f) as usize;
        if v >= SAFE.len() {
            continue;
        }
        if i > 0 && i % 4 == 0 {
            out.push('-');
        }
        out.push(SAFE[v] as char);
        i += 1;
    }
    Ok(out)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

pub(crate) fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Empreinte SHA-256 d'un certificat DER, en hexadécimal.
pub fn fingerprint(der: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, der).as_ref())
}

/// Secondes depuis l'époque Unix.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(crate) fn to_time(unix: i64) -> time::OffsetDateTime {
    time::OffsetDateTime::from_unix_timestamp(unix).unwrap_or(time::OffsetDateTime::UNIX_EPOCH)
}

pub(crate) const DAY: i64 = 86_400;

/// Écrit un fichier de façon atomique (fichier temporaire puis renommage).
/// `private` : droits 0600 sous Unix, pour les clés.
pub(crate) fn write_atomic(path: &Path, data: &[u8], private: bool) -> Result<(), Error> {
    let tmp = path.with_extension("tmp");
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(if private { 0o600 } else { 0o644 });
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if private { 0o600 } else { 0o644 };
        fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
    }
    let _ = private;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Crée le dossier de la PKI, accessible au seul propriétaire (0700).
pub(crate) fn create_private_dir(path: &Path) -> Result<(), Error> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let b = [0u8, 1, 0xab, 0xff];
        assert_eq!(hex(&b), "0001abff");
        assert_eq!(unhex("0001abff").unwrap(), b);
        assert!(unhex("0g").is_none());
    }

    #[test]
    fn codes_are_readable() {
        let c = random_code(4).unwrap();
        assert_eq!(c.len(), 19);
        assert!(c.chars().all(|ch| ch == '-' || ch.is_ascii_alphanumeric()));
        assert!(!c.contains('0') && !c.contains('O') && !c.contains('1'));
    }
}
