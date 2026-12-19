# Log Book — feat/majordome-api

- Projet : MJQbe · Branche : `feat/majordome-api` (empilée sur `feat/api-admin`) · Auteur : claude · 2026-12-18
- Issues : #24 (association, partie code/jeton), #25 (API + simulateur) · Réf. : `docs/06-api-majordome.md`
- Composants : `mjq-core::{majordome,control}`, `mjq-api::majordome`, `tests/majordome.rs` (simulateur).
- Décisions : CA10 à CA13, Q4.
- Tests : 7 tests cœur + 7 tests d'intégration (simulateur : association, ouverture de YouTube, pause/lecture/accueil, état ; liste fermée 403/404 ; jeton révoqué 401 ; 5 mauvais codes annulent ; 11e requête/s 429 ; indicateur masqué sans erreur au journal ; journal source `majordome`). `cargo test -p mjq-core -p mjq-api` et clippy `-D warnings` OK.

## Fusion de dev et de la branche admin (2026-12-18)
- Conflits dans `mjq-core/src/lib.rs` (modules `majordome` et `store` : les deux gardés), `mjq-api/src/lib.rs` et `state.rs` (version de la branche admin reprise, puis ajout du Majordome : `Hub::with_control`, champs `majordome`, `control`, `cert_sha256`). `control.rs` utilise `catalog_admin::App` (renommage du module d'admin pour éviter la collision avec le module `catalog` du fil catalogue). Tests : 78 + 5 + 10 + 7 OK.

## Fusion de dev, 2e passe (2026-12-19)
- Dev contient maintenant mes comptes et mes routes admin, la PKI/TLS (`lan.rs`) et l'état PS4. Seul conflit réel : `QUESTIONS-ET-CHOIX-TEMPORAIRES.md` (ajouts des deux côtés, gardés). Tests : 84 + 11 + 7 + 7 OK.
- Suite pour le fil PKI/TLS (voir Q5 dans le fichier des questions) : renseigner `Hub::set_cert_sha256` avec l'empreinte du certificat du hub, et remplacer `StaticDirectory` par les vrais comptes admin.
