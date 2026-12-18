# Log Book — feat/lancement-apps

- **Projet** : MJQbe
- **Branche** : `feat/lancement-apps` (partie de `feat/mjtv-accueil`, elle-même issue de `dev` 2dafa08)
- **Auteur** : Claude (fil « Build app launching and return to Home »)
- **Créé le** : 2026-12-18
- **Tâche / issue** : #9 « feat: lancement des apps web et retour à MJTV » (dépend de #8)
- **Objectif** : ouvrir une app `web` (fenêtre plein écran) ou `web-drm` (Chromium kiosque à la demande), et revenir à MJTV avec la touche Accueil en moins de 2 s, en mesurant la mémoire.
- **Composants impactés** : `mjq-hal` (nouveau trait `ProcessRunner`), `mjq-core` (fonctionnalité `launcher`), `src-tauri` (commandes, fenêtre d'app), `ui/src/lib/launcher`.

## Journal des interventions

### 2026-12-18 — Conception et mise en place

- **Pourquoi** : le contrat du lanceur (`setLauncher`) existe côté UI ; il manque le vrai lanceur et la touche Accueil depuis une app ouverte (la touche arrive dans la fenêtre de l'app, pas dans MJTV).
- **Décisions** :
  - `web` : fenêtre Tauri sans IPC (hors capacité `main`) ; un script injecté capte Accueil/F1/BrowserHome et navigue vers `mjqbe-home://home`, intercepté par `on_navigation` (pas de plugin de raccourci global, qui ne marche pas sous Wayland/Cage).
  - `web-drm` : Chromium `--kiosk` avec une mini-extension embarquée (écrite au lancement dans le profil) qui ferme la fenêtre sur Accueil ; sans Chromium, erreur claire `chromium-missing`.
  - Processus via `mjq-hal` (`ProcessRunner`, backend `mock` pour les tests) : jamais de `std::process` direct dans une fonctionnalité.
  - Mémoire : somme des RSS du groupe de processus (`/proc/<pid>/stat` + `status`).
- **Fichiers créés** : `crates/mjq-core/src/features/launcher/{mod,chromium,session}.rs` et `extension/{manifest.json,content.js,background.js}` ; `src-tauri/src/launch.rs` ; `ui/src/lib/launcher/{tauri.ts,notice.svelte.ts,LaunchNotice.svelte,tauri.test.ts}`.
- **Fichiers modifiés** : `mjq-hal` (trait `ProcessRunner`, backends linux et mock), `features/mod.rs`, `src-tauri/{Cargo.toml,src/lib.rs}`, `ui/{App.svelte,main.ts,locales/*.json,package.json}`, `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`.
- **Tests** : `cargo test --workspace` (mjq-hal 7, mjq-core 12 dont 6 du lanceur, dont un vrai processus `sleep`) ; `cargo clippy -D warnings` ; `npm run check`, `npm test` (38), `npm run i18n:check` : tous verts.
- **Essai réel de l'extension** (Chromium de Playwright sous Xvfb, `--kiosk` + extension) : F1 ferme la fenêtre et le navigateur en 55 ms.
- **Mémoire mesurée** (Chromium kiosque sur une page vide, x86, Xvfb, 11 processus) : RSS cumulé 1 250 Mio (surestimé), **PSS ≈ 430 Mio** ; groupe entièrement arrêté ~1,1 s après SIGTERM. À refaire sur le Pi 4.
- **Non vérifié** : la fenêtre Tauri `web` n'a pas pu être lancée ici (pas d'écran avec WebKitGTK) ; compilation et clippy passent, test manuel à faire sur le PC de Jade.
- **Problèmes** : `process_group(0)` + `kill -- -PGID` pour éviter `unsafe` (interdit par le workspace).

### 2026-12-18 — Fusion de `dev` dans la branche (demande de Jade)

- **Pourquoi** : `dev` a avancé (accueil, base SQLite #53, apparence #54, fonctionnalités Majordome) pendant le développement de #9.
- **Conflits** (lus avec les Log Books `feat-base-sqlite` et `feat-mjtv-accueil`) :
  - `crates/mjq-core/Cargo.toml` : #53 ajoute `rusqlite`, #9 ajoute `thiserror` : les deux dépendances sont gardées.
  - `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` : sections ajoutées en fin de fichier par #9 et par le fil Majordome : les deux sont gardées, sans rien supprimer.
- **Méthode** : `git merge origin/dev` (pas de réécriture d'historique, branche déjà poussée).
- **Vérification après fusion** : clippy -D warnings OK ; Rust 2+19+7 tests OK ; svelte-check 0 erreur ; vitest 43 OK ; i18n OK.

### 2026-12-18 — Deuxième fusion de `dev` (menu MJTV #55, supervision #56)

- **Conflits** (lus avec les Log Books `feat-supervision-systeme` et `feat-mjtv-menu-statut`) :
  - `mjq-hal` (`lib.rs`, `linux/mod.rs`, `mock/mod.rs`) : la supervision ajoute `HealthReading`, `DiskUsage`, `ServiceStatus` et `LinuxSystem::new()` ; #9 ajoute `ProcessRunner`/`LinuxProcesses`/`MockProcesses`. Les deux jeux de types sont gardés, imports réunis, `Hal::new` utilise `LinuxSystem::new()` et les processus de #9.
  - `features/mod.rs` : `Supervision` et `Launcher` enregistrés tous les deux.
  - `ui/locales/{fr,en}.json` : repris de `dev` (menu, statut, astuces) puis clé `launcher.error` ré-ajoutée.
  - `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` : les deux sections gardées.
- **Vérification** : clippy -D warnings OK ; Rust 3+26+12 tests OK ; svelte-check 0 erreur ; vitest 55 OK ; i18n OK.
