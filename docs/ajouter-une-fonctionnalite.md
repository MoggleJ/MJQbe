# Ajouter une fonctionnalité

> 🇫🇷 Français d'abord · 🇬🇧 [English below](#english)

MJQbe est découpé en **fonctionnalités autonomes** (À propos, Ma conso, Pour vous, état PS4, Majordome, serveur maison…). Ajouter une fonctionnalité ne doit pas demander de modifier le cœur : on crée un dossier côté interface, un module côté Rust, et on l'enregistre en une ligne.

L'exemple complet et minimal est **« À propos »** (`about`) : copiez-le.

## Les deux moitiés d'une fonctionnalité

| Côté | Emplacement | Rôle |
|---|---|---|
| Rust | `crates/mjq-core/src/features/<id>.rs` | Manifeste : identifiant, permission, dépendances facultatives, modes. Plus tard : données, routes d'API. |
| Interface | `ui/src/features/<id>/` | Entrée de menu, icône, page, section de Paramètres facultative. Découverte automatiquement. |

Le même **identifiant** (`id`, en kebab-case, par ex. `ma-conso`) relie les deux.

## Étapes

1. **Rust.** Créer `crates/mjq-core/src/features/<id>.rs` sur le modèle de `about.rs`, et implémenter `Feature::manifest()` :
   - `permission` : `Everyone`, `User` ou `Admin` ;
   - `requires` : `Server`, `Majordome`, `Ps4`… La fonctionnalité est **masquée** (jamais en erreur) si l'un manque ;
   - `modes` : `Tv`, `Desktop` ou les deux.
2. **L'enregistrer** : une ligne dans `register_builtin()` de `crates/mjq-core/src/features/mod.rs`. C'est la seule modification hors du dossier de la fonctionnalité.
3. **Interface.** Créer `ui/src/features/<id>/index.ts` qui exporte par défaut un `FeatureDef` (voir `ui/src/lib/features/types.ts`) : `label`, `icon` (tracé SVG 24×24), `order`, `modes`, `permission`, `page` et `settings` facultatif. Le dossier doit porter le nom de l'`id`. Rien d'autre à brancher : le menu le trouve tout seul.
4. **Pages en chargement paresseux** : `page: () => import('./MaPage.svelte')`. Rien n'est chargé en mémoire tant que la page n'est pas ouverte (important sur le Pi 4 2 Go).
5. **Traductions** : créer `ui/src/features/<id>/locales/fr.json` et `en.json` avec au moins la clé `title` (libellé du menu). Les clés sont ensuite `features.<id>.<clé>` dans `t('…')`. `npm run i18n:check` échoue si une clé manque dans une langue ou si un texte est écrit en dur.
6. **Tests** : un test Rust dans le module et un test Vitest dans le dossier de la fonctionnalité si elle a de la logique.

## Règles

- **Hors ligne d'abord** : aucune requête internet obligatoire. Logos et images embarqués ou mis en cache.
- **Pas de dépendance dure** au serveur, au Majordome ou à la PS4 : les déclarer dans `requires`.
- **Léger** : pas de grosse bibliothèque pour une seule fonctionnalité ; animations en `transform`/`opacity` seulement.
- **Matériel** : passer par `mjq-hal` (traits + backend `mock`), jamais d'accès direct à `/dev` ou `/proc` depuis une fonctionnalité.
- Une fonctionnalité qui grossit beaucoup peut devenir sa propre crate `crates/mjq-feature-<id>` : le contrat `Feature` reste le même.

## Ce qui arrive ensuite

Les points d'extension s'étoffent avec les jalons : routes d'API sous `/api/v1/features/<id>/` (#14), section de Paramètres (#18), permissions liées aux comptes (#12).

---

<a id="english"></a>
## English

MJQbe is split into **self-contained features**. Adding one never requires touching the core: copy the `about` example.

1. Rust: `crates/mjq-core/src/features/<id>.rs` implements `Feature::manifest()` (id, permission, optional requirements such as `Server`/`Majordome`/`Ps4` which hide the feature when missing, modes).
2. Register it with one line in `register_builtin()`.
3. UI: `ui/src/features/<id>/index.ts` default-exports a `FeatureDef` (label, icon, order, modes, permission, lazy `page`, optional `settings`). The folder name must equal the id; it is discovered automatically.
4. Pages are lazy-loaded to keep memory low on the Pi 4 2 GB.

Rules: offline-first, no hard dependency on optional devices, stay light, hardware only through `mjq-hal`.
