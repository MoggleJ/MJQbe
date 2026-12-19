# Questions ouvertes et choix temporaires

> Fichier tenu à jour pendant le développement autonome (décembre 2026). Chaque entrée renvoie à l'issue ou à la PR concernée. Jade tranche, puis on supprime l'entrée.

## Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| Q2 | Distribution Linux de votre PC de dev (Debian/Ubuntu, Fedora, Arch) ? | Le README donne les trois ; la CI tourne sur Ubuntu 24.04. |
| R-Q1 | Les codes de la table de marques intégrée (Samsung, LG, Sony, Philips) sont-ils bons sur vos vraies télécommandes ? | Écrits d'après les codes NEC/RC-6/SIRC usuels, non testés sur du matériel. Marque non reconnue = apprentissage touche par touche, donc rien de bloquant. Voir `crates/mjq-core/src/features/remote/brands.rs`. | 
| R-Q2 | Quelle télécommande utiliserez-vous (marque, modèle) et quel récepteur sur le PC de dev ? | Pour valider `MJQ_HAL=linux` avec `ir-keytable` sur du vrai matériel. |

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
| C7 | Apparence : réglages dans `localStorage` (clé `mjqbe.appearance`), thèmes définis par `data-theme` sur `<html>`. Tailles de texte 0,9 / 1 / 1,2 / 1,4. Les 10 noms/couleurs de thèmes sont de ma proposition. | Comptes et base pas encore là ; à Jade de valider palettes et noms. Passera par utilisateur avec #6/#12. | #10 |
| R-C1 | Réglages simples dans `settings.json` (dossier de données), pas dans la base SQLite de #6 (#53). | Évite de toucher au schéma depuis ce fil ; `wizard_done` migrera vers `system_settings`. | #22 #23 |
| R-C2 | L'application démarre l'API sur 127.0.0.1:8080 (CORS limité à la boucle locale) pour que l'UI parle au cœur. | Le vrai serveur (LAN, sessions, TLS) est #14 ; ce démarrage sera remplacé. | #22 |
| R-C3 | Touches d'alimentation (`KEY_POWER`…) retirées de toutes les keymaps. | Périmètre : pas de contrôle d'alimentation, et `KEY_POWER` éteindrait le Pi. | #22 |
| R-C4 | Touches obligatoires pour naviguer : haut, bas, gauche, droite, OK, retour. Accueil et volume facultatifs (OK les passe). | Évite de bloquer l'apprentissage sur une télécommande sans touche Accueil. | #22 |
| R-C5 | Réglage annulé et keymap rétablie si l'interface ne demande plus l'état pendant 15 s. | La télécommande ne doit jamais rester muette après un plantage de l'UI. | #22 |
| R-C6 | Page de réglage de la télécommande ajoutée comme fonctionnalité `remote` du menu, en attendant Paramètres (#18). | #18 n'est pas encore fait ; la page sera déplacée en section de Paramètres. | #22 |
| R-C7 | Assistant : étapes Serveur, Majordome (association) et Compte administrateur affichent une information et se passent. | Leurs backends arrivent avec M5 et #12 ; l'assistant est utilisable dès maintenant. | #23 |
| R-C8 | Si le cœur ne répond pas au démarrage, le hub ouvre MJTV sans assistant. | Le hub ne doit jamais être bloqué par l'assistant. | #23 |
| R-C9 | Bouton « Relancer l'assistant » dans la page Télécommande, sans contrôle de rôle. | Réservé à l'admin quand les comptes existeront (#12, #19). | #23 |
| CAT-C1 | Ordre des apps du catalogue = ordre d'insertion (pas de colonne `position` dans `apps`) ; ids du seed en français (`navigateur`, `meteo`, `parametres`). | Modèle de #53 conservé ; l'admin (#19) ajoutera un ordre si besoin. | #6 |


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


## Lancement des apps et retour à l'accueil (#9)

### Questions ouvertes

| # | Question | Contexte |
|---|---|---|
| L-Q1 | Faut-il installer Chromium dans l'image du hub (≈ 430 Mio de mémoire en lecture) ou l'indiquer seulement dans le guide ? | Sans Chromium, une app `web-drm` affiche un message clair et rien ne plante. |
| L-Q2 | Netflix/Disney+ (Widevine) fonctionnent-ils avec le Chromium de Pi OS en 64 bits ? | Non testable sur le PC de dev ; à vérifier sur le Pi (hors M1). |
| L-Q3 | L'extension Chromium (`--load-extension`) restera-t-elle acceptée par les futures versions de Chromium ? | Fonctionne avec le Chromium libre utilisé ici ; les builds Google Chrome récents l'ignorent. Repli prévu si besoin : un petit service lié à Wayland. |

### Choix temporaires

| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| L-C1 | Apps `web` et `server` : fenêtre Tauri plein écran **sans accès aux commandes MJQbe** ; la touche Accueil navigue vers `mjqbe-home://home`, interceptée par `on_navigation`. | Aucun raccourci global (inopérant sous Wayland/Cage) ; le site distant n'obtient aucun pouvoir sur le hub. | #9 |
| L-C2 | Apps `web-drm` : Chromium en kiosque avec une mini-extension (embarquée, écrite dans `$XDG_RUNTIME_DIR/mjqbe-kiosk/`) qui ferme la fenêtre sur Accueil/BrowserHome/F1 ; « Home » reste utilisable dans un champ de saisie. | Chromium se ferme avec sa dernière fenêtre ; aucune dépendance supplémentaire. | #9 |
| L-C3 | Seules les adresses `http(s)://` sont ouvertes (sinon `invalid-url`) ; l'adresse est passée après `--` à Chromium. | Un catalogue modifiable ne doit pas pouvoir ouvrir `file://` ni injecter des options. | #9 |
| L-C4 | Mémoire mesurée en PSS (`smaps_rollup`) sur tout le groupe de processus ; arrêt par SIGTERM puis SIGKILL après 1,5 s. | La somme des RSS compte plusieurs fois les pages partagées de Chromium. | #9 |
| L-C5 | Un seul Chromium à la fois ; un nouveau lancement ferme le précédent. | Pi 4 2 Go. | #9 |
| L-C6 | `launcher` est enregistré côté Rust (manifeste) sans page côté UI ; son code UI est dans `ui/src/lib/launcher/`. | Il n'a pas d'écran propre : c'est un service utilisé par l'accueil. | #9 |

## Menu latéral et zone Connecté (#11)
| # | Choix | Pourquoi | Réf. |
|---|---|---|---|
| M1 | Menu en **tiroir** ouvert par un bouton en haut à gauche de l'accueil (maquette), dans `ui/src/lib/menu/` (pas une fonctionnalité du registre : ce n'est pas une page). Les fonctionnalités du registre y sont ajoutées automatiquement. | Le menu doit exister dans tous les écrans ; extension par le registre conservée. | #11 |
| M2 | Mode bureau, Mode admin, Paramètres et Profil ramènent à l'accueil tant que ces écrans n'existent pas. « Mode admin » n'apparaît qu'avec la permission admin. | Écrans livrés par #12, #18 et MJDesktop. | #11 |
| M3 | Statut « Connecté » alimenté par un échantillon (`status.svelte.ts`, `setStatus`) ; Majordome, serveur et PS4 masqués si non configurés. | L'API locale (#14) et les intégrations n'existent pas encore. | #11 |
| M4 | Six astuces provisoires dans les traductions (`menu.tips.*`), zone de hauteur fixe (7,5 em, 4 lignes max). Vérifié stable à texte ×1,5 ; test visuel XL final à refaire avec #10. | Aucun texte d'aide codé en dur ; la zone ne déplace jamais un bouton. | #11 |

## Fonctionnalités Majordome (`docs/majordome-fonctionnalites.md`)

| # | Choix temporaire ou question | Réf. |
|---|---|---|
| MJ-C1 | « Démarrer MJQbe » = prise dédiée au hub (cycle ou allumage) + sondage de `state` ; jamais la multiprise de la TV. | #24 #25 |
| MJ-C2 | Noms d'actions YAML du Majordome inventés (format réel non fixé). | #25 |
| MJ-C3 | Épinglage de l'AC MJQbe préféré à celui de la feuille (renouvellement automatique). | #48 |
| MJ-C4 | Arrêt propre à distance repoussé en v2, désactivé par défaut. | — |
| MJ-Q1 | Le BOX-3 gère-t-il mTLS et l'épinglage d'AC ? Mémoire pour une 2e connexion TLS ? | #48 |
| MJ-Q2 | Le hub a-t-il une prise dédiée libre, ou reste-t-il alimenté en continu ? | — |
| MJ-Q3 | Saisie du code à 6 chiffres : écran du BOX-3 ou voix ? | #24 |

## Fil « comptes, admin, API Majordome » (décembre 2026)

| # | Choix temporaire | Pourquoi |
|---|---|---|
| CA0 | SQLite via `rusqlite` (SQLite embarqué), une seule connexion protégée par un verrou. | Léger pour le Pi 4 2 Go, aucune dépendance système. |
| CA1 | Argon2id à 19 Mio / 2 passes (mot de passe et PIN). | Compromis sécurité / temps de réponse sur le Pi 4. À mesurer avec #33. |
| CA2 | Blocage du PIN : 5 min, doublé à chaque récidive, plafond 24 h ; remis à zéro par un admin ou une connexion réussie. | `docs/07` donne la règle, pas le plafond. |
| CA3 | Un profil admin sans PIN ne s'ouvre jamais à la TV ; le mode admin redemande le mot de passe. | Sécurité (docs/07). |
| CA4 | Jetons de session et Majordome : 256 bits aléatoires, stockés en SHA-256 (pas Argon2). | Jetons déjà aléatoires ; recherche indexée. |
| CA5 | Les logos embarqués (#6) restent dans l'interface (PR #50). | Éviter deux fils sur les mêmes fichiers. |

| # | Choix temporaire (API, admin) | Pourquoi |
|---|---|---|
| CA6 | `POST /auth/pin` (choix de profil TV) existe côté API sans distinction d'interface ; le fil « serveur LAN » (#14) devra la limiter à 127.0.0.1. | L'écoute locale/LAN n'est pas encore dans cette PR. |
| CA7 | Mode admin = réauthentification par mot de passe, valable 15 min, gardée en mémoire (perdue au redémarrage). | `docs/07` : « réauthentification pour entrer en mode admin ». |
| CA8 | Barrière admin en middleware : un non-admin reçoit 401/403 avant toute lecture du corps. | Évite un 422 qui révèle la forme des routes. |
| CA9 | `POST /setup/admin` crée le premier admin, refusé dès qu'un compte existe. | Assistant de premier démarrage (#23). |
| Q3 | Faut-il limiter le débit des essais de mot de passe sur le LAN (en plus du journal) ? | Seul le PIN est bloqué pour l'instant. |

| # | Choix temporaire (Majordome) | Pourquoi |
|---|---|---|
| CA10 | Association, jetons par client, liste fermée, 429 à 10 req/s, journal : faits. **Annonce mDNS et certificat TLS** (reste de #24) : pas dans cette PR, ils relèvent du fil PKI/TLS (`set_cert_sha256` reçoit l'empreinte) et de l'écoute LAN (#14). | Ne pas dupliquer le travail TLS. |
| CA11 | Le pilote d'affichage est un trait `HubControl` ; version en mémoire en attendant le lanceur (#9) et l'injection `uinput`. | Permet de tester l'API sans matériel. |
| CA12 | Majordome « injoignable » (rouge) = aucun appel depuis 15 minutes. | Le hub ne sonde pas le Majordome : c'est lui qui appelle. |
| CA13 | Un seul code d'association actif à la fois, en mémoire (perdu au redémarrage), usage unique. | Simple et sûr. |
| Q4 | `POST /majordome/media/play|pause` : l'état « lecture » est supposé (pas de retour de l'app). Acceptable ? | Pas de lecteur contrôlable via `uinput`. |

## PS4 (#29)

- **Q-PS4-1** : peux-tu tester sur ta vraie PS4 ? Depuis la branche, avec `MJQ_HAL=linux`, la route `/api/v1/devices` doit montrer son nom, son état, le jeu en cours et sa version système. Le critère « une vraie PS4 est trouvée » ne peut pas être vérifié sans elle.
- **C-PS4-1** : dernière version système connue = valeur embarquée **14.04** (3/12/2026, `docs/13`). Choix temporaire : la lecture de la liste de mise à jour de Sony n'est pas faite (adresse non documentée pour la France).
- **C-PS4-2** : toute PS4 trouvée est affichée ; l'enregistrement par `host-id` (Paramètres › Appareils) et le rouge « introuvable » viendront avec #18/#19.
- **C-PS4-3** : le branchement dans la zone « Connecté » du menu reste à faire par le fil du menu (`lib/ps4/toStatusItem` fourni).


| R-C7 | Assistant : étapes Serveur, Majordome (association) et Compte administrateur affichent une information et se passent. | Leurs backends arrivent avec M5 et #12 ; l'assistant est utilisable dès maintenant. | #23 |
| R-C8 | Si le cœur ne répond pas au démarrage, le hub ouvre MJTV sans assistant. | Le hub ne doit jamais être bloqué par l'assistant. | #23 |
| R-C9 | Bouton « Relancer l'assistant » dans la page Télécommande, sans contrôle de rôle. | Réservé à l'admin quand les comptes existeront (#12, #19). | #23 |

## Sauvegarde de la base (#34)

- **C-BAK-1** : seules les fonctions `Db::backup_to` / `Db::restore_from` sont livrées, avec leurs tests. **Aucune route API** tant que #14 et #19 (session admin) n'existent pas : restaurer une base sans contrôle d'accès serait dangereux.
- **D-BAK-1 (décidé par Jade, 19/12)** : la sauvegarde est **chiffrée** par mot de passe (Argon2id + ChaCha20-Poly1305, 8 caractères minimum). Fait dans la PR de `feat/sauvegarde-chiffree`.
- **Q-BAK-2** : l'écran admin Exporter / Importer et l'essai sur un Pi propre attendent #19 (écran) et #31 (paquet). Si le mot de passe est perdu, la sauvegarde est irrécupérable : le dire clairement dans l'écran.


## PKI personnelle et TLS mutuel (`docs/securite-pki.md`, #44 à #49)

| # | Choix temporaire ou question | Réf. |
|---|---|---|
| P-C1 | Clé racine chiffrée par une phrase de secours (papier) ; clé de l'AC intermédiaire lisible par l'utilisateur `mjqbe` seul (0600) pour des renouvellements sans intervention. | #45 |
| P-C2 | Durées : racine 20 ans, intermédiaire 10 ans, hub 90 jours (renouvelé à 30 jours), client 1 an (2 ans max), CRL 14 jours. | #45 |
| P-C3 | Premier démarrage : phrase de secours et premier certificat admin (`admin.p12` + mot de passe) écrits dans `premier-demarrage/` en attendant l'assistant (#23). | #45 #49 |
| P-C4 | En attendant les comptes (#12), seul le compte « admin » est administrateur ; l'API des certificats accepte n'importe quel nom de compte. | #47 #12 |
| P-C5 | Un seul port HTTPS (8443). Certificat client demandé mais non obligatoire à la poignée de main, exigé par la garde HTTP (sinon l'enrôlement par lien serait impossible). | #46 |
| P-C6 | Écran du hub (127.0.0.1) en TLS sans certificat client ; ses droits viendront de la session (#14). | #46 #14 |
| P-C7 | ECDSA P-256 et `ring` (léger, sans C++) ; pas de post-quantique pour l'instant. | #45 |
| P-C8 | En-tête `X-MJQ-CSRF` exigé sur toute requête qui modifie. | #46 |
| P-C9 | Majordome : épinglage de l'AC et non du certificat du hub. | #48 |
| P-C10 | **Exception provisoire à « HTTPS seulement »** : l'API en clair sur 127.0.0.1 (`mjq_api::serve`, ajoutée par le fil de la télécommande IR) reste, car la fenêtre n'a pas encore de moyen d'approuver l'AC MJQbe. Elle n'écoute que la boucle locale, jamais le réseau. À remplacer par la session locale (#14) ou l'IPC Tauri. | #14 #46 |
| P-Q1 | ~~Phrase sur papier ou clé USB ?~~ **Réglé (Jade, 2026-12-19) : papier.** | #45 |
| P-Q2 | L'écran de la TV peut-il créer des certificats sans certificat (admin local), ou seulement via l'assistant ? | #49 |
| P-Q3 | ~~Navigateurs à tester~~ **Réglé (Jade, 2026-12-19) : Firefox, Chrome et « Explorer »** (compris comme Edge, Internet Explorer ne gérant plus TLS moderne : à confirmer). Essais réels : voir `docs/securite-pki.md`, section « Essais de navigateurs ». | #44 |
| P-Q4 | Maquette de l'écran « Certificats » à valider avant le code (#49). | #49 |

| # | Question / suite (comptes, admin, Majordome) | Réf. |
|---|---|---|
| Q5 | Le fil PKI/TLS doit (1) appeler `shared_hub(&core).set_cert_sha256(…)` avec l'empreinte du certificat du hub pour l'association du Majordome, (2) remplacer `StaticDirectory` (admin « premier compte ») par les vrais comptes (`Accounts`), (3) décider si `/api/v1/auth/pin` reste limité à 127.0.0.1 (CA6). | #24 #45 #46 |
| Q6 | Le GitGuardian signale un « mot de passe générique » dans l'historique des tests de `accounts.rs` (faux positif, valeurs de test). À marquer « faux positif » dans le tableau de bord GitGuardian ; je n'ai pas réécrit l'historique. | #63 |
