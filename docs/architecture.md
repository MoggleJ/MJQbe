# Architecture (v1)

> Proposée en décembre 2026. Rien n'est encore codé.

## Vue d'ensemble

```
 TV (HDMI)  ◄── Chromium kiosque (Cage) ◄── UI SvelteKit (build statique)
                                              │ HTTP/WebSocket local
 Navigateur LAN ─────────────────────────────►│
                                              ▼
                                   Backend Node.js (Fastify) + SQLite
                                   ├── CEC  : libcec / cec-client (TV, PS4)
                                   ├── IR   : gpio-ir + ir-keytable (récepteur seul)
                                   ├── Auth : mot de passe + OAuth Google / GitHub
                                   ├── API Majordome (HTTPS, jeton par client)
                                   └── Sonde serveur optionnel (mDNS + health check 30 s)
```

Un seul processus backend, un seul fichier SQLite, lancé par systemd. L'UI est la même application pour l'écran TV, le mode desktop et l'administration depuis le réseau local.

## Composants

| Couche | Choix | Raison |
|---|---|---|
| UI | SvelteKit (statique), thèmes en variables CSS | Bundles petits, 10 thèmes, transitions CSS |
| Affichage TV | Chromium kiosque sur Cage, pas d'environnement de bureau | Démarre directement sur MJQbe ; Chromium nécessaire pour les DRM web |
| Backend | Node.js + Fastify + SQLite, sans ORM | Un processus, une base, sauvegarde simple |
| i18n | Paraglide ou i18next, FR par défaut et en repli, EN | Chaque texte passe par une clé dès le début |
| Comptes | Better Auth (ou Auth.js) | Rôle admin, réglages par utilisateur, journal d'activité |
| Paquet | Image flashable Raspberry Pi OS Lite 64 bits + services systemd | Pas de Docker en v1, un non-dev flashe et suit l'assistant |

## Budget mémoire (Pi 4, 2 Go)

| Élément | Cible | Comment |
|---|---|---|
| Système (Pi OS Lite) | ~150 Mo | Bluetooth, impression et services inutiles désactivés |
| Backend | < 120 Mo | `--max-old-space-size=96` |
| Chromium + UI MJQbe | 250–350 Mo | Une fenêtre, un onglet, `--renderer-process-limit=2` |
| Site de streaming | 500–700 Mo | Remplace la page UI dans la même fenêtre, jamais un onglet en plus |
| zram | 1 Go compressé (zstd) | |
| Filet de sécurité | — | `earlyoom` ferme la page avant le gel, systemd relance l'accueil |

Règles UI : pages et icônes chargées à la demande, icônes WebP, animations limitées à `transform` et `opacity`, réglage « animations légères » actif par défaut, jauge mémoire dans le mode technique.

## Serveur optionnel

Le hub ne dépend jamais du serveur. Il le cherche sur le réseau (ex. `serveur.local`) avec un contrôle toutes les 30 s. Chaque fonction serveur (fichiers, portfolio, IA, supervision) est une tuile masquée ou grisée avec « Serveur non connecté » quand il est absent. Aucune donnée du hub n'est stockée sur le serveur.

## Intégration Majordome

- MJQbe expose une petite API HTTPS (`mjqbe.local`, jeton par client, certificat épinglé côté ESP32) : allumer/éteindre la TV, ouvrir une app d'une liste fermée, pause/muet, lire l'état.
- Quand le hub est allumé, le Majordome lui délègue l'alimentation TV et le muet (CEC) ; prise + IR restent son repli.
- Le hub ne doit pas être branché sur la multiprise coupée de la TV.

## Connexion Google

Google n'accepte les retours OAuth que sur `localhost` ou un vrai domaine en HTTPS. Prévoir un petit domaine et un tunnel (Tailscale ou Cloudflare Tunnel). GitHub est plus souple.
