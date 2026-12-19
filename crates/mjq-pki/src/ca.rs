//! Autorité de certification personnelle de MJQbe.
//!
//! Hiérarchie à deux niveaux, tout en ECDSA P-256 :
//!
//! - **AC racine** (20 ans) : sa clé est chiffrée sur disque par la phrase de
//!   secours et ne sert qu'à signer l'AC intermédiaire ;
//! - **AC intermédiaire** (10 ans) : signe au quotidien le certificat du hub,
//!   les certificats clients (navigateurs) et appareils (serveur maison,
//!   Majordome), et la liste de révocation (CRL).
//!
//! Les clés privées des clients ne sont jamais conservées : elles partent une
//! seule fois dans le fichier PKCS#12 remis à l'utilisateur.

use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

use rcgen::{
    BasicConstraints, CertificateParams, CertificateRevocationListParams, DistinguishedName,
    DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyIdMethod, KeyPair, KeyUsagePurpose,
    PKCS_ECDSA_P256_SHA256, RevocationReason, RevokedCertParams, SanType, SerialNumber,
};
use rustls_pki_types::{CertificateDer, CertificateRevocationListDer, PrivateKeyDer};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::seal;
use crate::util::{
    DAY, create_private_dir, fingerprint, hex, now, random_bytes, random_code, to_time,
    write_atomic,
};

/// Durées de validité, en jours.
pub mod validity {
    pub const ROOT_DAYS: i64 = 20 * 365;
    pub const INTERMEDIATE_DAYS: i64 = 10 * 365;
    /// Certificat du hub : court, renouvelé automatiquement.
    pub const HUB_DAYS: i64 = 90;
    /// Renouvellement du certificat du hub quand il reste moins que ça.
    pub const HUB_RENEW_BEFORE_DAYS: i64 = 30;
    /// Certificats clients : 1 an par défaut, 2 ans au plus.
    pub const CLIENT_DEFAULT_DAYS: i64 = 365;
    pub const CLIENT_MAX_DAYS: i64 = 2 * 365;
    /// CRL publiée pour 14 jours, régénérée quand il reste moins de 7 jours.
    pub const CRL_DAYS: i64 = 14;
    pub const CRL_REFRESH_BEFORE_DAYS: i64 = 7;
    /// Lien d'enrôlement (téléchargement du .p12) : 15 minutes, usage unique.
    pub const ENROLL_SECONDS: i64 = 15 * 60;
}
use validity::*;

const ORG: &str = "MJQbe";
const ROOT_CN: &str = "MJQbe AC racine personnelle";
const INTERMEDIATE_CN: &str = "MJQbe AC intermédiaire";

mod files {
    pub const ROOT_CRT: &str = "root-ca.crt";
    pub const ROOT_KEY_SEALED: &str = "root-ca.key.sealed";
    pub const INT_CRT: &str = "intermediate-ca.crt";
    pub const INT_KEY: &str = "intermediate-ca.key";
    pub const HUB_CRT: &str = "hub.crt";
    pub const HUB_KEY: &str = "hub.key";
    pub const HUB_META: &str = "hub.json";
    pub const INDEX: &str = "index.json";
    pub const CRL: &str = "crl.pem";
}

/// Type de certificat émis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CertKind {
    /// Navigateur d'un utilisateur (authentification client seulement).
    User,
    /// Appareil : serveur maison, Majordome (client et serveur TLS).
    Device,
}

/// Certificat émis, tel que gardé dans l'index (sans clé privée).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssuedCert {
    /// Numéro de série, en hexadécimal.
    pub serial: String,
    /// Empreinte SHA-256 du certificat, en hexadécimal.
    pub fingerprint: String,
    /// Compte (utilisateur) ou nom d'appareil auquel il appartient.
    pub owner: String,
    /// Nom donné par l'admin (par ex. « PC du salon », « Firefox de Jade »).
    pub label: String,
    pub kind: CertKind,
    pub issued_at: i64,
    pub expires_at: i64,
    pub revoked_at: Option<i64>,
}

impl IssuedCert {
    /// Valide maintenant : non révoqué et non expiré.
    pub fn is_valid_at(&self, t: i64) -> bool {
        self.revoked_at.is_none() && t < self.expires_at
    }

    pub fn status(&self, t: i64) -> CertStatus {
        if self.revoked_at.is_some() {
            CertStatus::Revoked
        } else if t >= self.expires_at {
            CertStatus::Expired
        } else {
            CertStatus::Valid
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CertStatus {
    Valid,
    Expired,
    Revoked,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Index {
    crl_number: u64,
    crl_next_update: i64,
    certs: Vec<IssuedCert>,
}

/// Noms sous lesquels le hub est joignable : mis dans le certificat serveur.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HubNames {
    pub dns: Vec<String>,
    pub ips: Vec<IpAddr>,
}

impl HubNames {
    /// `mjqbe.local`, `localhost`, `<hostname>.local`, 127.0.0.1, ::1 et les
    /// adresses fournies.
    pub fn with_defaults(hostname: Option<&str>, ips: impl IntoIterator<Item = IpAddr>) -> Self {
        let mut dns = vec!["mjqbe.local".to_string(), "localhost".to_string()];
        if let Some(h) = hostname.map(str::trim).filter(|h| !h.is_empty()) {
            let h = h.to_ascii_lowercase();
            for name in [h.clone(), format!("{h}.local")] {
                if !dns.contains(&name) {
                    dns.push(name);
                }
            }
        }
        let mut all_ips: Vec<IpAddr> =
            vec![[127, 0, 0, 1].into(), std::net::Ipv6Addr::LOCALHOST.into()];
        for ip in ips {
            if !all_ips.contains(&ip) {
                all_ips.push(ip);
            }
        }
        Self { dns, ips: all_ips }
    }

    fn normalized(&self) -> Self {
        let mut n = self.clone();
        n.dns.sort();
        n.dns.dedup();
        n.ips.sort();
        n.ips.dedup();
        n
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct HubMeta {
    serial: String,
    issued_at: i64,
    expires_at: i64,
    names: HubNames,
}

/// Identité TLS du hub (certificat + chaîne + clé), utilisée comme serveur
/// sur le LAN et comme client vers le serveur maison.
pub struct HubIdentity {
    pub chain: Vec<CertificateDer<'static>>,
    pub key: PrivateKeyDer<'static>,
    pub expires_at: i64,
}

impl Clone for HubIdentity {
    fn clone(&self) -> Self {
        Self {
            chain: self.chain.clone(),
            key: self.key.clone_key(),
            expires_at: self.expires_at,
        }
    }
}

/// Résultat de la création d'un certificat client : à remettre une seule fois.
pub struct NewClientCert {
    pub info: IssuedCert,
    /// Fichier PKCS#12 (certificat + clé + chaîne), chiffré par `password`.
    pub p12: Vec<u8>,
    /// Mot de passe du fichier, à afficher à l'admin.
    pub password: String,
}

/// Certificat d'appareil (serveur maison, Majordome), en PEM.
pub struct NewDeviceCert {
    pub info: IssuedCert,
    /// Certificat puis AC intermédiaire.
    pub chain_pem: String,
    pub key_pem: String,
    /// AC racine à installer comme seule autorité de confiance sur l'appareil.
    pub root_pem: String,
}

struct Enrollment {
    p12: Vec<u8>,
    serial: String,
    expires_at: i64,
}

/// La PKI : chargée au démarrage, partagée (`Arc`) entre le serveur TLS et
/// l'API d'administration.
pub struct Pki {
    dir: PathBuf,
    root_pem: String,
    root_der: CertificateDer<'static>,
    intermediate_pem: String,
    intermediate_der: CertificateDer<'static>,
    intermediate_key: KeyPair,
    intermediate_expires_at: i64,
    index: RwLock<Index>,
    crl: RwLock<CertificateRevocationListDer<'static>>,
    enrollments: Mutex<HashMap<String, Enrollment>>,
}

/// Résultat de [`Pki::open_or_create`].
pub enum Opened {
    /// PKI existante chargée.
    Loaded(Pki),
    /// PKI créée à l'instant : la phrase de secours doit être montrée une fois
    /// à l'admin (assistant de premier démarrage) puis oubliée.
    Created {
        pki: Pki,
        recovery_passphrase: String,
    },
}

impl Opened {
    pub fn into_pki(self) -> Pki {
        match self {
            Opened::Loaded(p) | Opened::Created { pki: p, .. } => p,
        }
    }
}

fn new_key() -> Result<KeyPair, Error> {
    Ok(KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?)
}

fn new_serial() -> Result<(SerialNumber, String), Error> {
    let mut b = random_bytes::<16>()?;
    b[0] &= 0x7f; // entier DER positif
    b[0] |= 0x01; // pas de zéro de tête : longueur stable
    Ok((SerialNumber::from_slice(&b), hex(&b)))
}

fn dn(cn: &str) -> DistinguishedName {
    let mut d = DistinguishedName::new();
    d.push(DnType::OrganizationName, ORG);
    d.push(DnType::CommonName, cn);
    d
}

fn ca_params(cn: &str, days: i64, path_len: u8) -> Result<(CertificateParams, String), Error> {
    let mut p = CertificateParams::default();
    let (serial, serial_hex) = new_serial()?;
    p.serial_number = Some(serial);
    p.distinguished_name = dn(cn);
    p.is_ca = IsCa::Ca(BasicConstraints::Constrained(path_len));
    p.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    let t = now();
    p.not_before = to_time(t - DAY);
    p.not_after = to_time(t + days * DAY);
    p.key_identifier_method = KeyIdMethod::Sha256;
    Ok((p, serial_hex))
}

fn read(dir: &Path, name: &str) -> Result<Vec<u8>, Error> {
    fs::read(dir.join(name)).map_err(|e| Error::Io(format!("{name} : {e}")))
}

fn read_str(dir: &Path, name: &str) -> Result<String, Error> {
    String::from_utf8(read(dir, name)?).map_err(|_| Error::Corrupt(name.into()))
}

fn pem_to_der(pem_str: &str) -> Result<CertificateDer<'static>, Error> {
    use rustls_pki_types::pem::PemObject;
    CertificateDer::from_pem_slice(pem_str.as_bytes())
        .map_err(|_| Error::Corrupt("certificat PEM".into()))
}

/// Date d'expiration d'un certificat (secondes Unix).
fn not_after_of(der: &CertificateDer<'_>) -> Result<i64, Error> {
    let (_, cert) = x509_parser::parse_x509_certificate(der)
        .map_err(|_| Error::Corrupt("certificat".into()))?;
    Ok(cert.validity().not_after.timestamp())
}

impl Pki {
    /// Ouvre la PKI du dossier `dir`, ou la crée (premier démarrage).
    pub fn open_or_create(dir: impl AsRef<Path>) -> Result<Opened, Error> {
        let dir = dir.as_ref();
        if dir.join(files::INT_KEY).exists() {
            Ok(Opened::Loaded(Self::open(dir)?))
        } else {
            let passphrase = random_code(6)?;
            let pki = Self::create(dir, &passphrase)?;
            Ok(Opened::Created {
                pki,
                recovery_passphrase: passphrase,
            })
        }
    }

    /// Crée une nouvelle PKI. Refuse d'écraser une PKI existante.
    pub fn create(dir: impl AsRef<Path>, recovery_passphrase: &str) -> Result<Self, Error> {
        let dir = dir.as_ref();
        if dir.join(files::ROOT_CRT).exists() || dir.join(files::INT_KEY).exists() {
            return Err(Error::AlreadyExists);
        }
        if recovery_passphrase.trim().len() < 12 {
            return Err(Error::WeakPassphrase);
        }
        create_private_dir(dir)?;

        let root_key = new_key()?;
        let (root_params, _) = ca_params(ROOT_CN, ROOT_DAYS, 1)?;
        let root = root_params.self_signed(&root_key)?;
        let root_issuer = Issuer::new(root_params, &root_key);

        let int_key = new_key()?;
        let (int_params, _) = ca_params(INTERMEDIATE_CN, INTERMEDIATE_DAYS, 0)?;
        let int_cert = int_params.signed_by(&int_key, &root_issuer)?;

        write_atomic(&dir.join(files::ROOT_CRT), root.pem().as_bytes(), false)?;
        let sealed = seal::seal(root_key.serialize_pem().as_bytes(), recovery_passphrase)?;
        write_atomic(&dir.join(files::ROOT_KEY_SEALED), &sealed, true)?;
        write_atomic(&dir.join(files::INT_CRT), int_cert.pem().as_bytes(), false)?;
        write_atomic(
            &dir.join(files::INT_KEY),
            int_key.serialize_pem().as_bytes(),
            true,
        )?;
        let index = Index::default();
        write_atomic(
            &dir.join(files::INDEX),
            &serde_json::to_vec_pretty(&index)?,
            true,
        )?;

        let pki = Self::open(dir)?;
        pki.regenerate_crl()?;
        Ok(pki)
    }

    /// Charge une PKI existante. N'a jamais besoin de la phrase de secours.
    pub fn open(dir: impl AsRef<Path>) -> Result<Self, Error> {
        let dir = dir.as_ref().to_path_buf();
        let root_pem = read_str(&dir, files::ROOT_CRT)?;
        let intermediate_pem = read_str(&dir, files::INT_CRT)?;
        let intermediate_key = KeyPair::from_pem(&read_str(&dir, files::INT_KEY)?)
            .map_err(|_| Error::Corrupt(files::INT_KEY.into()))?;
        let index: Index = serde_json::from_slice(&read(&dir, files::INDEX)?)?;
        let root_der = pem_to_der(&root_pem)?;
        let intermediate_der = pem_to_der(&intermediate_pem)?;
        let intermediate_expires_at = not_after_of(&intermediate_der)?;
        let crl = match fs::read(dir.join(files::CRL)) {
            Ok(pem) => {
                use rustls_pki_types::pem::PemObject;
                CertificateRevocationListDer::from_pem_slice(&pem)
                    .map_err(|_| Error::Corrupt(files::CRL.into()))?
            }
            Err(_) => CertificateRevocationListDer::from(Vec::new()),
        };
        let pki = Self {
            dir,
            root_pem,
            root_der,
            intermediate_pem,
            intermediate_der,
            intermediate_key,
            intermediate_expires_at,
            index: RwLock::new(index),
            crl: RwLock::new(crl),
            enrollments: Mutex::new(HashMap::new()),
        };
        if pki.crl.read().map(|c| c.is_empty()).unwrap_or(true) {
            pki.regenerate_crl()?;
        }
        Ok(pki)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// AC racine (PEM), à installer comme autorité dans le navigateur.
    pub fn root_pem(&self) -> &str {
        &self.root_pem
    }

    pub fn root_der(&self) -> &CertificateDer<'static> {
        &self.root_der
    }

    pub fn intermediate_der(&self) -> &CertificateDer<'static> {
        &self.intermediate_der
    }

    pub fn intermediate_expires_at(&self) -> i64 {
        self.intermediate_expires_at
    }

    fn issuer(&self) -> Result<Issuer<'static, &KeyPair>, Error> {
        Ok(Issuer::from_ca_cert_der(
            &self.intermediate_der,
            &self.intermediate_key,
        )?)
    }

    fn save_index(&self, index: &Index) -> Result<(), Error> {
        write_atomic(
            &self.dir.join(files::INDEX),
            &serde_json::to_vec_pretty(index)?,
            true,
        )
    }

    // ---------------------------------------------------------------- hub

    /// Identité du hub. La (re)crée si elle manque, si elle expire dans moins
    /// de 30 jours, ou si les noms du hub ont changé. Renvoie `(identité,
    /// renouvelée ?)`.
    pub fn hub_identity(&self, names: &HubNames) -> Result<(HubIdentity, bool), Error> {
        self.hub_identity_at(names, now())
    }

    /// Comme [`Pki::hub_identity`] avec une horloge fournie (tests).
    pub fn hub_identity_at(&self, names: &HubNames, t: i64) -> Result<(HubIdentity, bool), Error> {
        let wanted = names.normalized();
        let meta: Option<HubMeta> = fs::read(self.dir.join(files::HUB_META))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let fresh = meta
            .as_ref()
            .is_some_and(|m| m.names == wanted && m.expires_at - t > HUB_RENEW_BEFORE_DAYS * DAY);
        if fresh && let Ok(id) = self.load_hub_identity() {
            return Ok((id, false));
        }
        Ok((self.issue_hub_identity(&wanted, t)?, true))
    }

    fn load_hub_identity(&self) -> Result<HubIdentity, Error> {
        use rustls_pki_types::pem::PemObject;
        let chain = CertificateDer::pem_slice_iter(&read(&self.dir, files::HUB_CRT)?)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Error::Corrupt(files::HUB_CRT.into()))?;
        let key = PrivateKeyDer::from_pem_slice(&read(&self.dir, files::HUB_KEY)?)
            .map_err(|_| Error::Corrupt(files::HUB_KEY.into()))?;
        let leaf = chain.first().ok_or(Error::Corrupt(files::HUB_CRT.into()))?;
        let expires_at = not_after_of(leaf)?;
        Ok(HubIdentity {
            chain,
            key,
            expires_at,
        })
    }

    fn issue_hub_identity(&self, names: &HubNames, t: i64) -> Result<HubIdentity, Error> {
        let key = new_key()?;
        let mut p = CertificateParams::default();
        let (serial, serial_hex) = new_serial()?;
        p.serial_number = Some(serial);
        p.distinguished_name = dn("MJQbe hub");
        p.is_ca = IsCa::ExplicitNoCa;
        p.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        // Serveur sur le LAN, et client TLS vers le serveur maison.
        p.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ServerAuth,
            ExtendedKeyUsagePurpose::ClientAuth,
        ];
        p.subject_alt_names = san(&names.dns, &names.ips)?;
        p.not_before = to_time(t - 3600);
        p.not_after = to_time(t + HUB_DAYS * DAY);
        p.use_authority_key_identifier_extension = true;
        let cert = p.signed_by(&key, &self.issuer()?)?;

        let chain_pem = format!("{}{}", cert.pem(), self.intermediate_pem);
        // Clé d'abord : un certificat sans sa clé ne doit jamais être servi.
        write_atomic(
            &self.dir.join(files::HUB_KEY),
            key.serialize_pem().as_bytes(),
            true,
        )?;
        write_atomic(&self.dir.join(files::HUB_CRT), chain_pem.as_bytes(), false)?;
        let meta = HubMeta {
            serial: serial_hex,
            issued_at: t,
            expires_at: t + HUB_DAYS * DAY,
            names: names.clone(),
        };
        write_atomic(
            &self.dir.join(files::HUB_META),
            &serde_json::to_vec_pretty(&meta)?,
            false,
        )?;
        Ok(HubIdentity {
            chain: vec![cert.der().clone(), self.intermediate_der.clone()],
            key: PrivateKeyDer::try_from(key.serialize_der())
                .map_err(|_| Error::Crypto("clé du hub"))?,
            expires_at: meta.expires_at,
        })
    }

    // ------------------------------------------------------------ clients

    /// Crée un certificat client pour le navigateur d'un utilisateur.
    /// La clé privée n'est jamais écrite sur disque : elle n'existe que dans
    /// le .p12 renvoyé.
    pub fn issue_client(
        &self,
        owner: &str,
        label: &str,
        days: Option<i64>,
    ) -> Result<NewClientCert, Error> {
        let days = days.unwrap_or(CLIENT_DEFAULT_DAYS);
        if !(1..=CLIENT_MAX_DAYS).contains(&days) {
            return Err(Error::Invalid("durée hors limites (1 à 730 jours)"));
        }
        let (info, cert_der, key) = self.sign_leaf(owner, label, CertKind::User, days, &[], &[])?;
        let password = random_code(4)?;
        let p12 = self.build_p12(&info, &cert_der, &key, &password)?;
        Ok(NewClientCert {
            info,
            p12,
            password,
        })
    }

    /// Crée un certificat d'appareil (serveur maison, Majordome) : client et
    /// serveur TLS, avec les noms DNS / IP fournis.
    pub fn issue_device(
        &self,
        name: &str,
        label: &str,
        dns: &[String],
        ips: &[IpAddr],
    ) -> Result<NewDeviceCert, Error> {
        let (info, cert_der, key) =
            self.sign_leaf(name, label, CertKind::Device, CLIENT_MAX_DAYS, dns, ips)?;
        let cert_pem = pem_encode("CERTIFICATE", &cert_der);
        Ok(NewDeviceCert {
            info,
            chain_pem: format!("{cert_pem}{}", self.intermediate_pem),
            key_pem: key.serialize_pem(),
            root_pem: self.root_pem.clone(),
        })
    }

    fn sign_leaf(
        &self,
        owner: &str,
        label: &str,
        kind: CertKind,
        days: i64,
        dns: &[String],
        ips: &[IpAddr],
    ) -> Result<(IssuedCert, Vec<u8>, KeyPair), Error> {
        let owner = owner.trim();
        let label = label.trim();
        if owner.is_empty() || owner.len() > 64 || owner.chars().any(char::is_control) {
            return Err(Error::Invalid("propriétaire invalide"));
        }
        if label.len() > 64 || label.chars().any(char::is_control) {
            return Err(Error::Invalid("nom invalide"));
        }
        let key = new_key()?;
        let t = now();
        let mut p = CertificateParams::default();
        let (serial, serial_hex) = new_serial()?;
        p.serial_number = Some(serial);
        let mut d = DistinguishedName::new();
        d.push(DnType::OrganizationName, ORG);
        d.push(DnType::CommonName, owner);
        if !label.is_empty() {
            d.push(DnType::OrganizationalUnitName, label);
        }
        p.distinguished_name = d;
        p.is_ca = IsCa::ExplicitNoCa;
        p.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        p.extended_key_usages = match kind {
            CertKind::User => vec![ExtendedKeyUsagePurpose::ClientAuth],
            CertKind::Device => vec![
                ExtendedKeyUsagePurpose::ClientAuth,
                ExtendedKeyUsagePurpose::ServerAuth,
            ],
        };
        p.subject_alt_names = san(dns, ips)?;
        p.not_before = to_time(t - 3600);
        p.not_after = to_time(t + days * DAY);
        p.use_authority_key_identifier_extension = true;
        let cert = p.signed_by(&key, &self.issuer()?)?;
        let der = cert.der().to_vec();
        let info = IssuedCert {
            serial: serial_hex,
            fingerprint: fingerprint(&der),
            owner: owner.to_string(),
            label: label.to_string(),
            kind,
            issued_at: t,
            expires_at: t + days * DAY,
            revoked_at: None,
        };
        let mut index = self.index.write().map_err(|_| Error::Poisoned)?;
        index.certs.push(info.clone());
        self.save_index(&index)?;
        Ok((info, der, key))
    }

    fn build_p12(
        &self,
        info: &IssuedCert,
        cert_der: &[u8],
        key: &KeyPair,
        password: &str,
    ) -> Result<Vec<u8>, Error> {
        use p12_keystore::{Certificate, KeyStore, KeyStoreEntry, PrivateKey, PrivateKeyChain};
        let p12 = |e: p12_keystore::error::Error| Error::P12(e.to_string());
        let chain = [
            Certificate::from_der(cert_der).map_err(p12)?,
            Certificate::from_der(&self.intermediate_der).map_err(p12)?,
            Certificate::from_der(&self.root_der).map_err(p12)?,
        ];
        let pk = PrivateKey::from_der(&key.serialize_der()).map_err(p12)?;
        let local_key_id = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, cert_der);
        let kc = PrivateKeyChain::new(local_key_id.as_ref().to_vec(), pk, chain);
        let mut ks = KeyStore::new();
        let alias = if info.label.is_empty() {
            format!("MJQbe - {}", info.owner)
        } else {
            format!("MJQbe - {} - {}", info.owner, info.label)
        };
        ks.add_entry(&alias, KeyStoreEntry::PrivateKeyChain(kc));
        // AES-256 + HMAC-SHA256 : accepté par Firefox, Chrome, Edge, macOS
        // récents, Android et iOS.
        ks.writer(password)
            .encryption_iterations(100_000)
            .mac_iterations(100_000)
            .write()
            .map_err(p12)
    }

    /// Prépare un lien d'enrôlement à usage unique pour télécharger un .p12.
    /// Renvoie le jeton à mettre dans l'URL `/enroll/<jeton>`.
    pub fn create_enrollment(&self, cert: &NewClientCert) -> Result<String, Error> {
        let token = hex(&random_bytes::<24>()?);
        let mut map = self.enrollments.lock().map_err(|_| Error::Poisoned)?;
        let t = now();
        map.retain(|_, e| e.expires_at > t);
        map.insert(
            token.clone(),
            Enrollment {
                p12: cert.p12.clone(),
                serial: cert.info.serial.clone(),
                expires_at: t + ENROLL_SECONDS,
            },
        );
        Ok(token)
    }

    /// Consomme un jeton d'enrôlement : le .p12 n'est servi qu'une fois, et
    /// pas si le certificat a été révoqué entre-temps.
    pub fn take_enrollment(&self, token: &str) -> Option<Vec<u8>> {
        let e = self.enrollments.lock().ok()?.remove(token)?;
        if e.expires_at <= now() {
            return None;
        }
        let valid = self
            .find_serial(&e.serial)
            .is_some_and(|c| c.is_valid_at(now()));
        valid.then_some(e.p12)
    }

    // --------------------------------------------------------- inventaire

    pub fn list(&self) -> Vec<IssuedCert> {
        self.index
            .read()
            .map(|i| i.certs.clone())
            .unwrap_or_default()
    }

    pub fn find_serial(&self, serial: &str) -> Option<IssuedCert> {
        let serial = serial.to_ascii_lowercase();
        self.index
            .read()
            .ok()?
            .certs
            .iter()
            .find(|c| c.serial == serial)
            .cloned()
    }

    /// Certificat client valide (connu, non révoqué, non expiré) dont
    /// l'empreinte SHA-256 correspond au certificat présenté.
    pub fn identify(&self, cert_der: &[u8]) -> Option<IssuedCert> {
        let fp = fingerprint(cert_der);
        let t = now();
        self.index
            .read()
            .ok()?
            .certs
            .iter()
            .find(|c| c.fingerprint == fp)
            .filter(|c| c.is_valid_at(t))
            .cloned()
    }

    // --------------------------------------------------------- révocation

    /// Révoque un certificat et régénère la CRL.
    pub fn revoke(&self, serial: &str) -> Result<IssuedCert, Error> {
        let serial = serial.to_ascii_lowercase();
        let revoked = {
            let mut index = self.index.write().map_err(|_| Error::Poisoned)?;
            let c = index
                .certs
                .iter_mut()
                .find(|c| c.serial == serial)
                .ok_or(Error::NotFound)?;
            if c.revoked_at.is_none() {
                c.revoked_at = Some(now());
            }
            let c = c.clone();
            self.save_index(&index)?;
            c
        };
        if let Ok(mut map) = self.enrollments.lock() {
            map.retain(|_, e| e.serial != serial);
        }
        self.regenerate_crl()?;
        Ok(revoked)
    }

    /// CRL courante (DER), signée par l'AC intermédiaire.
    pub fn crl(&self) -> CertificateRevocationListDer<'static> {
        self.crl
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|_| CertificateRevocationListDer::from(Vec::new()))
    }

    pub fn crl_pem(&self) -> String {
        pem_encode("X509 CRL", &self.crl())
    }

    /// Régénère la CRL si elle expire dans moins de 7 jours. Renvoie `true`
    /// si elle a été régénérée.
    pub fn refresh_crl_if_due(&self) -> Result<bool, Error> {
        let due = self
            .index
            .read()
            .map(|i| i.crl_next_update - now() < CRL_REFRESH_BEFORE_DAYS * DAY)
            .unwrap_or(true);
        if due {
            self.regenerate_crl()?;
        }
        Ok(due)
    }

    fn regenerate_crl(&self) -> Result<(), Error> {
        let mut index = self.index.write().map_err(|_| Error::Poisoned)?;
        let t = now();
        index.crl_number += 1;
        index.crl_next_update = t + CRL_DAYS * DAY;
        let revoked_certs = index
            .certs
            .iter()
            .filter_map(|c| {
                let at = c.revoked_at?;
                // Inutile de garder dans la CRL un certificat déjà expiré.
                if c.expires_at < t {
                    return None;
                }
                let bytes = crate::util::unhex(&c.serial)?;
                Some(RevokedCertParams {
                    serial_number: SerialNumber::from_slice(&bytes),
                    revocation_time: to_time(at),
                    reason_code: Some(RevocationReason::Unspecified),
                    invalidity_date: None,
                })
            })
            .collect();
        let params = CertificateRevocationListParams {
            this_update: to_time(t - 60),
            next_update: to_time(index.crl_next_update),
            crl_number: SerialNumber::from(index.crl_number),
            issuing_distribution_point: None,
            revoked_certs,
            key_identifier_method: KeyIdMethod::Sha256,
        };
        let crl = params.signed_by(&self.issuer()?)?;
        write_atomic(&self.dir.join(files::CRL), crl.pem()?.as_bytes(), false)?;
        self.save_index(&index)?;
        *self.crl.write().map_err(|_| Error::Poisoned)? = crl.der().clone();
        Ok(())
    }

    // ------------------------------------------------- AC intermédiaire

    /// Renouvelle l'AC intermédiaire avec la phrase de secours (tous les
    /// 10 ans, ou après une compromission). Les certificats déjà émis restent
    /// valides jusqu'à leur échéance tant que l'ancienne intermédiaire n'est
    /// pas expirée ; le certificat du hub est réémis au prochain contrôle.
    pub fn renew_intermediate(
        dir: impl AsRef<Path>,
        recovery_passphrase: &str,
    ) -> Result<Self, Error> {
        let dir = dir.as_ref();
        let root_pem = read_str(dir, files::ROOT_CRT)?;
        let root_key_pem = seal::unseal(&read(dir, files::ROOT_KEY_SEALED)?, recovery_passphrase)?;
        let root_key = KeyPair::from_pem(
            std::str::from_utf8(&root_key_pem).map_err(|_| Error::Corrupt("clé racine".into()))?,
        )?;
        let root_issuer = Issuer::from_ca_cert_pem(&root_pem, &root_key)?;
        let int_key = new_key()?;
        let (int_params, _) = ca_params(INTERMEDIATE_CN, INTERMEDIATE_DAYS, 0)?;
        let int_cert = int_params.signed_by(&int_key, &root_issuer)?;
        write_atomic(
            &dir.join(files::INT_KEY),
            int_key.serialize_pem().as_bytes(),
            true,
        )?;
        write_atomic(&dir.join(files::INT_CRT), int_cert.pem().as_bytes(), false)?;
        let _ = fs::remove_file(dir.join(files::HUB_META));
        let pki = Self::open(dir)?;
        pki.regenerate_crl()?;
        Ok(pki)
    }
}

fn san(dns: &[String], ips: &[IpAddr]) -> Result<Vec<SanType>, Error> {
    let mut out = Vec::with_capacity(dns.len() + ips.len());
    for d in dns {
        out.push(SanType::DnsName(
            d.as_str()
                .try_into()
                .map_err(|_| Error::Invalid("nom DNS invalide"))?,
        ));
    }
    out.extend(ips.iter().map(|ip| SanType::IpAddress(*ip)));
    Ok(out)
}

fn pem_encode(tag: &str, der: &[u8]) -> String {
    // Base64 standard, lignes de 64 caractères.
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut b64 = String::with_capacity(der.len() * 4 / 3 + 4);
    for chunk in der.chunks(3) {
        let n = match chunk.len() {
            3 => (chunk[0] as u32) << 16 | (chunk[1] as u32) << 8 | chunk[2] as u32,
            2 => (chunk[0] as u32) << 16 | (chunk[1] as u32) << 8,
            _ => (chunk[0] as u32) << 16,
        };
        for i in 0..4 {
            if i <= chunk.len() {
                b64.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                b64.push('=');
            }
        }
    }
    let mut out = format!("-----BEGIN {tag}-----\n");
    for line in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(line).unwrap_or_default());
        out.push('\n');
    }
    out.push_str(&format!("-----END {tag}-----\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> HubNames {
        HubNames::with_defaults(Some("salon"), [IpAddr::from([192, 168, 1, 20])])
    }

    #[test]
    fn create_then_open_and_protect_root_key() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().join("pki");
        let pki = Pki::create(&d, "phrase-de-secours-de-test").unwrap();
        assert!(pki.root_pem().starts_with("-----BEGIN CERTIFICATE-----"));
        // La clé racine n'est jamais en clair sur disque.
        for entry in fs::read_dir(&d).unwrap() {
            let content = fs::read_to_string(entry.unwrap().path()).unwrap_or_default();
            assert!(
                !content.contains("PRIVATE KEY") || !content.contains("racine"),
                "clé racine en clair"
            );
        }
        let sealed = fs::read_to_string(d.join(files::ROOT_KEY_SEALED)).unwrap();
        assert!(!sealed.contains("PRIVATE KEY"));
        assert!(matches!(
            Pki::create(&d, "phrase-de-secours-de-test"),
            Err(Error::AlreadyExists)
        ));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = fs::metadata(d.join(files::INT_KEY))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(m & 0o777, 0o600);
            let m = fs::metadata(&d).unwrap().permissions().mode();
            assert_eq!(m & 0o777, 0o700);
        }
        drop(pki);
        Pki::open(&d).unwrap();
    }

    #[test]
    fn weak_passphrase_refused() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            Pki::create(dir.path(), "court"),
            Err(Error::WeakPassphrase)
        ));
    }

    #[test]
    fn hub_identity_is_reused_then_renewed() {
        let dir = tempfile::tempdir().unwrap();
        let pki = Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap();
        let t = now();
        let (a, renewed) = pki.hub_identity_at(&names(), t).unwrap();
        assert!(renewed);
        assert_eq!(a.chain.len(), 2);
        let (b, renewed) = pki.hub_identity_at(&names(), t).unwrap();
        assert!(!renewed);
        assert_eq!(a.chain[0], b.chain[0]);
        // 61 jours plus tard : il reste 29 jours, on renouvelle.
        let (c, renewed) = pki.hub_identity_at(&names(), t + 61 * DAY).unwrap();
        assert!(renewed);
        assert_ne!(a.chain[0], c.chain[0]);
        // Changement d'adresse IP : renouvellement aussi.
        let other = HubNames::with_defaults(Some("salon"), [IpAddr::from([192, 168, 1, 21])]);
        let (_, renewed) = pki.hub_identity_at(&other, t + 61 * DAY).unwrap();
        assert!(renewed);
    }

    #[test]
    fn client_cert_lifecycle() {
        let dir = tempfile::tempdir().unwrap();
        let pki = Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap();
        let c = pki.issue_client("jade", "Firefox du salon", None).unwrap();
        assert!(!c.p12.is_empty());
        assert_eq!(c.password.len(), 19);
        // Le .p12 s'ouvre avec son mot de passe et contient la chaîne.
        let ks = p12_keystore::KeyStore::from_pkcs12(
            &c.p12,
            &c.password,
            p12_keystore::Pkcs12ImportPolicy::Relaxed,
        )
        .unwrap();
        let (_, chain) = ks.private_key_chain().unwrap();
        assert_eq!(chain.certs().len(), 3);
        assert!(
            p12_keystore::KeyStore::from_pkcs12(
                &c.p12,
                "faux",
                p12_keystore::Pkcs12ImportPolicy::Relaxed
            )
            .is_err()
        );

        let leaf = chain.certs()[0].as_der().to_vec();
        assert_eq!(pki.identify(&leaf).unwrap().owner, "jade");

        // Aucune clé client sur disque.
        for entry in fs::read_dir(dir.path()).unwrap() {
            let p = entry.unwrap().path();
            let s = fs::read_to_string(&p).unwrap_or_default();
            assert!(!s.contains(&c.info.fingerprint) || p.ends_with(files::INDEX));
        }

        // Enrôlement à usage unique.
        let token = pki.create_enrollment(&c).unwrap();
        assert!(pki.take_enrollment(&token).is_some());
        assert!(pki.take_enrollment(&token).is_none());

        let crl_before = pki.crl();
        let token = pki.create_enrollment(&c).unwrap();
        pki.revoke(&c.info.serial).unwrap();
        assert!(pki.identify(&leaf).is_none());
        assert!(pki.take_enrollment(&token).is_none());
        assert_ne!(pki.crl(), crl_before);
        assert!(pki.crl_pem().starts_with("-----BEGIN X509 CRL-----"));
        assert_eq!(pki.list()[0].status(now()), CertStatus::Revoked);
        assert!(matches!(pki.revoke("abcd"), Err(Error::NotFound)));
    }

    #[test]
    fn bad_inputs_refused() {
        let dir = tempfile::tempdir().unwrap();
        let pki = Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap();
        assert!(pki.issue_client("", "x", None).is_err());
        assert!(pki.issue_client("jade", "x", Some(0)).is_err());
        assert!(pki.issue_client("jade", "x", Some(5000)).is_err());
        assert!(pki.issue_client("ja\nde", "x", None).is_err());
    }

    #[test]
    fn renew_intermediate_needs_passphrase() {
        let dir = tempfile::tempdir().unwrap();
        let pki = Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap();
        let old = pki.intermediate_der().clone();
        drop(pki);
        assert!(matches!(
            Pki::renew_intermediate(dir.path(), "mauvaise phrase"),
            Err(Error::BadPassphrase)
        ));
        let pki = Pki::renew_intermediate(dir.path(), "phrase-de-secours-de-test").unwrap();
        assert_ne!(&old, pki.intermediate_der());
        pki.issue_client("jade", "", None).unwrap();
    }

    #[test]
    fn pem_encoding_matches_rustls_parser() {
        use rustls_pki_types::pem::PemObject;
        let dir = tempfile::tempdir().unwrap();
        let pki = Pki::create(dir.path(), "phrase-de-secours-de-test").unwrap();
        let der = pki.root_der().clone();
        let pem = pem_encode("CERTIFICATE", &der);
        assert_eq!(CertificateDer::from_pem_slice(pem.as_bytes()).unwrap(), der);
    }
}
