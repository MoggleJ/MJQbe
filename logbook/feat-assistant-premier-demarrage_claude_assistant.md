# Log Book — feat/assistant-premier-demarrage

- **Projet** : MJQbe
- **Branche** : `feat/assistant-premier-demarrage`, empilée sur `feat/telecommande-ir` (PR #57) ; auteur : Claude (fil « Build IR remote module and wizard »)
- **Créé le** : 2026-12-18 · **Issue** : #23 · **Dépendances** : #22 (fait dans #57), #12 (comptes, absent), #10 (apparence, fusionné)
- **Objectif** : assistant en 8 étapes à la télécommande (langue, réseau, télécommande, serveur, Majordome, compte admin, thème, terminé), affiché au premier lancement, relançable.
- **Composants** : `ui/src/shells/wizard/`, `ui/src/App.svelte`, `ui/src/lib/wizard.ts`, page `remote`.

## Journal

### 2026-12-18 · assistant
- **Fait** : coque `Wizard` (barre d'étapes à gauche, Retour/Suivant en bas, Retour télécommande = étape précédente), `App.svelte` choisit assistant ou MJTV selon `GET /api/v1/wizard` (cœur injoignable : MJTV, jamais bloqué), `wizard_done` enregistré par `POST /api/v1/wizard`, bouton de relance dans la page Télécommande.
- **Étapes réelles** : langue, réseau (`/api/v1/network`), télécommande (`RemoteSetup`), thème (les 10 thèmes de #10). **Étapes d'information, passables** : serveur (aucun backend avant M5), Majordome (question Oui/Non, puis « Un autre assistant vocal ? » = v2 ; pas d'association avant M5), compte administrateur (pas de comptes avant #12).
- **Pas d'étape TV/PS4** (hors périmètre), vérifié par un test.
- **Tests** : vitest 47 OK, svelte-check, i18n:check OK. Bout en bout Playwright (API mock `MJQ_MOCK_REMOTE=inconnue` + Vite) : parcours des 8 étapes, apprentissage complet de 7 touches au clavier simulé, thème Océan conservé après rechargement, `wizard_done` écrit, aucune erreur console.
- **Non vérifié** : pilotage de l'assistant avec une vraie télécommande IR ; le critère « relance par l'admin » est sans contrôle de rôle tant que #12/#19 manquent.

### 2026-12-18 · fusion de `feat/telecommande-ir` (qui contient `dev` avec #55)
- Fusion automatique, sans conflit. Tests après fusion : clippy, `cargo test --workspace`, svelte-check, vitest, `i18n:check` OK.

### 2026-12-18 · fusion de `dev` après la fusion de #57
- Conflit seulement dans `ui/src/App.svelte` : `feat/lancement-apps` (logbook `feat-lancement-apps_*`) ajoute `<LaunchNotice />` à côté de `<TvShell />`, et moi le choix assistant/MJTV. **Résolution** : garder les deux, `<LaunchNotice />` reste affiché dans tous les cas.
- Tests après fusion : voir plus bas.
- Tests : clippy, cargo test --workspace, svelte-check, vitest (58), i18n:check OK.
