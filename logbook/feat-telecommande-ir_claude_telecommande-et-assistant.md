# Log Book — feat/telecommande-ir

- **Projet** : MJQbe
- **Branche** : `feat/telecommande-ir` (depuis `dev`, M0 fusionné)
- **Auteur** : Claude (fil « Build IR remote module and wizard »)
- **Créé le** : 2026-12-15
- **Issues** : #22 (télécommande IR), #23 (assistant de premier démarrage)
- **Objectif** : lecture IR par `ir-keytable` (noyau), détection de marque dès la première touche, apprentissage touche par touche, recalibrage depuis Paramètres, HAL mock au clavier, puis assistant en 8 étapes.
- **Composants touchés** : `mjq-hal` (ir, network), `mjq-core` (store, features/remote), `mjq-api` (routes + CORS local), `src-tauri` (démarrage de l'API locale), `ui/` (fonctionnalité `remote`, coque assistant).

## Journal

### 2026-12-15 — Couche matériel et cœur
- **Pourquoi** : le noyau décode l'IR et fait de la télécommande un clavier ; le cœur ne lit les codes bruts que pendant le réglage.
- **Fait** : trait `IrInput` (capture, chargement de keymap, keymaps système), backends `mock` (clavier) et `linux` (`ir-keytable -t`, `-w`), traits `NetworkInfo` ; table de 4 marques intégrée ; machine d'états `Session` ; `RemoteService` (fil de lecture, abandon si l'UI ne répond plus, rétablissement de la keymap) ; `Store` JSON provisoire.
- **Décisions** : touches d'alimentation retirées de toute keymap (hors périmètre, et `KEY_POWER` éteindrait le hub) ; OK/Retour/Accueil normalisés en Entrée/Échap/`KEY_HOMEPAGE`.
- **Tests** : `cargo test -p mjq-hal -p mjq-core -p mjq-api` OK ; clippy `-D warnings` OK sur tout le workspace.
- **Problèmes** : le fil a été interrompu (limite d'usage) ; travail repris le 2026-12-18 sur ordre de Jade.

### 2026-12-18 — Interface de réglage de la télécommande (#22)
- **Fait** : client d'API (`ui/src/lib/api`), composant `RemoteSetup` (écoute, profil proposé, apprentissage, récapitulatif, erreurs), fonctionnalité `remote` dans le menu, navigation provisoire aux flèches, route `/api/v1/network`, exemple `cargo run -p mjq-api --example serve`.
- **Tests** : vitest 16 OK, svelte-check 0 erreur, `npm run i18n:check` OK. Vérification bout en bout avec Playwright (API mock + Vite) : première touche → « Samsung reconnue » → OK → keymap `ir/mjqbe.toml` écrite, aucune erreur console.
- **Non vérifié** : `MJQ_HAL=linux` avec un vrai récepteur (voir Q3, Q4).
