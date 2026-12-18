# Log Book — feat/base-sqlite

- Projet : MJQbe · Branche : `feat/base-sqlite` · Auteur : claude (fil « comptes, admin, API Majordome »)
- Créé le 2026-12-18 · Issue : #6 (partie Rust : base, migrations, catalogue d'exemple) · Réf. : `docs/05-modele-donnees.md`
- Objectif : base SQLite unique (WAL), migrations versionnées, données d'exemple.
- Composants impactés : `crates/mjq-core` (nouveau module `db`).

## Intervention 2026-12-18
- Pourquoi : socle de #12 (comptes), #19/#20 (admin, journal), #24/#25 (Majordome).
- Décisions : `rusqlite` avec SQLite embarqué (pas de dépendance système) ; version du schéma suivie par `PRAGMA user_version` ; migrations en `.sql` embarquées par `include_str!` ; jeu d'exemple inséré seulement si la table `apps` est vide.
- Hors périmètre ici : logos Simple Icons (côté interface, fil MJTV, PR #50).
- Fichiers créés : `crates/mjq-core/migrations/0001_init.sql`, `src/db/{mod,seed}.rs`. Modifiés : `Cargo.toml`, `crates/mjq-core/Cargo.toml`, `src/lib.rs`.
- Tests : migration neuve, idempotence sur fichier, base trop récente refusée, suppression de catégorie (→ « Sans catégorie »), historique d'usage conservé, dates, seed unique. `cargo fmt`, `clippy -D warnings`, `cargo test -p mjq-core` : OK (11 tests).
