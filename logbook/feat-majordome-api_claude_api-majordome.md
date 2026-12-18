# Log Book — feat/majordome-api

- Projet : MJQbe · Branche : `feat/majordome-api` (empilée sur `feat/api-admin`) · Auteur : claude · 2026-12-18
- Issues : #24 (association, partie code/jeton), #25 (API + simulateur) · Réf. : `docs/06-api-majordome.md`
- Composants : `mjq-core::{majordome,control}`, `mjq-api::majordome`, `tests/majordome.rs` (simulateur).
- Décisions : CA10 à CA13, Q4.
- Tests : 7 tests cœur + 7 tests d'intégration (simulateur : association, ouverture de YouTube, pause/lecture/accueil, état ; liste fermée 403/404 ; jeton révoqué 401 ; 5 mauvais codes annulent ; 11e requête/s 429 ; indicateur masqué sans erreur au journal ; journal source `majordome`). `cargo test -p mjq-core -p mjq-api` et clippy `-D warnings` OK.
