# Log Book · feat/pki-tls-mutuel

- **Projet** : MJQbe
- **Branche** : `feat/pki-tls-mutuel` (depuis `dev` 2dafa08, fusionnée avec `dev` 2b7b160)
- **Auteur / agent** : Claude (fil « Add secure connections and personal PKI »)
- **Créé le** : 2026-12-15
- **Titre** : PKI personnelle, TLS partout et TLS mutuel
- **Issues** : #44 (conception), #45 (PKI), #46 (TLS mutuel), #47 (admin), #48 (serveur et Majordome, partie hub), #49 (écran, non fait)
- **Objectif** : toutes les connexions en TLS, certificats clients (PKCS#12) émis par une AC personnelle, révocation, renouvellement automatique du certificat du hub, sans internet.
- **Composants impactés** : nouvelle crate `mjq-pki`, `mjq-api` (`lan.rs`), `mjq-core` (fonctionnalité `certificats`), `src-tauri` (démarrage HTTPS).

## Journal des interventions

### 2026-12-15 · conception et code
- **Travail** : issues #44 à #49 ; crate `mjq-pki` (AC racine/intermédiaire, hub 90 jours renouvelé à 30, clients PKCS#12 AES-256, CRL, enrôlement unique 15 min, garde mTLS + CSRF, routes admin) ; écoute HTTPS seule dans `mjq-api::lan` ; câblée dans Tauri.
- **Décisions** : voir `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` (P-C1 à P-C9, P-Q1 à P-Q4).
- **Tests** : 11 unitaires + 5 de bout en bout (vrai serveur HTTPS, clients rustls) : sans certificat 403, certificat étranger refusé, révocation coupe une connexion ouverte, HTTP en clair jamais servi, renouvellement à chaud sans coupure, TLS mutuel vers un faux serveur maison ; 1 test de démarrage hors ligne dans `mjq-api`.

### 2026-12-18 · fusion de `dev` (conflits)
- `dev` avait avancé (fonctionnalités `home` et `supervision`, base SQLite, thèmes). Conflits : `crates/mjq-core/src/features/mod.rs` et `Cargo.lock`.
- **Résolution** (selon les logbooks de `feat/supervision-systeme` et `feat/mjtv-accueil`) : garder les trois fonctionnalités (`certificats`, `home`, `supervision`) par ordre alphabétique, aucune modification de leur code ; `Cargo.lock` repris de `dev` puis régénéré par `cargo build`.
- **Tests après fusion** : `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` : OK.
- **Non fait** : écran UI des certificats (#49, maquette à valider d'abord), liaison réelle du serveur maison (#26), association Majordome (#24), comptes (#12).

### 2026-12-18 · seconde fusion de `dev` (conflits)
- `dev` avait encore avancé (lancement des apps #9, catalogue SQLite). Conflits : `Cargo.lock` et `src-tauri/src/lib.rs`.
- **Résolution** (logbooks `feat-lancement-apps`, `feat-sqlite-catalogue`) : garder `Core::open` avec repli sur une base en mémoire (dev), puis envelopper le cœur dans un `Arc` partagé avec le serveur HTTPS. Les commandes Tauri de `launch.rs` passent de `State<Core>` à `State<Arc<Core>>`, sans autre changement de logique. `Cargo.lock` repris de `dev` puis régénéré.
- **Tests après fusion** : fmt, clippy `-D warnings`, `cargo test --workspace` : OK.

### 2026-12-18 · troisième fusion de `dev` (conflits)
- `dev` avait reçu la télécommande IR (#57) : `serve_local_api` (HTTP 127.0.0.1 provisoire), `Arc<Core>` déjà en place. Conflits : `Cargo.lock`, `mjq-api/Cargo.toml`, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`.
- **Résolution** (logbook `feat-telecommande-ir`) : reprendre `lib.rs` et `launch.rs` de `dev`, y ajouter `start_lan` (HTTPS mutuel) à côté de `serve_local_api`. Dépendances : union des deux côtés. **Point d'attention** : l'API HTTP en clair sur 127.0.0.1 contredit « HTTPS seulement » ; je la garde (la fenêtre en dépend) et je l'ai notée comme exception P-C10.
- **Tests** : fmt, clippy `-D warnings`, `cargo test --workspace` : OK.

### 2026-12-18 · fusions de `dev` (assistant, PS4)
- Conflits uniquement dans `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` : sections de chaque fil conservées (assistant R-C7 à R-C9 replacées sous R-C6 ; PS4, puis PKI). Aucun code des autres fils modifié.
