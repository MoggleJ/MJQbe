# Questions ouvertes et choix temporaires

> Fichier tenu à jour pendant le développement autonome (décembre 2026). Chaque entrée renvoie à l'issue ou à la PR concernée. Jade tranche, puis on supprime l'entrée.

## Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| Q1 | Peut-on fusionner moi-même les PR vers `dev` quand la CI est verte ? | Le workflow Git de Jade ne l'interdit pas pour `dev`, mais je n'ai pas reçu de « fusionne » explicite. En attendant, je n'ai rien fusionné (voir C1). |
| Q2 | Distribution Linux de votre PC de dev (Debian/Ubuntu, Fedora, Arch) ? | Le README donne les trois ; la CI tourne sur Ubuntu 24.04. |

## Choix temporaires

| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| C1 | PR **empilées** (#41 → #42 → #43), toutes avec base `dev`, sans fusion. | Pas d'accord explicite pour fusionner ; les branches dépendent les unes des autres. Les diffs se réduisent à mesure des fusions. | #41 #42 #43 |
| C2 | Fonctionnalités modulaires : trait `Feature` côté Rust + dossier `ui/src/features/<id>/` découvert automatiquement. | Demande de Jade : ajout de fonctionnalités sans toucher au cœur. | #41 |
| C3 | Langue stockée dans `localStorage` pour l'instant. | La base et les réglages utilisateur n'existent pas encore. | #42 |
| C4 | Édition Rust 2024, Tauri 2.13, Svelte 5.61, Vite 8, TypeScript 6. | Versions stables les plus récentes au 14/12/2026. | #41 |
| C5 | `npm run dev` lance Tauri via la CLI npm (pas besoin de `cargo tauri`). | Un seul prérequis de moins pour un non-dev. | #41 |
| C6 | PKI personnelle, certificats client et renouvellement automatique des certificats serveur : traités par un fil séparé (demande de Jade). | Hors périmètre du socle M0. | — |
| C7 | Apparence : réglages dans `localStorage` (clé `mjqbe.appearance`), thèmes définis par `data-theme` sur `<html>`. Tailles de texte 0,9 / 1 / 1,2 / 1,4. Les 10 noms/couleurs de thèmes sont de ma proposition. | Comptes et base pas encore là ; à Jade de valider palettes et noms. Passera par utilisateur avec #6/#12. | #10 |
