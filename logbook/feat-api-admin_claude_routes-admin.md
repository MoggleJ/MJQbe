# Log Book — feat/api-admin

- Projet : MJQbe · Branche : `feat/api-admin` (empilée sur `feat/comptes-locaux`, PR #58) · Auteur : claude · 2026-12-18
- Issues : #19 (admin), #20 (journal, routes), #12 (connexion) · Réf. : `docs/06`, `docs/07`
- Composants : `mjq-core::catalog` (nouveau), `mjq-api` (`state`, `auth`, `admin`, tests d'intégration).
- Décisions : CA6 à CA9 (`docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`). Middleware d'accès pour les routes admin.
- Tests : 9 tests d'intégration (setup unique, 401, 403 sur toutes les routes admin pour un non-admin, réauth admin, CSRF, app visible aux seuls autorisés sans redémarrage, blocage PIN visible au journal + CSV, dernier admin, profils sans secret) + 6 tests catalogue. `cargo test -p mjq-api -p mjq-core` OK, clippy `-D warnings` OK.

## Conflit de fusion avec dev (2026-12-18) — suit les Log Books
- Le fil supervision (#21) avait ajouté `GET /api/v1/features/supervision/health` dans `mjq-api/src/lib.rs` avec un TODO « réserver à la session admin (#14, #19) ». Résolution : conservée telle quelle (même chemin, même réponse), déplacée derrière la barrière admin dans `admin.rs` ; son test unitaire (non authentifié) est remplacé par `supervision_health_is_admin_only` (401 / 403 / 200).
- Branche reconstruite sous le nom `feat/admin-routes-api` (la première version `feat/routes-admin` contenait une copie périmée de fichiers de dev et reste sur le dépôt sans PR).

## Fusion de dev (2026-12-18) — conflits résolus d'après les Log Books
- Fil catalogue (`feat-sqlite-catalogue`) : dev contient maintenant `mjq-core/src/catalog/` (lecture pour l'interface, `GET /api/v1/catalog`, logos) et `Core` porte la base. Mon module d'administration du catalogue est renommé `catalog_admin` (type `CatalogAdmin`) pour ne pas entrer en collision ; sa lecture reste dans `catalog`.
- `Core` garde sa base dans un `Arc<Db>` (`Core::db_handle()`) : les services comptes/admin partagent la même base que le catalogue (plus de base séparée dans `Hub`). `Hub::new(core, clock, secure)`.
- `mjq-api/src/lib.rs` : routes de dev (télécommande, réseau, assistant, catalogue) conservées telles quelles ; leurs gestionnaires lisent le cœur via `hub.core`. CORS : ajout de PUT/DELETE, de l'en-tête `x-mjq-csrf` et des identifiants (cookie de session) pour l'origine locale. La santé de supervision n'est plus publique (TODO du fil supervision résolu).
- `cargo test -p mjq-api -p mjq-core` : OK (71 + 5 + 10).

## Fusion de dev, 2e passe (2026-12-19)
- Dev a reçu la PKI/TLS (`mjq-api/src/lan.rs`, `mjq-pki`) et l'état PS4 (`GET /api/v1/devices`). Résolution : route `/devices` conservée (son gestionnaire lit le cœur via `hub.core`) ; `Cargo.toml` de `mjq-api` : fusion des deux jeux de dépendances ; `Cargo.lock` de dev puis régénéré.
- Point d'attention (fil PKI/TLS) : `lan::start` appelle `crate::router(core)` ; j'ai donc ajouté `Core::service` et `mjq_api::shared_hub(&core)` pour que l'écoute locale et l'écoute LAN partagent **un seul** Hub (sessions, réauth admin, code d'association Majordome). Test `local_and_lan_routers_share_one_hub`.
