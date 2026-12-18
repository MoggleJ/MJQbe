# Log Book — feat/api-admin

- Projet : MJQbe · Branche : `feat/api-admin` (empilée sur `feat/comptes-locaux`, PR #58) · Auteur : claude · 2026-12-18
- Issues : #19 (admin), #20 (journal, routes), #12 (connexion) · Réf. : `docs/06`, `docs/07`
- Composants : `mjq-core::catalog` (nouveau), `mjq-api` (`state`, `auth`, `admin`, tests d'intégration).
- Décisions : CA6 à CA9 (`docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`). Middleware d'accès pour les routes admin.
- Tests : 9 tests d'intégration (setup unique, 401, 403 sur toutes les routes admin pour un non-admin, réauth admin, CSRF, app visible aux seuls autorisés sans redémarrage, blocage PIN visible au journal + CSV, dernier admin, profils sans secret) + 6 tests catalogue. `cargo test -p mjq-api -p mjq-core` OK, clippy `-D warnings` OK.
