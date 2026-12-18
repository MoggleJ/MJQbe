# Log Book — feat/mjtv-menu-statut

- Projet : MJQbe · Branche : `feat/mjtv-menu-statut` (base : `feat/mjtv-accueil`, PR #50, puis `dev`)
- Auteur : claude (fil « Build MJTV side menu and status zone »)
- Issue : #11 · Dépendances : #8 (navigation), #4 (socle)
- Objectif : menu latéral MJTV (tiroir), zone « Connecté » (réseau, IR, Majordome, serveur, PS4 masqués si non configurés), zone d'astuce de taille fixe.
- Composants impactés : `ui/src/lib/menu/*` (nouveau), `ui/src/shells/tv/TvShell.svelte`, `ui/locales/{fr,en}.json`.

## Intervention 1 — 2026-12-18
- Objectif : poser le module menu autonome ; le bouton du menu est fourni à la barre du haut de l'accueil (fil #7/#8).
- Décisions : module dans `lib/menu` (pas une fonctionnalité du registre : le menu n'est pas une page) ; données de statut via un fournisseur remplaçable (échantillon jusqu'à #14/#23) ; astuces cyclées au clic dans un cadre à hauteur fixe.
- Tests / commits : voir ci-dessous (complété en fin d'intervention).
- Fichiers créés : `ui/src/lib/menu/{status.ts,status.svelte.ts,tips.ts,menu.svelte.ts,menu.test.ts,SideMenu,StatusZone,TipZone,MenuButton}`. Modifiés : `TvShell.svelte` (tiroir à la place de la barre fixe), `HomePage.svelte` (+ `<MenuButton />`, 2 lignes), `ui/locales/{fr,en}.json`, `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md`.
- Tests : vitest 41/41 (dont 7 nouveaux), svelte-check 0 erreur, i18n:check OK, build OK. Test navigateur (Playwright, texte ×1,5) : positions des boutons identiques avant/après changement d'astuce ; Échap ferme le tiroir.
- Problème : tableau JSON refusé par le type `Tree` → astuces en objet indexé.
- Reste : rebase sur `dev` après fusion de #50 ; test visuel XL avec #10.

## Intervention 2 — 2026-12-18
- Objectif : résoudre le conflit de fusion avec `dev` (demande de Jade : suivre les logbooks).
- Conflit : seulement `docs/QUESTIONS-ET-CHOIX-TEMPORAIRES.md` (sections ajoutées en fin de fichier par plusieurs branches). Résolution : conserver toutes les sections des deux côtés, sans rien supprimer ; code non touché.
