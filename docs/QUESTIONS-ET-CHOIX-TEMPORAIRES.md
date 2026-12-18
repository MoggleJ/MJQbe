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

## Accueil MJTV et navigation (#7, #8)

### Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| H-Q1 | Les favoris doivent-ils aussi apparaître dans « Toutes les applications » (doublon), comme dans la maquette ? | Gardé comme la maquette : rangée Favoris en haut + étoile sur la tuile dans la grille. |
| H-Q2 | Quelle touche de télécommande pour ajouter un favori sans passer par la barre du bas (ex. touche couleur, appui long sur OK) ? | Pour l'instant : choisir l'app, descendre sur « ★ Ajouter aux favoris ». À trancher avec la calibration IR (#22). |
| H-Q3 | Barre de recherche toujours visible en haut, ou bouton qui ouvre un grand champ (maquette) ? | Choix H-C3 ci-dessous ; facile à inverser. |

### Choix temporaires

| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| H-C1 | Catalogue d'exemple embarqué dans l'UI (`ui/src/lib/catalog/sample.ts`), même contenu que la maquette. Remplacé par l'API `/api/v1/catalog` de #6 via `setCatalogSource`. | #6 avance en parallèle ; le contrat de données est commun (`ui/src/lib/catalog/types.ts`). | #7 #6 |
| H-C2 | Favoris et apparence (grille/liste, taille d'icônes) stockés dans `localStorage`. | Pas encore de comptes ni de réglages par utilisateur ; passeront dans SQLite avec #12. | #7 #10 |
| H-C3 | Champ de recherche toujours visible en haut de l'accueil, focalisé au démarrage : on tape directement. | Plus rapide au clavier ; filtre au fil de la frappe, sans accents ni casse. | #7 |
| H-C4 | Touches : flèches, Entrée/Espace = OK, Échap/Retour arrière = Retour, Origine/F1 = Accueil. Dans un champ de texte, Espace, Retour arrière et ←/→ (hors bord) gardent leur effet de saisie. | La télécommande IR arrivera comme touches clavier (#22) : une seule couche d'entrée (`ui/src/lib/nav`). | #8 |
| H-C5 | Navigation spatiale maison (≈100 lignes, testée), sans bibliothèque. Zones `data-nav-section` : on cherche d'abord un voisin dans la zone courante. | Léger pour le Pi 4 2 Go ; évite que la barre du bas « vole » le focus aux rangées sous le pli. | #8 |
| H-C6 | Sans lanceur installé (#9 pas encore fusionné), « Ouvrir » affiche un écran « Ouverture de… » ; Retour ou Accueil ramène à la tuile. | Permet de tester le parcours complet dès maintenant. | #7 #9 |
| H-C7 | Rangée « Pour vous » : 4 cartes factices hors ligne, avec la mention « Exemples hors ligne ». | Vraie source en cache en M6 (#28). | #7 #28 |
| H-C8 | Accueil = fonctionnalité `home` (ordre 0, mode TV) via le point d'extension ; le menu latéral actuel de la coque reste en place jusqu'au tiroir de #11. | Pas de doublon avec le fil du menu latéral. | #7 #11 |
