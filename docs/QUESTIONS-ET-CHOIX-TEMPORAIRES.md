# Questions ouvertes et choix temporaires

> Fichier tenu à jour pendant le développement autonome (décembre 2026). Chaque entrée renvoie à l'issue ou à la PR concernée. Jade tranche, puis on supprime l'entrée.

## Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| Q1 | Peut-on fusionner moi-même les PR vers `dev` quand la CI est verte ? | Le workflow Git de Jade ne l'interdit pas pour `dev`, mais je n'ai pas reçu de « fusionne » explicite. En attendant, je n'ai rien fusionné (voir C1). |
| Q2 | Distribution Linux de votre PC de dev (Debian/Ubuntu, Fedora, Arch) ? | Le README donne les trois ; la CI tourne sur Ubuntu 24.04. |
| Q3 | Les codes de la table de marques intégrée (Samsung, LG, Sony, Philips) sont-ils bons sur vos vraies télécommandes ? | Écrits d'après les codes NEC/RC-6/SIRC usuels, non testés sur du matériel. Marque non reconnue = apprentissage touche par touche, donc rien de bloquant. Voir `crates/mjq-core/src/features/remote/brands.rs`. | 
| Q4 | Quelle télécommande utiliserez-vous (marque, modèle) et quel récepteur sur le PC de dev ? | Pour valider `MJQ_HAL=linux` avec `ir-keytable` sur du vrai matériel. |

## Choix temporaires

| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| C1 | PR **empilées** (#41 → #42 → #43), toutes avec base `dev`, sans fusion. | Pas d'accord explicite pour fusionner ; les branches dépendent les unes des autres. Les diffs se réduisent à mesure des fusions. | #41 #42 #43 |
| C2 | Fonctionnalités modulaires : trait `Feature` côté Rust + dossier `ui/src/features/<id>/` découvert automatiquement. | Demande de Jade : ajout de fonctionnalités sans toucher au cœur. | #41 |
| C3 | Langue stockée dans `localStorage` pour l'instant. | La base et les réglages utilisateur n'existent pas encore. | #42 |
| C4 | Édition Rust 2024, Tauri 2.13, Svelte 5.61, Vite 8, TypeScript 6. | Versions stables les plus récentes au 14/12/2026. | #41 |
| C5 | `npm run dev` lance Tauri via la CLI npm (pas besoin de `cargo tauri`). | Un seul prérequis de moins pour un non-dev. | #41 |
| C6 | PKI personnelle, certificats client et renouvellement automatique des certificats serveur : traités par un fil séparé (demande de Jade). | Hors périmètre du socle M0. | — |
| C7 | Réglages dans `settings.json` (dossier de données), pas encore en SQLite. | La base arrive avec #6 ; `wizard_done` migrera vers `system_settings`. | #22 #23 |
| C8 | L'application démarre l'API sur 127.0.0.1:8080 (CORS limité à la boucle locale) pour que l'UI parle au cœur. | Le vrai serveur (LAN, sessions, TLS) est #14 ; ce démarrage sera remplacé. | #22 |
| C9 | Touches d'alimentation (`KEY_POWER`…) retirées de toutes les keymaps. | Périmètre : pas de contrôle d'alimentation, et `KEY_POWER` éteindrait le Pi. | #22 |
| C10 | Touches obligatoires pour naviguer : haut, bas, gauche, droite, OK, retour. Accueil et volume facultatifs (OK les passe). | Évite de bloquer l'apprentissage sur une télécommande sans touche Accueil. | #22 |
| C11 | Réglage annulé et keymap rétablie si l'interface ne demande plus l'état pendant 15 s. | La télécommande ne doit jamais rester muette après un plantage de l'UI. | #22 |
| C12 | Page de réglage de la télécommande ajoutée comme fonctionnalité `remote` du menu, en attendant Paramètres (#18). | #18 n'est pas encore fait ; la page sera déplacée en section de Paramètres. | #22 |
