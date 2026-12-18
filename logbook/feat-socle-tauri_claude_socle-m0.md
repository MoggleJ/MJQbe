# Log Book · M0 Socle (rattrapage)

> Écrit après coup (18/12/2026) : la règle du Log Book est arrivée après la fusion de M0. Les hashes sont ceux de `dev`.

- **Projet** : MJQbe · **Auteur** : Claude (fil « Build MJQbe foundation (M0) »)
- **Branches** : `feat/socle-tauri` (PR #41, issue #3), `feat/i18n-fr-en` (PR #42, issue #4), `test/ci-github-actions` (PR #43, issue #5)
- **Fusions dans `dev`** : 529a984 (#41), ee4734d (#42), 2dafa08 (#43). Commits : 2d55d38, 0a00ed4, 64167bc, cfc4a35.
- **Objectif** : socle Tauri 2 (Rust + Svelte 5), i18n FR/EN, CI.

## Interventions

### 2026-12-14 · #3 socle
- Workspace Cargo (`src-tauri`, `mjq-core`, `mjq-api`, `mjq-hal`), UI Vite + Svelte 5 + TypeScript dans `ui/`.
- **Décision (demande de Jade)** : fonctionnalités modulaires. Trait `Feature` + `FeatureRegistry` côté Rust, dossiers `ui/src/features/<id>/` découverts par `import.meta.glob`, pages en chargement paresseux. Guide : `docs/ajouter-une-fonctionnalite.md`.
- **Décision** : `npm run dev` passe par la CLI Tauri npm ; édition Rust 2024 ; profil release léger.
- **Tests** : clippy `-D warnings`, `cargo test` (12), `svelte-check`, vitest. Fenêtre lancée sous Xvfb, capture d'écran OK, `strace` : aucune connexion réseau au démarrage.
- **Problème** : clippy `trim_split_whitespace` dans le backend linux, corrigé.

### 2026-12-14 · #4 i18n
- `ui/locales/{fr,en}.json` + `locales/` par fonctionnalité (`features.<id>.*`), langue en `localStorage` (provisoire), `npm run i18n:check` (clés, titres de menu, clés inconnues, textes en dur).
- **Tests** : vitest 14 OK.

### 2026-12-14 · #5 CI
- `.github/workflows/ci.yml` : job Rust (fmt, clippy, test) et job UI (svelte-check, vitest, i18n) sur PR vers `dev`. Premier run vert sur la PR #43.
- Choix : PR empilées, fusionnées dans l'ordre 41, 42, 43 après accord de Jade (15/12).
