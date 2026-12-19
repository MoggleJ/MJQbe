# Log Book · feat/sauvegarde-restauration-base

- **Projet** : MJQbe · **Branche** : `feat/sauvegarde-restauration-base` (depuis `dev`)
- **Auteur / agent** : Claude (fil « Build MJQbe foundation (M0) ») · **Créé le** : 2026-12-18
- **Issue** : #34 (dépendances déclarées #19 admin et #31 paquet .deb : non fusionnées) · **Objectif** : sauvegarde et restauration de la base SQLite, sans perte (utilisateurs, catégories, apps, réglages).
- **Composants** : `mjq-core/src/db/` (nouveau `backup.rs`), `Cargo.toml` (feature `backup` de rusqlite).

## Journal

### 2026-12-18 · cadrage
- **Décision** : livrer la partie indépendante (fonctions `Db::backup_to` / `Db::restore_from`, validées par tests). Le bouton « Exporter / Importer » de l'admin (#19) et l'essai sur un Pi propre (#31) restent à faire : notés dans les questions. Sauvegarde par `VACUUM INTO` (copie cohérente même en mode WAL), restauration par l'API de sauvegarde de SQLite après contrôle du fichier (intégrité, schéma pas plus récent que MJQbe, tables MJQbe présentes).

### 2026-12-19 · développement et tests
- **Travail** : `crates/mjq-core/src/db/backup.rs` : `Db::backup_to` (VACUUM INTO, refuse d'écraser un fichier existant) et `Db::restore_from` (contrôle : fichier SQLite lisible, `PRAGMA integrity_check`, schéma pas plus récent que MJQbe, tables MJQbe présentes ; puis API de sauvegarde SQLite sur la base en service ; migration si la sauvegarde est plus ancienne). Erreurs `InvalidBackup` et `BackupExists`. Feature `backup` de rusqlite activée.
- **Tests (7)** : sauvegarde puis restauration sur une base propre donne un contenu identique (toutes les tables : utilisateurs, catégories, apps, réglages) ; restauration qui annule des suppressions faites après la sauvegarde ; refus d'écraser ; fichier quelconque refusé sans toucher à la base ; base SQLite étrangère refusée ; schéma plus récent refusé ; schéma plus ancien migré. Un `.ok()` qui masquait d'éventuelles erreurs d'insertion dans le jeu d'essai a été retiré (tout passe sans).
- **Résultats** : clippy `-D warnings` OK, `cargo test --workspace` 97 OK.
- **Non fait / dépend d'autres issues** : écran admin Exporter/Importer (#19), essai sur un Pi propre (#31). Pas de route API (la protection admin n'existe pas encore : exposer une restauration sans session admin serait dangereux).

### 2026-12-19 · fusion de `dev` (conflits)
- `dev` a reçu les PR #63 (comptes), #64 (routes admin), #65 (routes Majordome). Logbooks lus : `feat-comptes-locaux`, `feat-api-admin`, `feat-majordome-api`.
- **Conflits** : `Cargo.toml` (dépendances `argon2`, `sha2`, feature axum `query` de `dev` ; ma feature rusqlite `backup`) et `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` (sections en fin de fichier).
- **Résolution** : `Cargo.toml` : lignes de `dev` conservées, feature `backup` ajoutée à la ligne rusqlite. Questions : toutes les sections gardées. Code non touché.
- **Tests** : clippy `-D warnings` et `cargo test --workspace` (160) OK. Point d'attention : #19 (admin) existe maintenant dans `dev` ; la route d'export/import pourra être ajoutée dans une PR suivante, derrière la session admin.
