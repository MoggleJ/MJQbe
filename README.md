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

## État du dépôt

Aucun code applicatif v1 pour l'instant. Le dossier racine contient encore le **prototype Qt Design Studio** de février 2026 (`main.qml`, `content/`, `CMakeLists.txt`…), un écran « Hello MJQbe » généré par le modèle Qt. La stack retenue étant Tauri, ce prototype est obsolète ; il est conservé tel quel en attendant qu'il soit retiré.

---

<a id="english"></a>
## English

**MJQbe** is a lightweight home hub: it turns a TV into a "TV Hub", doubles as a desktop hub, and manages a small home server. It must run standalone with zero errors and be configurable by non-developers.

**Features**: two modes, **MJTV** (TV, remote) and **MJDesktop** (mouse/keyboard); unified app catalog (categories, search, favorites, web shortcuts), TV mode (remote-friendly) and desktop mode, per-user themes and layout, IR remote navigation (brand auto-detect, key-by-key fallback), per-user energy use (kWh, CO₂, euros), fully offline-first, per-user accounts and admin panel, technical/monitoring mode, local screen + LAN browser access with password, Google and GitHub login. French first, English second.

**Out of scope**: TV/PS4 power, smart lights, plugs, relays and wake-word voice live in the separate **Majordome** project; MJQbe exposes a local HTTPS API that Majordome calls, and pairing with Majordome ships in v1. Alexa and Android APKs are v2.

**Decisions**: v1 hub is a Raspberry Pi 4 2 GB with a strict memory budget (Pi 5 if it doesn't hold), Raspberry Pi OS Lite 64-bit, **Tauri (Rust core + Svelte UI)** + SQLite, systemd, no Docker. Development happens on Jade's PC for now. The home server (a small PC, later) is optional and the hub never depends on it. Mockup: https://claude.ai/artifact/2Mohe2Gj1tAJm8weDAiqWM

**Repo status**: no v1 application code yet. The root still holds the February 2026 Qt Design Studio prototype, obsolete now that Tauri is the stack, kept until it is removed. See `docs/` for architecture, hardware and decisions.
