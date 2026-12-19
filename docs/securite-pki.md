# Sécurité réseau : PKI personnelle et TLS mutuel

> 🇫🇷 Français d'abord · 🇬🇧 [English below](#english)

Toutes les connexions de MJQbe sont chiffrées (TLS). Un appareil du réseau ne peut parler au hub que s'il présente un **certificat client** émis par l'autorité de certification (AC) personnelle de MJQbe. Tout est créé sur le hub, hors ligne, sans service tiers. Code : crate `crates/mjq-pki` ; issues #44 à #49.

## Vue d'ensemble

| Élément | Durée | Où | Protection |
|---|---|---|---|
| AC racine | 20 ans | `<données>/pki/root-ca.crt` (public) et `root-ca.key.sealed` | Clé **chiffrée** (AES-256-GCM, clé dérivée PBKDF2-SHA256 600 000 itérations) par la *phrase de secours*. Jamais en clair sur le disque. |
| AC intermédiaire | 10 ans | `intermediate-ca.crt` / `.key` | Clé en 0600, dossier en 0700, utilisateur `mjqbe` seul. Signe tout au quotidien. |
| Certificat du hub | 90 jours | `hub.crt` / `hub.key` | Renouvelé **automatiquement** (voir plus bas). |
| Certificat client (navigateur) | 1 an (2 ans max) | **aucun fichier sur le hub** | Clé générée sur le hub, livrée une seule fois dans un `.p12` protégé par mot de passe, puis oubliée. Seule l'empreinte reste dans `index.json`. |
| Certificat d'appareil (serveur maison, Majordome) | 2 ans | remis à l'appareil | Même AC ; sert aussi de client et de serveur TLS. |
| Liste de révocation (CRL) | 14 jours, régénérée à 7 jours | `crl.pem` | Signée par l'AC intermédiaire, publiée sur `/crl.pem`. |

Algorithme : ECDSA P-256 partout (léger pour un Pi 4 2 Go). Bibliothèques : `rcgen` (certificats), `rustls` avec le fournisseur `ring` (TLS), `p12-keystore` (PKCS#12).

## Règles réseau

- **HTTPS seulement.** Aucune écoute HTTP en clair, ni sur le réseau local ni sur la boucle locale (127.0.0.1). Un client qui parle HTTP ne reçoit rien. Port : 8443 (`MJQ_LAN_ADDR` pour le changer).
- **Certificat client exigé.** Sans certificat valide, seules trois routes répondent : `/ca.crt` (AC racine), `/crl.pem` et `/enroll/<jeton>` (téléchargement unique du `.p12`). Tout le reste donne 403.
- **Valide = connu, non révoqué, non expiré.** Le certificat présenté est vérifié à la poignée de main (chaîne vers l'AC MJQbe, CRL) **et** à chaque requête (empreinte dans l'index). Une révocation coupe donc même une connexion déjà ouverte à la requête suivante.
- **Écran du hub** (127.0.0.1) : TLS aussi, sans certificat client. Ses droits viendront de la session (#14).
- **Anti-CSRF.** Les navigateurs envoient le certificat client automatiquement, comme un cookie. Toute requête qui modifie exige donc l'en-tête `X-MJQ-CSRF`.
- Pas de port ouvert vers internet, pas d'UPnP. Les poignées de main TLS sont limitées (32 en parallèle, 10 s) pour ménager le Pi.

## Renouvellement automatique du certificat du hub

Toutes les 6 heures, MJQbe contrôle : (1) la CRL est régénérée s'il lui reste moins de 7 jours ; (2) le certificat du hub est réémis s'il reste moins de **30 jours**, ou si les noms du hub ont changé (nouvelle adresse IP ou nom d'hôte, contrôlés toutes les 10 minutes). La nouvelle configuration TLS remplace l'ancienne **à chaud** : les connexions ouvertes continuent, les nouvelles reçoivent le nouveau certificat. Aucun redémarrage, aucune coupure, aucun accès à internet. Le certificat contient `mjqbe.local`, `localhost`, le nom d'hôte, 127.0.0.1, ::1 et l'adresse IP du hub.

## Premier démarrage et phrase de secours

Au premier démarrage, MJQbe crée la PKI et un premier certificat administrateur (compte `admin`). Dans `<données>/premier-demarrage/` (0700) : `phrase-de-secours.txt`, `admin.p12`, `mot-de-passe-admin.txt`, `mjqbe-ac-racine.crt`. **Choix temporaire** : l'assistant de premier démarrage (#23, #49) les affichera à la TV puis supprimera ce dossier. D'ici là, récupérez-les en SSH, importez le `.p12`, notez la phrase de secours **sur papier**, puis supprimez le dossier.

La phrase de secours (24 caractères) ne sert que dans deux cas rares : renouveler l'AC intermédiaire (tous les 10 ans, ou si sa clé fuit) et reconstruire la PKI. Perdue, elle n'empêche pas le fonctionnement quotidien.

## Administration des certificats

Fonctionnalité `certificats` (permission Admin), routes `/api/v1/features/certificats` :

| Route | Rôle |
|---|---|
| `GET /` | lister (propriétaire, nom, état valide/expiré/révoqué, échéance) |
| `POST /` | créer : `{"owner":"jade","label":"Firefox du salon","days":365}` → lien d'enrôlement (15 min, usage unique) et mot de passe du `.p12`, affichés **une seule fois** |
| `POST /{serial}/revoke` | révoquer (CRL régénérée, lien d'enrôlement annulé) |
| `GET /moi` | mon propre certificat |

Création et révocation sont écrites dans le journal. L'écran d'administration (#49) viendra après validation de sa maquette ; en attendant l'API est utilisable par `curl --cert`.

## Installer son certificat dans le navigateur

L'administrateur vous remet : un **lien** (valable 15 minutes, une seule fois) et un **mot de passe**. Ouvrez le lien depuis un appareil où vous avez déjà accès, ou demandez à l'admin le fichier `mjqbe-certificat.p12`.

1. Téléchargez aussi l'AC : `https://mjqbe.local:8443/ca.crt` (avertissement de certificat normal la première fois : il disparaît une fois l'AC installée).
2. Installez l'AC comme autorité de confiance, puis le `.p12` :
   - **Firefox** : Paramètres › Vie privée et sécurité › Certificats › *Afficher les certificats*. Onglet *Autorités* › Importer `ca.crt` (cocher « identifier des sites web »). Onglet *Vos certificats* › Importer le `.p12`, saisir le mot de passe.
   - **Chrome / Edge (Windows, Linux)** : Paramètres › Confidentialité et sécurité › Sécurité › Gérer les certificats. *Autorités de certification racines de confiance* › Importer `ca.crt`. *Personnel* › Importer le `.p12`.
   - **Chrome sous Linux** : si le menu n'existe pas, `pk12util -d sql:$HOME/.pki/nssdb -i mjqbe-certificat.p12` et `certutil -d sql:$HOME/.pki/nssdb -A -t "C,," -n MJQbe -i ca.crt`.
   - **Safari / macOS** : double-cliquer sur `ca.crt` puis sur le `.p12` (Trousseau d'accès). Ouvrir l'AC › *Faire confiance* › « Toujours approuver ».
   - **Android** : Paramètres › Sécurité › Chiffrement et identifiants › Installer un certificat › *Certificat CA* puis *Certificat VPN et applications* (ou *Certificat d'utilisateur*).
   - **iPhone / iPad** : ouvrir `ca.crt` et le `.p12`, les installer dans Réglages › Profil téléchargé, puis Réglages › Général › Informations › Réglages des certificats › activer la confiance pour l'AC.
3. Ouvrez `https://mjqbe.local:8443`. Le navigateur propose votre certificat : choisissez-le.

Perte ou vol de l'appareil : demandez à l'admin de **révoquer** le certificat. Les certificats expirent au bout d'un an : l'admin en crée un nouveau.

## Serveur maison et Majordome

- **Serveur maison (facultatif)** : l'admin crée un certificat d'appareil (`kind: "device"`, avec ses noms DNS/IP). Le serveur le reçoit avec l'AC racine et n'accepte que les clients MJQbe. Le hub s'y connecte avec **sa propre identité** (TLS mutuel). Sans serveur configuré : aucune erreur.
- **Majordome** : à l'association (#24), il reçoit un certificat d'appareil ECDSA P-256 et l'AC racine, qu'il épingle. Choix : on épingle l'**AC** et non le certificat du hub, sinon le renouvellement tous les 90 jours casserait le lien (voir `docs/majordome-fonctionnalites.md`).

## Essais de navigateurs

Script `scripts/test-navigateurs.mjs` (Playwright) contre un vrai hub (`cargo run -p mjq-api --example serve_tls`) : sans certificat 403, avec certificat accès, création, enrôlement unique, révocation, HTTP en clair refusé. Il faut joindre le hub par son adresse réseau, pas par 127.0.0.1 (la boucle locale est dispensée de certificat, P-C6).

| Navigateur | Essai | Résultat (2026-12-19) |
|---|---|---|
| Chromium (moteur de Chrome et Edge) | automatisé, 12 contrôles | **OK** |
| Firefox | script prêt, navigateur absent du conteneur de développement | **non testé** : à lancer sur votre PC (`npx playwright install firefox`) |
| Edge / Chrome sous Windows | magasin de certificats de Windows | **non testé** : l'import manuel (guide ci-dessus) reste à vérifier à la main |
| Internet Explorer | — | non pris en charge : plus de TLS moderne ; utiliser Edge |

## Limites connues

- ECDSA P-256 et `ring` : pas d'échange de clés post-quantique. `aws-lc-rs` pourra être préféré plus tard.
- La CRL est vérifiée à la poignée de main **et** par l'index à chaque requête ; elle est publiée pour les appareils tiers.
- Les clients sans mémoire pour un second certificat (ESP32) devront peut-être épingler l'AC seulement (question MJ-Q1).

---

<a id="english"></a>
## English

All MJQbe connections use TLS. A device on the network can only talk to the hub with a **client certificate** issued by MJQbe's own private CA, created on the hub, offline, with no third party. Code: `crates/mjq-pki`; issues #44 to #49.

- **Hierarchy** (ECDSA P-256): root CA (20 y, key encrypted at rest with a recovery passphrase: PBKDF2-SHA256 600k + AES-256-GCM), intermediate CA (10 y, key 0600), hub certificate (90 days), client certificates (1 y default, 2 y max, key never stored: delivered once in a password-protected PKCS#12), device certificates (home server, Majordome), CRL (14 days, refreshed at 7).
- **Network**: HTTPS only, no plain HTTP anywhere (including loopback). Without a valid client certificate only `/ca.crt`, `/crl.pem` and the one-time `/enroll/<token>` answer; everything else is 403. Valid = known, not revoked, not expired, checked at the handshake and on every request, so revocation also cuts open connections. State-changing requests need `X-MJQ-CSRF`.
- **Automatic renewal**: every 6 h the hub certificate is reissued when under 30 days remain or when its names/IP changed; the TLS config is swapped live, open connections continue, no restart, no internet.
- **First start**: PKI plus a first `admin` client certificate, written to `<data>/premier-demarrage/` (temporary, until the wizard #23/#49 shows them on the TV). Write the recovery passphrase on paper; it is only needed to renew the intermediate CA (every 10 years) or rebuild.
- **Admin**: create (one-time 15-minute enrollment link + .p12 password), list, revoke client/device certificates under `/api/v1/features/certificats`; UI later (#49, after mockup approval).
- **Install in your browser**: download `https://mjqbe.local:8443/ca.crt`, trust it as an authority, import the `.p12` with its password (Firefox: Settings › Privacy & Security › View Certificates; Chrome/Edge: Manage certificates; Safari/macOS: Keychain Access; Android: Install a certificate; iOS: install the profiles then enable trust in Certificate Trust Settings), then open `https://mjqbe.local:8443` and pick your certificate. Lost device: ask the admin to revoke.
- **Home server / Majordome**: device certificates from the same CA; the hub connects with mutual TLS using its own identity; Majordome pins the **CA** (not the hub certificate) so 90-day renewals do not break the link.
