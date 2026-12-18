# Log Book — feat/telecommande-ir

- **Projet** : MJQbe
- **Branche** : `feat/telecommande-ir` (depuis `dev`, M0 fusionné)
- **Auteur** : Claude (fil « Build IR remote module and wizard »)
- **Créé le** : 2026-12-15
- **Issues** : #22 (télécommande IR), #23 (assistant de premier démarrage)
- **Objectif** : lecture IR par `ir-keytable` (noyau), détection de marque dès la première touche, apprentissage touche par touche, recalibrage depuis Paramètres, HAL mock au clavier, puis assistant en 8 étapes.
- **Composants touchés** : `mjq-hal` (ir, network), `mjq-core` (store, features/remote), `mjq-api` (routes + CORS local), `src-tauri` (démarrage de l'API locale), `ui/` (fonctionnalité `remote`, coque assistant).

## Journal

### 2026-12-15 — Couche matériel et cœur
- **Pourquoi** : le noyau décode l'IR et fait de la télécommande un clavier ; le cœur ne lit les codes bruts que pendant le réglage.
- **Fait** : trait `IrInput` (capture, chargement de keymap, keymaps système), backends `mock` (clavier) et `linux` (`ir-keytable -t`, `-w`), traits `NetworkInfo` ; table de 4 marques intégrée ; machine d'états `Session` ; `RemoteService` (fil de lecture, abandon si l'UI ne répond plus, rétablissement de la keymap) ; `Store` JSON provisoire.
- **Décisions** : touches d'alimentation retirées de toute keymap (hors périmètre, et `KEY_POWER` éteindrait le hub) ; OK/Retour/Accueil normalisés en Entrée/Échap/`KEY_HOMEPAGE`.
- **Tests** : `cargo test -p mjq-hal -p mjq-core -p mjq-api` OK ; clippy `-D warnings` OK sur tout le workspace.
- **Problèmes** : le fil a été interrompu (limite d'usage) ; travail repris le 2026-12-18 sur ordre de Jade.

### 2026-12-18 — Interface de réglage de la télécommande (#22)
- **Fait** : client d'API (`ui/src/lib/api`), composant `RemoteSetup` (écoute, profil proposé, apprentissage, récapitulatif, erreurs), fonctionnalité `remote` dans le menu, navigation provisoire aux flèches, route `/api/v1/network`, exemple `cargo run -p mjq-api --example serve`.
- **Tests** : vitest 16 OK, svelte-check 0 erreur, `npm run i18n:check` OK. Vérification bout en bout avec Playwright (API mock + Vite) : première touche → « Samsung reconnue » → OK → keymap `ir/mjqbe.toml` écrite, aucune erreur console.
- **Non vérifié** : `MJQ_HAL=linux` avec un vrai récepteur (voir Q3, Q4).

### 2026-12-18 · fusion de `dev` (conflits) — lus dans les Log Books des autres branches
- `dev` avait reçu #53 (SQLite), #54 (apparence), #56 (supervision), voir `logbook/feat-base-sqlite_*`, `feat-supervision-systeme_*`, `feat-apparence-themes_*`.
- **`mjq-hal`** : la supervision (#56) a étendu `SystemInfo` (`health()`, `LinuxSystem::new()`, état CPU) dans `linux/mod.rs` et `mock/mod.rs`, que j'avais déplacés en `system.rs`. Résolution : le code de supervision est repris tel quel dans `linux/system.rs` et `mock/system.rs` ; mes `mod.rs` ne font que déclarer les modules ; `Hal::new` appelle `LinuxSystem::new()`.
- **`mjq-core`** : `features/mod.rs`, garder `home`, `remote`, `supervision` ; `Cargo.toml` : `rusqlite` (#53) et `serde_json` (le mien).
- **`mjq-api`** : les deux jeux de routes sont conservés (`supervision/health` et `remote/*`), le CORS s'applique à tout ; test de supervision conservé via `test_core`.
- **Doc** : mes choix renumérotés `R-C1` à `R-C6` et `R-Q1`, `R-Q2` pour ne pas entrer en collision avec les `C7`, `C8` des autres.
- **Cargo.lock** : version de `dev`, régénérée par cargo.
- **Tests après fusion** : `cargo clippy --workspace -D warnings`, `cargo test --workspace` (hal 17, core 34, api 5), `npm run check`, `npm test` (45), `i18n:check` : OK.

### 2026-12-18 · fusion de `dev` (#55, menu latéral) — conflit
- Lu : `logbook/feat-mjtv-menu-statut_*` (ajoute la clé `menu` aux textes communs). Conflit seulement dans `ui/locales/fr.json` et `en.json` (chacun ajoute une clé de premier niveau).
- **Résolution** : reprendre le fichier de `dev` et y rajouter ma clé `remote`, sans rien retirer. Code non touché.
- **Tests après fusion** : svelte-check, vitest (52), `i18n:check` OK.

### 2026-12-18 · fusion de `dev` (#60, lancement des apps) — conflits
- Lu : `logbook/feat-lancement-apps_*` (trait `ProcessRunner` dans `mjq-hal`, fonctionnalité `launcher`, `src-tauri/src/launch.rs`).
- **`mjq-hal`** : `Hal` garde mes champs `ir` et `network` et gagne `processes` ; `Hal::custom` prend aussi un `ProcessRunner`. Le code de #56 et #60 (sondes, `LinuxProcesses`, `MockProcesses`) est repris tel quel dans `linux/system.rs` et `mock/system.rs`, `mod.rs` ré-exporte.
- **`mjq-core`** et **`src-tauri`** : garder `launcher` et `remote` ; `mod launch;` conservé.
- **Point d'attention** : j'enregistre `Arc<Core>` dans Tauri (le serveur d'API en a besoin) alors que `launch.rs` lisait `State<Core>` : cela compilait mais aurait paniqué au lancement. `launch.rs` lit maintenant `State<Arc<Core>>` (seule modification de leur fichier, 3 lignes).
- Locales : fichier de `dev` + ma clé `remote`. `Cargo.lock` : version de `dev`.
- **Tests après fusion** : clippy `-D warnings`, `cargo test --workspace` (hal 20, core 41, api 5), svelte-check, vitest (56), `i18n:check` OK. Application Tauri non lancée ici (pas d'écran).

### 2026-12-18 · fusion de `dev` (#61 catalogue SQLite) — conflits
- Lu : `logbook/feat-sqlite-catalogue_*` et `feat-base-sqlite_*` (`Core` possède maintenant `Db`, `Core::open(hal, path)`, `data_dir()`, route `/api/v1/catalog`).
- **`mjq-core`** : `Core` = `hal`, `features`, `db` (eux) + `store` et `remote` (moi). Un seul `data_dir()` (le leur) ; ma copie dans `store.rs` est supprimée. `Core::open` place réglages et télécommande dans le dossier de la base. `Core::new` reste en mémoire pour le catalogue, avec `with_data_dir` pour mes tests.
- **`mjq-api`** : routes `catalog` et `remote/wizard/network` conservées ensemble. **`src-tauri`** : leur ouverture de base avec repli en mémoire, enveloppée dans `Arc` (nécessaire au serveur d'API et à `launch.rs`).
- Doc : mes lignes `R-C1…R-C6` et leur `CAT-C1`, rien retiré ; `R-C1` précise que mes réglages restent hors de la base.
- **Tests après fusion** : clippy `-D warnings`, `cargo test --workspace` (hal 20, core 49, api 6), svelte-check, vitest (56), `i18n:check` OK.
