# MJQbe

> 🇫🇷 Français d'abord · 🇬🇧 [English below](#english)

**MJQbe** est un hub domestique léger qui transforme une TV en « TV Hub » et sert aussi de hub desktop et de petit gestionnaire de serveur. Il doit tourner seul, sans erreur, et se configurer sans être développeur.

## Ce que fait MJQbe

- **Deux modes** : **MJTV** (TV, télécommande) et **MJDesktop** (bureau, souris/clavier).
- **Catalogue d'applications unifié** : catégories, recherche, favoris, raccourcis web (Netflix, YouTube, Twitch, Disney+, navigateur).
- **Réglages par utilisateur** : 10 thèmes de couleurs, disposition, taille des icônes, transitions animées.
- **Télécommande IR** : navigation avec la télécommande de la TV (marque détectée dès le premier appui, sinon calibrage touche par touche).
- **Hors ligne d'abord** : tout fonctionne sans internet (logos et ressources embarqués) ; les services en ligne ne sont que des raccourcis optionnels.
- **Ma conso** : chaque utilisateur voit sa consommation (kWh, CO₂, équivalent en euros).
- **Administration** : comptes par utilisateur, panneau admin (utilisateurs, apps, catégories, journaux d'activité), mode technique (santé du système, services, petits serveurs hébergés).
- **Accès** : écran local + navigateur sur le réseau local, connexion sécurisée (mot de passe, Google, GitHub).
- **Langues** : français par défaut, anglais ensuite.

## Périmètre

| Dans MJQbe | Hors MJQbe |
|---|---|
| Récepteur IR (navigation) | Allumage TV/PS4, lumières, prises, relais → projet **Majordome** |
| API HTTPS locale appelée par le Majordome | Mot d'activation vocal → projet **Majordome** |
| Appairage du Majordome (v1) | Alexa et autres assistants (v2) |
| Serveur maison **optionnel** (détecté, masqué s'il est absent) | Applications Android / APK (v2, Pi 5 + Waydroid) |

Règle : tout ce qui n'est pas nécessaire tout de suite passe en version 2.

## Décisions (décembre 2026)

- **Matériel du hub, v1** : Raspberry Pi 4 **2 Go** avec une gestion stricte de la mémoire (cible < 1,5 Go utilisés). Si ça ne tient pas, passage direct au **Raspberry Pi 5**.
- **Système** : Raspberry Pi OS Lite 64 bits (Debian, sans bureau), services systemd, pas de Docker en v1.
- **Stack** : **Tauri** (cœur Rust + UI Svelte), hors ligne d'abord, SQLite, i18n FR/EN. Remplace l'idée Node/Fastify + Chromium kiosque.
- **Développement** : sur le PC de Jade pour l'instant, aucun achat de matériel nécessaire.
- **Serveur (optionnel, versions suivantes)** : un petit PC (piste : Lenovo M700 Tiny reconditionné). L'IA locale est pour bien plus tard. Le hub ne dépend jamais du serveur.
- **4K** : pas une priorité pour l'instant.
- **Pas de contrôle d'alimentation TV/PS4** : il reste au Majordome.
- **Assistant de premier démarrage** façon TV : langue → réseau → télécommande IR → serveur optionnel → « Configurer un Majordome ? » → comptes → thème.
- **Maquette** : [canevas de design](https://claude.ai/artifact/2Mohe2Gj1tAJm8weDAiqWM) (MJTV, assistant, MJDesktop, thèmes).

Détails : [docs/architecture.md](docs/architecture.md), [docs/materiel.md](docs/materiel.md), [docs/decisions.md](docs/decisions.md).

## Démarrer en local (Linux)

Prérequis : Rust stable (`rustup`), Node.js 22.12 ou plus, et les bibliothèques de Tauri 2.

```bash
# Debian / Ubuntu
sudo apt install build-essential curl wget file pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
# Fedora : sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file libxdo-devel libappindicator-gtk3-devel librsvg2-devel && sudo dnf group install c-development
# Arch   : sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl libappindicator-gtk3 librsvg xdotool
```

Puis :

```bash
git clone https://github.com/MoggleJ/MJQbe.git && cd MJQbe
git switch dev
npm install          # une seule fois (installe aussi la CLI Tauri)
npm run dev          # ouvre la fenêtre « MJQbe » (équivaut à cargo tauri dev)
```

- `MJQ_HAL=mock` (défaut) simule le matériel ; `MJQ_HAL=linux npm run dev` lit les vraies sondes.
- Si vous avez installé la CLI Rust (`cargo install tauri-cli --version "^2"`), `cargo tauri dev` fonctionne aussi.
- Vérifications (les mêmes que la CI) : `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm run check`, `npm test`, `npm run i18n:check`.
- Au démarrage, MJQbe ne fait aucune requête réseau.

## Organisation du code

| Dossier | Rôle |
|---|---|
| `src-tauri/` | Application Tauri : fenêtre, démarrage, câblage |
| `crates/mjq-core/` | Cœur métier et registre des fonctionnalités |
| `crates/mjq-api/` | API HTTP `/api/v1` (axum) |
| `crates/mjq-hal/` | Matériel derrière des traits : `mock` et `linux` |
| `ui/` | Interface Svelte 5 + TypeScript (Vite) |
| `ui/src/features/<id>/` | Une fonctionnalité = un dossier |

Ajouter une fonctionnalité sans toucher au cœur : [docs/ajouter-une-fonctionnalite.md](docs/ajouter-une-fonctionnalite.md).

Le développement suit le workflow Git du projet (branche `dev`, préfixes `feat/`, `fix/`, `test/`, `doc/`, `main` réservée aux releases validées).

---

<a id="english"></a>
## English

**MJQbe** is a lightweight home hub: it turns a TV into a "TV Hub", doubles as a desktop hub, and manages a small home server. It must run standalone with zero errors and be configurable by non-developers.

**Features**: two modes, **MJTV** (TV, remote) and **MJDesktop** (mouse/keyboard); unified app catalog (categories, search, favorites, web shortcuts), TV mode (remote-friendly) and desktop mode, per-user themes and layout, IR remote navigation (brand auto-detect, key-by-key fallback), per-user energy use (kWh, CO₂, euros), fully offline-first, per-user accounts and admin panel, technical/monitoring mode, local screen + LAN browser access with password, Google and GitHub login. French first, English second.

**Out of scope**: TV/PS4 power, smart lights, plugs, relays and wake-word voice live in the separate **Majordome** project; MJQbe exposes a local HTTPS API that Majordome calls, and pairing with Majordome ships in v1. Alexa and Android APKs are v2.

**Decisions**: v1 hub is a Raspberry Pi 4 2 GB with a strict memory budget (Pi 5 if it doesn't hold), Raspberry Pi OS Lite 64-bit, **Tauri (Rust core + Svelte UI)** + SQLite, systemd, no Docker. Development happens on Jade's PC for now. The home server (a small PC, later) is optional and the hub never depends on it. Mockup: https://claude.ai/artifact/2Mohe2Gj1tAJm8weDAiqWM

**Run locally (Linux)**: install Rust, Node 22.12+ and the Tauri 2 system libraries (commands above), then `npm install` and `npm run dev` on the `dev` branch. `MJQ_HAL=mock` (default) simulates hardware. Each feature is a self-contained module: see `docs/ajouter-une-fonctionnalite.md`.

**Repo status**: M0 foundation (Tauri 2 workspace). Work goes to `dev` through `feat/`, `fix/`, `test/`, `doc/` branches; `main` only receives validated releases. See `docs/` for architecture, hardware and decisions.
