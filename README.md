# MJQbe

> 🇫🇷 Français d'abord · 🇬🇧 [English below](#english)

**MJQbe** est un hub domestique léger qui transforme une TV en « TV Hub » et sert aussi de hub desktop et de petit gestionnaire de serveur. Il doit tourner seul, sans erreur, et se configurer sans être développeur.

## Ce que fait MJQbe

- **Catalogue d'applications unifié** : catégories, recherche, favoris, raccourcis web (Netflix, YouTube, Twitch, Disney+, navigateur).
- **Mode TV** (pensé pour la télécommande) et **mode desktop** (dense, souris/clavier).
- **Réglages par utilisateur** : 10 thèmes de couleurs, disposition, taille des icônes, transitions animées.
- **Mains libres** : allumer/éteindre la TV et la PS4 par HDMI-CEC, navigation avec la télécommande IR de la TV.
- **Administration** : comptes par utilisateur, panneau admin (utilisateurs, apps, catégories, journaux d'activité), mode technique (santé du système, services, petits serveurs hébergés).
- **Accès** : écran local + navigateur sur le réseau local, connexion sécurisée (mot de passe, Google, GitHub).
- **Langues** : français par défaut, anglais ensuite.

## Périmètre

| Dans MJQbe | Hors MJQbe |
|---|---|
| HDMI-CEC (TV, PS4), récepteur IR | Lumières, prises, relais connectés → projet **Majordome** |
| API HTTPS locale appelée par le Majordome | Mot d'activation vocal → projet **Majordome** |
| Appairage du Majordome (v1) | Alexa et autres assistants (v2) |
| Serveur maison **optionnel** (détecté, masqué s'il est absent) | Applications Android / APK (v2, Pi 5 + Waydroid) |

Règle : tout ce qui n'est pas nécessaire tout de suite passe en version 2.

## Décisions (décembre 2026)

- **Matériel du hub, v1** : Raspberry Pi 4 **2 Go** avec une gestion stricte de la mémoire (cible < 1,5 Go utilisés). Si ça ne tient pas, passage direct au **Raspberry Pi 5**.
- **Système** : Raspberry Pi OS Lite 64 bits (sans bureau), Cage + une seule fenêtre Chromium en kiosque, services systemd, pas de Docker en v1.
- **Langage** : TypeScript partout. UI SvelteKit (build statique), backend Node.js/Fastify + SQLite, i18n FR/EN.
- **Serveur (optionnel)** : UGREEN DXP2800 plus tard ; mini-PC Ryzen pour l'IA locale encore plus tard. Le hub ne dépend jamais du serveur.
- **4K** : pas une priorité pour l'instant.
- **Assistant de premier démarrage** façon TV : langue → réseau → télécommande (CEC puis calibrage IR) → TV/PS4 → serveur optionnel → « Configurer un Majordome ? » → comptes → thème.

Détails : [docs/architecture.md](docs/architecture.md), [docs/materiel.md](docs/materiel.md), [docs/decisions.md](docs/decisions.md).

## État du dépôt

Aucun code applicatif v1 pour l'instant. Le dossier racine contient encore le **prototype Qt Design Studio** de février 2026 (`main.qml`, `content/`, `CMakeLists.txt`…), un écran « Hello MJQbe » généré par le modèle Qt. Il est conservé tel quel en attendant une décision sur son sort.

---

<a id="english"></a>
## English

**MJQbe** is a lightweight home hub: it turns a TV into a "TV Hub", doubles as a desktop hub, and manages a small home server. It must run standalone with zero errors and be configurable by non-developers.

**Features**: unified app catalog (categories, search, favorites, web shortcuts), TV mode (remote-friendly) and desktop mode, per-user themes and layout, TV/PS4 power over HDMI-CEC, IR remote navigation, per-user accounts and admin panel, technical/monitoring mode, local screen + LAN browser access with password, Google and GitHub login. French first, English second.

**Out of scope**: smart lights, plugs, relays and wake-word voice live in the separate **Majordome** project; MJQbe exposes a local HTTPS API that Majordome calls, and pairing with Majordome ships in v1. Alexa and Android APKs are v2.

**Decisions**: v1 hub is a Raspberry Pi 4 2 GB with a strict memory budget (Pi 5 if it doesn't hold), Raspberry Pi OS Lite 64-bit, Cage + Chromium kiosk, TypeScript (SvelteKit UI, Node/Fastify + SQLite), systemd, no Docker. The home server is optional and the hub never depends on it.

**Repo status**: no v1 application code yet. The root still holds the February 2026 Qt Design Studio prototype, kept as is until its fate is decided. See `docs/` for architecture, hardware and decisions.
