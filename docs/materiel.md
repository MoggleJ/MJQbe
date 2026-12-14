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

## Développement

Pour l'instant MJQbe se développe sur le PC de Jade : aucun achat de matériel n'est nécessaire.

## Serveur (optionnel, versions suivantes)

Un petit PC fera office de serveur (piste : Lenovo M700 Tiny reconditionné, i5-6400T, 16 Go, 512 Go, ~250 €), sous Linux (Debian + Docker Compose). L'IA locale est pour une version bien plus tardive. MJQbe ne lui parle que par le réseau et fonctionne sans lui.
