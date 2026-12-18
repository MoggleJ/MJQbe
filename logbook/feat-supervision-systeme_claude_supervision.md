# Log Book · feat/supervision-systeme

- **Projet** : MJQbe
- **Branche** : `feat/supervision-systeme` (depuis `dev` 2dafa08)
- **Auteur / agent** : Claude (fil « Build MJQbe foundation (M0) »)
- **Créé le** : 2026-12-18
- **Titre** : supervision système (RAM, CPU, température, disque, services)
- **Issue** : #21 (dépendance déclarée : #19, mode admin, détenu par un autre fil)
- **Exigences** : mode technique / supervision (docs/04-specs-ux.md, docs/02-architecture.md)
- **Objectif** : lire l'état de santé du hub, appliquer des seuils orange/rouge, l'exposer par l'API et l'afficher dans une page « Supervision » réservée à l'admin, sans polling coûteux.
- **Composants potentiellement impactés** : `mjq-hal` (SystemInfo), `mjq-core` (nouvelle fonctionnalité `supervision`), `mjq-api` (une route), `ui/src/features/supervision/`.

## Journal des interventions

### 2026-12-18 · démarrage
- **Objectif** : poser le périmètre avant de coder.
- **Pourquoi** : #19 (admin) et #14 (serveur LAN, sessions) ne sont pas dans `dev`. La page ne peut donc être ni réellement protégée ni servie à l'UI tant que ces issues ne sont pas fusionnées.
- **Décision** : livrer la partie indépendante (sondes HAL, seuils, manifeste `Admin`, route API, composant UI testé avec un faux `fetch`). La protection par session et l'affichage réel viendront avec #14/#19 (noté dans docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md).
- **Fichiers** : ce journal uniquement pour l'instant.
- **Tests** : aucun (pas encore de code).

### 2026-12-18 · développement et tests
- **Objectif** : sondes, seuils, API, page UI.
- **Travail** :
  - `mjq-hal` : `SystemInfo::health()` (RAM `/proc/meminfo`, CPU par delta de `/proc/stat` entre deux relevés, température `/sys/class/thermal`, disque via `df -Pk /`, services via `systemctl is-active`). Mesure absente = `None` ou `Unknown`, jamais d'erreur. Backend `mock` déterministe.
  - `mjq-core` : fonctionnalité `supervision` (permission `Admin`, mode bureau), seuils orange/rouge (RAM 75/90 %, CPU 70/90 %, température 70/80 °C, disque 80/90 %), service `Failed` rouge, `Inactive` orange, `Unknown` neutre. `Core::health()`.
  - `mjq-api` : `GET /api/v1/features/supervision/health`.
  - UI : `ui/src/features/supervision/` (page, textes fr/en, rafraîchissement toutes les 5 s seulement page visible). Variables `--ok/--warn/--crit`.
- **Décisions** : seuils codés en constantes (réglables plus tard par l'admin) ; relevé CPU à la demande, aucun thread en arrière-plan.
- **Fichiers créés** : `crates/mjq-core/src/features/supervision.rs`, `ui/src/features/supervision/*`. **Modifiés** : `mjq-hal/src/{lib,linux/mod,mock/mod}.rs`, `mjq-core/src/{lib,features/mod}.rs`, `mjq-api/src/lib.rs`, `ui/src/app.css`.
- **Tests** : `cargo test --workspace` OK (HAL 9, core 11, API 3 + autres), clippy `-D warnings` OK, `npm run check` OK, `npm test` 19 OK, `npm run i18n:check` OK. Sur ce PC : valeurs du backend linux cohérentes avec `free -k` (total 16 473 128 Kio, disponible 15 913 420 vs 15 913 460) et `df -Pk /` (264 212 084 / 15 370 824 vs 15 370 828 Kio).
- **Problèmes** : `i18n:check` a refusé le texte en dur « °C » : unité déplacée dans `formatTemperature`.
- **Non vérifié** : coût CPU de la page < 2 % (le serveur n'est pas encore démarré, #14) ; rendu visuel réel ; protection admin de la route (#14, #19).

### 2026-12-18 · fusion de `dev` (conflit)
- `dev` avait avancé (PR #50, accueil MJTV, fonctionnalité `home`). Conflit dans `crates/mjq-core/src/features/mod.rs` : les deux branches ajoutaient un module et une ligne d'enregistrement.
- **Résolution** : garder les deux (`home` et `supervision`), ordre alphabétique. Aucune modification de code de l'autre fil.
- **Tests après fusion** : clippy `-D warnings`, `cargo test --workspace`, `npm run check`, `npm test` (39), `i18n:check` : OK.
