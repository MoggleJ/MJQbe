# Log Book — feat/comptes-locaux

- Projet : MJQbe · Branche : `feat/comptes-locaux` · Auteur : claude · Créé le 2026-12-18
- Issues : #12 (comptes), #20 (journal, partie cœur) · Réf. : `docs/07-securite.md`
- Objectif : comptes locaux (Argon2id), rôles, sessions, PIN avec blocage, journal d'activité.
- Composants : `crates/mjq-core` (`accounts`, `activity`, `clock`).

## Intervention 2026-12-18
- Décisions : voir C11 à C14 dans `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`. Horloge injectable pour tester blocages et expirations.
- Tests : 16 nouveaux tests (création, validation, connexion, expiration TV 30 j / LAN 12 h, blocage PIN 5 essais → 5 min + journal, doublement, réinitialisation admin, dernier admin protégé, données séparées par utilisateur, export CSV sûr, purge 90 jours). `cargo test -p mjq-core` : 27 OK ; clippy `-D warnings` OK.
- Commits : voir `git log` de la branche.

## Fusion de dev (2026-12-18)
- Conflit dans `crates/mjq-core/src/lib.rs` : le fil catalogue (`feat-sqlite-catalogue`) a ajouté `pub mod catalog` ; conservé tel quel avec mes modules `accounts`, `activity`, `clock`. `Cargo.lock` : version de dev puis régénérée avec mes dépendances (argon2, sha2). `cargo test -p mjq-core` : 65 OK.
- Fusion de dev (assistant de premier démarrage) : seul conflit = QUESTIONS-ET-CHOIX-TEMPORAIRES.md (ajouts des deux côtés, gardés).
