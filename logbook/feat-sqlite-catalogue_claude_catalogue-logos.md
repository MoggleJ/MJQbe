# Log Book — feat/sqlite-catalogue

- Projet : MJQbe · Branche : `feat/sqlite-catalogue` · Auteur : claude (fil « base SQLite et catalogue »)
- Créé le 2026-12-15, repris le 2026-12-18 · Issue : #6 (reste : logos embarqués, API catalogue, branchement de la base) · Réf. : `docs/05-modele-donnees.md`
- Objectif : servir le catalogue d'exemple depuis SQLite avec des logos embarqués (hors ligne), au format exact de `ui/src/lib/catalog/types.ts`.
- Composants impactés : `crates/mjq-core` (catalog, db/seed, Core), `crates/mjq-api` (route), `src-tauri` (ouverture de la base).

## Intervention 2026-12-15 (travail abandonné)
- J'avais écrit un socle SQLite complet (migrations par propriétaire, `schema_migrations`). Non poussé.

## Intervention 2026-12-18
- Constat : la PR #53 (`feat/base-sqlite`, fil comptes) a fusionné dans `dev` entre-temps avec le même socle (`db/`, `0001_init.sql`, `user_version`). Mon code faisait doublon : je l'ai écarté et repris depuis `dev` (consigne « suivre les logbooks » : intention de #53 respectée, version suivie par `user_version`, ids du seed conservés).
- Ajouté : `migrations/0002_catalogue_logos.sql` (colonnes `apps.name_en`, `apps.keywords`) ; seed enrichi (icon `brand:|glyph:|text:`, couleurs, noms anglais, mots-clés) ; module `catalog` (lecture, JSON conforme au contrat UI, repli en initiales si logo inconnu) ; `catalog/logos.rs` (tracés Simple Icons CC0 copiés de `ui/src/lib/catalog/logos.ts`) ; `GET /api/v1/catalog` ; `Core` porte maintenant la base (`Core::open`, `data_dir()`), le hub démarre sur une base mémoire si le disque est inaccessible.
- Décision : pas de colonne de position pour les apps (modèle de #53) → ordre d'insertion (`rowid`).
- Ids du seed (`navigateur`, `meteo`, `parametres`) différents de l'échantillon UI (`browser`, `weather`, `settings`) : l'échantillon UI n'est qu'un repli hors API.
- Tests : `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` OK (catalogue complet, logos embarqués, contrat JSON, app désactivée, catégorie supprimée, repli monogramme, premier lancement fichier + relance, route API).
