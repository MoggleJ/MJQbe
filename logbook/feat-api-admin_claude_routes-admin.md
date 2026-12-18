# Log Book — feat/api-admin

- Projet : MJQbe · Branche : `feat/api-admin` (empilée sur `feat/comptes-locaux`, PR #58) · Auteur : claude · 2026-12-18
- Issues : #19 (admin), #20 (journal, routes), #12 (connexion) · Réf. : `docs/06`, `docs/07`
- Composants : `mjq-core::catalog` (nouveau), `mjq-api` (`state`, `auth`, `admin`, tests d'intégration).
- Décisions : CA6 à CA9 (`docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`). Middleware d'accès pour les routes admin.
- Tests : 9 tests d'intégration (setup unique, 401, 403 sur toutes les routes admin pour un non-admin, réauth admin, CSRF, app visible aux seuls autorisés sans redémarrage, blocage PIN visible au journal + CSV, dernier admin, profils sans secret) + 6 tests catalogue. `cargo test -p mjq-api -p mjq-core` OK, clippy `-D warnings` OK.

## Conflit de fusion avec dev (2026-12-18) — suit les Log Books
- Le fil supervision (#21) avait ajouté `GET /api/v1/features/supervision/health` dans `mjq-api/src/lib.rs` avec un TODO « réserver à la session admin (#14, #19) ». Résolution : conservée telle quelle (même chemin, même réponse), déplacée derrière la barrière admin dans `admin.rs` ; son test unitaire (non authentifié) est remplacé par `supervision_health_is_admin_only` (401 / 403 / 200).
- Branche reconstruite sous le nom `feat/admin-routes-api` (la première version `feat/routes-admin` contenait une copie périmée de fichiers de dev et reste sur le dépôt sans PR).
