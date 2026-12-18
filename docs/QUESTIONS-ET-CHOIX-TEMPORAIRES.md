# Questions ouvertes et choix temporaires

> Fichier tenu à jour pendant le développement autonome (décembre 2026). Chaque entrée renvoie à l'issue ou à la PR concernée. Jade tranche, puis on supprime l'entrée.

## Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| Q2 | Distribution Linux de votre PC de dev (Debian/Ubuntu, Fedora, Arch) ? | Le README donne les trois ; la CI tourne sur Ubuntu 24.04. |

## Choix temporaires

| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| C1 | PR vers `dev` fusionnées par Claude une fois la CI verte (accord de Jade du 15/12). Jamais vers `main`. | Décision de Jade. | #41 #42 #43 |
| C2 | Fonctionnalités modulaires : trait `Feature` côté Rust + dossier `ui/src/features/<id>/` découvert automatiquement. | Demande de Jade : ajout de fonctionnalités sans toucher au cœur. | #41 |
| C3 | Langue stockée dans `localStorage` pour l'instant. | La base et les réglages utilisateur n'existent pas encore. | #42 |
| C4 | Édition Rust 2024, Tauri 2.13, Svelte 5.61, Vite 8, TypeScript 6. | Versions stables les plus récentes au 14/12/2026. | #41 |
| C5 | `npm run dev` lance Tauri via la CLI npm (pas besoin de `cargo tauri`). | Un seul prérequis de moins pour un non-dev. | #41 |
| C7 | Supervision : seuils en constantes (RAM 75/90 %, CPU 70/90 %, température 70/80 °C, disque 80/90 %) ; route API non protégée tant que #14 et #19 ne sont pas là (serveur pas encore démarré). | Dépendances détenues par d'autres fils. | #21 |
| C8 | Un Log Book par branche dans `logbook/` (skill agile) ; M0 rattrapé après coup. | Demande de Jade (skills). | — |
| C6 | PKI personnelle, certificats client et renouvellement automatique des certificats serveur : traités par un fil séparé (demande de Jade). | Hors périmètre du socle M0. | — |
