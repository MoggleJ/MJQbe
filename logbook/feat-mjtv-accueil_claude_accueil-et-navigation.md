# Log Book : accueil MJTV et navigation

- **Projet** : MJQbe
- **Branche** : `feat/mjtv-accueil` (fusionnée dans `dev` par la PR #50, merge `debf308`)
- **Auteur** : Claude (fil « Build MJTV home screen and navigation »)
- **Créé le** : 2026-12-15 (rédigé a posteriori le 2026-12-18 : le Log Book n'avait pas été créé avant le code)
- **Issues** : #7 (accueil MJTV), #8 (navigation clavier et touche Accueil), fermées le 2026-12-18
- **Objectif** : accueil MJTV conforme à la maquette et navigation sans souris, posés comme modules autonomes via le point d'extension, avec des contrats partagés pour les fils #6, #9, #10, #11.
- **Composants impactés** : `ui/src/lib/nav`, `ui/src/lib/catalog`, `ui/src/lib/appearance`, `ui/src/lib/launcher`, `ui/src/lib/storage`, `ui/src/features/home`, `ui/src/shells/tv/TvShell.svelte`, `crates/mjq-core/src/features/home.rs`, `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`

## Intervention 1 : contrats partagés (commit `56f9b70`)

- **Pourquoi** : le travail est réparti sur plusieurs fils parallèles ; ils ont besoin de types communs avant d'écrire leur code.
- **Travail** : navigation spatiale pure + couche de touches (`keys.ts`), types et filtres du catalogue, logos Simple Icons embarqués, catalogue d'exemple, stores (catalogue/favoris), socle d'apparence, point d'entrée du lanceur.
- **Décisions** : navigation maison sans bibliothèque (léger pour le Pi 4 2 Go) ; favoris et apparence en `localStorage` en attendant les comptes (#12).
- **Tests** : vitest, 34 tests OK (navigation, touches, recherche, favoris, catalogue).
- **Coordination** : la source de catalogue du fil #6 a été alignée sur le contrat UI (`GET /api/v1/catalog` au format `Catalog`).

## Intervention 2 : accueil et câblage (commit `f426b59`)

- **Travail** : fonctionnalité `home` (UI + manifeste Rust), recherche, filtres Toutes/Favoris/catégories, rangée Favoris, grille ou liste, « Pour vous » factice, barre d'actions, écran d'ouverture provisoire, zones `data-nav-section`, câblage dans `TvShell`.
- **Problème rencontré** : le focus sautait vers la barre du bas en descendant depuis une rangée partiellement hors écran. **Solution** : zones `data-nav-section`, voisin cherché d'abord dans la zone courante.
- **Problème rencontré** : texte des cartes « Pour vous » qui débordait. **Solution** : troncature du nom d'app et étiquette non réductible.
- **Tests** : `npm run check` 0 erreur ; `npm test` 34 OK ; `npm run i18n:check` OK ; `cargo test/fmt/clippy` OK ; parcours Playwright au clavier seul sans erreur console ni requête externe ; favori conservé après rechargement. CI GitHub verte (Rust, UI, GitGuardian).

## Points ouverts

Voir la section « Accueil MJTV et navigation » de `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` (H-Q1 à H-Q3, H-C1 à H-C8).
