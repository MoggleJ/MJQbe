# Architecture (v1)

> Décembre 2026. Jalon M0 en cours : socle Tauri 2 (cœur Rust + UI Svelte), hors ligne d'abord. Fonctionnalités modulaires : voir [ajouter-une-fonctionnalite.md](ajouter-une-fonctionnalite.md).

## Vue d'ensemble

```
 TV (HDMI) ◄── Cage (compositeur kiosque) ◄── App Tauri MJQbe
                                               ├── UI Svelte (MJTV / MJDesktop / admin)
                                               └── Cœur Rust
                                                   ├── SQLite (comptes, apps, catégories, réglages, journaux)
                                                   ├── IR : gpio-ir + ir-keytable (récepteur seul)
                                                   ├── Lancement d'apps natives et de raccourcis web
                                                   ├── Serveur HTTP local : admin LAN + API Majordome
                                                   └── Sonde serveur optionnel (mDNS + health check 30 s)
 Navigateur LAN ──────────────────────────────────────►┘
```

Une seule application, lancée par systemd, qui sert l'écran TV, le mode bureau et l'administration depuis le réseau local.

## Principes

- **Hors ligne d'abord** : tout fonctionne sans internet. Logos (Simple Icons, CC0) et ressources sont embarqués ; les actualités « Pour vous » sont mises en cache. Les services en ligne ne sont que des raccourcis optionnels.
- **Serveur optionnel** : le hub le cherche sur le réseau (ex. `serveur.local`). Ses fonctions sont des tuiles masquées si non configuré, rouges si injoignable, vertes si OK. Aucune donnée du hub n'est stockée sur le serveur.
- **Pas de contrôle d'alimentation TV/PS4** : c'est le rôle du Majordome.
- **Français par défaut**, anglais ensuite : chaque texte passe par une clé de traduction dès le début.

## Composants

| Couche | Choix | Raison |
|---|---|---|
| Application | Tauri 2 | Binaire léger, cœur natif pour IR, système et lancement d'apps |
| UI | Svelte, thèmes en variables CSS | 10 thèmes, transitions CSS, petits bundles |
| Données | SQLite | Un fichier, sauvegarde et migration simples |
| Affichage TV | Cage, pas d'environnement de bureau | Démarre directement sur MJTV |
| Comptes | Mot de passe local + OAuth Google / GitHub | Rôle admin, réglages par utilisateur, journal d'activité |
| Paquet | Image Raspberry Pi OS Lite 64 bits + services systemd | Pas de Docker en v1 ; un non-dev flashe et suit l'assistant |

## Points ouverts

- **Streaming DRM** : la webview de Tauri sous Linux (WebKitGTK) ne lit pas Widevine. Netflix / Disney+ devront s'ouvrir dans un navigateur lancé par MJQbe (Chromium), ce qui pèse sur la mémoire du Pi 4 2 Go.
- **Budget mémoire** sur Pi 4 2 Go (cible < 1,5 Go utilisés) à mesurer dès le premier build : zram 1 Go (zstd), `earlyoom`, une seule fenêtre de streaming à la fois, animations limitées à `transform` et `opacity`, réglage « animations légères » actif par défaut, jauge mémoire en mode supervision.

## Intégration Majordome

- MJQbe expose une petite API HTTPS (`mjqbe.local`, jeton par client, certificat épinglé côté ESP32) : ouvrir une app d'une liste fermée, pause/muet, lire l'état.
- Appairage dans l'assistant de premier démarrage (« Configurer un Majordome ? »), avec un code affiché sur la TV.
- Le hub ne doit pas être branché sur la multiprise coupée de la TV.

## Connexion Google

Google n'accepte les retours OAuth que sur `localhost` ou un vrai domaine en HTTPS. Prévoir un petit domaine et un tunnel (Tailscale ou Cloudflare Tunnel). GitHub est plus souple.
