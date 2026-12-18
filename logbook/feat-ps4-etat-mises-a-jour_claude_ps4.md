# Log Book · feat/ps4-etat-mises-a-jour

- **Projet** : MJQbe · **Branche** : `feat/ps4-etat-mises-a-jour` (depuis `dev` 4508374)
- **Auteur / agent** : Claude (fil « Build MJQbe foundation (M0) »)
- **Créé le** : 2026-12-18
- **Titre** : état PS4 et mise à jour système en lecture seule
- **Issue** : #29 (dépendance #11, menu latéral et zone Connecté, déjà dans `dev`) · **Spéc** : `docs/13-ps4-mises-a-jour.md`
- **Objectif** : découvrir la PS4 (DDP, UDP 987, sans compte ni appairage), lire état / jeu en cours / `system-version`, la comparer à la dernière version connue, produire un état vert/orange/rouge pour la zone « Connecté ». Rien n'est envoyé à la PS4 au-delà de la découverte.
- **Composants potentiellement impactés** : `mjq-hal` (nouveau fichier `ps4.rs`, un champ dans `Hal`), `mjq-core` (fonctionnalité `ps4`), `mjq-api` (`GET /api/v1/devices`), `ui/src/features/ps4/`.
- **Fichiers chauds** (modifiés aussi par d'autres branches, donc touchés au minimum) : `mjq-hal/src/lib.rs`, `mjq-core/src/features/mod.rs`, `mjq-api/src/lib.rs`, `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`.

## Journal des interventions

### 2026-12-18 · cadrage
- **Décisions** : (1) la « dernière version connue » est une valeur embarquée (option 2 de la spéc) avec surcharge possible par l'admin ; la lecture du fichier de mise à jour Sony (option 1) est reportée : son adresse n'est pas documentée et il faut une vraie PS4 pour la valider. (2) L'enregistrement de la PS4 par `host-id` (Paramètres › Appareils) dépend de #18/#19 : en attendant, la route liste les PS4 trouvées. (3) Le branchement dans `StatusZone` appartient au fil du menu : je fournis un convertisseur pur et une carte de détail, pas de modification de `lib/menu`.
- **Tests** : aucun (pas encore de code).
