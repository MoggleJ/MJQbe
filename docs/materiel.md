# Matériel

Prix approximatifs en USD, décembre 2026 (hausse des prix de la RAM en 2026).

## Hub v1

| Pièce | Rôle | Prix |
|---|---|---|
| Raspberry Pi 4, 2 Go | Le hub | ~65 $ (0 $ si déjà possédé) |
| Boîtier ventilé + alim officielle 15 W USB-C | Refroidissement, alimentation stable | ~20 $ |
| SSD USB 3, 128–256 Go (ou microSD A2) | Plus rapide et fiable qu'une carte SD | ~40 $ |
| Récepteur IR 38 kHz (TSOP38238) | N'importe quelle télécommande TV pilote MJQbe | ~3 $ |
| **Total** | | **~130 $** |

Système : **Raspberry Pi OS Lite 64 bits** (Debian, sans bureau).

## Évolution

Si le Pi 4 2 Go ne tient pas : passage direct au **Raspberry Pi 5 8 Go** (~210 $ en kit), qui ouvre aussi les APK via Waydroid en v2. Même image, même code : on reflashe le SSD et on restaure le fichier SQLite.

## Serveur (optionnel, plus tard)

| Option | Pour | Prix |
|---|---|---|
| **UGREEN DXP2800** (Intel N100, 8 Go, 2 baies) | Stockage, sauvegardes, apps Docker, portfolio | ~380 $ sans disques |
| Mini-PC Ryzen 7 8845HS, 32 Go | Apps + IA locale 7B–14B | ~935 $ |

Le serveur tourne sous l'OS d'UGREEN (UGOS Pro, avec Docker) ou un Linux Debian + Docker Compose. MJQbe ne lui parle que par le réseau.
