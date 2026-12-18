# feat/apparence-themes — Claude — Apparence et thèmes

- Projet : MJQbe · Branche : `feat/apparence-themes` · Auteur : Claude · Créé le 2026-12-18
- Issue : #10 · Objectif : 10 thèmes, taille du texte S/M/L/XL, taille des icônes, disposition grille/liste, appliqués à chaud et mémorisés.
- Composants : `ui/src/lib/appearance/*`, `ui/src/features/appearance/*`, `ui/src/main.ts`, `ui/vite.config.ts`.

## 2026-12-18 — Intervention 1
- Pourquoi : livrer #10 comme fonctionnalité modulaire (`appearance`) sur le point d'extension M0.
- Fait : socle `state.svelte.ts`/`local.ts`/`app.css` repris tel quel de `feat/mjtv-accueil` (56f9b70) puis étendu (thème, taille de texte, `sanitize`, `resetAppearance`). `themes.css` (9 thèmes en plus de `nuit`, défini dans `app.css`) via `:root[data-theme]`. Page de réglage + traductions fr/en.
- Variables CSS inchangées : `--bg --surface --surface-hi --text --text-dim --accent --on-accent --focus --text-scale --icon-size`.
- Tests : `npm test` 19/19, `npm run check` 0 erreur, `npm run i18n:check` OK, `npm run build` OK. `css: true` ajouté à vitest pour tester `themes.css`.
- Problèmes : aucun bloquant.
