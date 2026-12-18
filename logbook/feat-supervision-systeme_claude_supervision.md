# Log Book · feat/supervision-systeme

- **Projet** : MJQbe
- **Branche** : `feat/supervision-systeme` (depuis `dev` 2dafa08)
- **Auteur / agent** : Claude (fil « Build MJQbe foundation (M0) »)
- **Créé le** : 2026-12-18
- **Titre** : supervision système (RAM, CPU, température, disque, services)
- **Issue** : #21 (dépendance déclarée : #19, mode admin, détenu par un autre fil)
- **Exigences** : mode technique / supervision (docs/04-specs-ux.md, docs/02-architecture.md)
- **Objectif** : lire l'état de santé du hub, appliquer des seuils orange/rouge, l'exposer par l'API et l'afficher dans une page « Supervision » réservée à l'admin, sans polling coûteux.
- **Composants potentiellement impactés** : `mjq-hal` (SystemInfo), `mjq-core` (nouvelle fonctionnalité `supervision`), `mjq-api` (une route), `ui/src/features/supervision/`.

## Journal des interventions

### 2026-12-18 · démarrage
- **Objectif** : poser le périmètre avant de coder.
- **Pourquoi** : #19 (admin) et #14 (serveur LAN, sessions) ne sont pas dans `dev`. La page ne peut donc être ni réellement protégée ni servie à l'UI tant que ces issues ne sont pas fusionnées.
- **Décision** : livrer la partie indépendante (sondes HAL, seuils, manifeste `Admin`, route API, composant UI testé avec un faux `fetch`). La protection par session et l'affichage réel viendront avec #14/#19 (noté dans docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md).
- **Fichiers** : ce journal uniquement pour l'instant.
- **Tests** : aucun (pas encore de code).
