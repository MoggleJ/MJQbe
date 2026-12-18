# 14 · Fonctionnalités à ajouter au Majordome pour MJQbe

> Document de spécification côté Majordome. Le dépôt Majordome est en **lecture seule** pour ce projet : ce document décrit ce qu'il faut y ajouter, il ne le modifie pas. Base : [06-api-majordome.md](06-api-majordome.md) et [07-securite.md](07-securite.md). Les noms de champs YAML de Majordome (`skill.yaml`, `devices.yaml`) sont des **propositions** à adapter au format réel (voir « Choix temporaires »).

## 1. Vue d'ensemble

| # | Fonction Majordome | Phrase type (FR) | Appel MJQbe | Priorité |
| --- | --- | --- | --- | --- |
| F1 | Association (pairing) avec MJQbe | « Majordome, associe MJQbe » (ou depuis l'interface) | `POST /majordome/pair` | v1 |
| F2 | **Démarrer MJQbe** | « Majordome, démarre MJQbe » / « allume le hub » | prise du hub, puis `GET /state` pour vérifier | v1 |
| F3 | Ouvrir une app | « Majordome, ouvre YouTube » | `POST /apps/{id}/open` | v1 |
| F4 | Pause | « Majordome, pause » | `POST /media/pause` | v1 |
| F5 | Lecture | « Majordome, reprends la lecture » | `POST /media/play` | v1 |
| F6 | Retour à l'accueil | « Majordome, retour à l'accueil » | `POST /home` | v1 |
| F7 | Interroger l'état | « Majordome, qu'est-ce qui passe sur la télé ? » | `GET /state` | v1 |
| F8 | Liste des apps ouvrables (synchronisation) | automatique | `GET /apps` | v1 |
| F9 | Sécurité : jeton + certificat épinglé (+ mTLS) | (transparent) | tous | v1 |
| F10 | Gestion d'erreurs et hors ligne | « MJQbe ne répond pas » | tous | v1 |
| F11 | Éteindre proprement MJQbe | « Majordome, éteins MJQbe » | `POST /system/shutdown` (**à créer**) | v2 (opt-in) |
| F12 | Statut PS4 (mise à jour système) | « Y a-t-il une mise à jour PS4 ? » | `GET /state` champ `ps4` | v2 |

Hors périmètre MJQbe (reste dans le Majordome) : allumer/éteindre la TV et la PS4, couper le son de la TV, lumières, prises, mot d'éveil.

## 2. F2 · « Démarrer MJQbe »

Le hub étant un Raspberry Pi, il n'a pas de Wake-on-LAN. Trois situations, à tester dans cet ordre :

1. **Hub déjà allumé** (cas courant) : `GET /api/v1/majordome/state` répond. Le Majordome dit « MJQbe est déjà allumé » et, si l'utilisateur le veut, envoie `POST /home` pour afficher l'accueil.
2. **Hub éteint, alimenté par sa propre prise intelligente** (prise ESPHome gérée par le Majordome) : le Majordome coupe 5 s puis rétablit le courant (ou allume si éteinte), puis attend que le hub réponde. Démarrage d'un Pi : environ 30 à 60 s (à mesurer, jalon M7). Sondes : annonce mDNS `_mjqbe._tcp.local`, sinon TCP 8443, puis `GET /state` (200 = prêt). Délai maximal 120 s, sondage toutes les 5 s.
3. **Écran MJTV en veille** : si une sortie vidéo est coupée, c'est la TV (donc le Majordome) qui la rallume ; MJQbe n'y touche pas.

Règles :
- **La prise du hub ne doit jamais être sur la multiprise coupée avec la TV** (sinon « éteins la télé » éteint aussi le hub, et « allume MJQbe » dépend de la TV). Elle doit avoir sa propre prise dédiée, ou aucune si le hub reste alimenté en permanence.
- Couper le courant brutalement risque d'abîmer la carte SD : le redémarrage par la prise n'est utilisé que si le hub **ne répond plus** ; sinon, voir F11 (arrêt propre).
- Retour vocal : « Je démarre MJQbe, ça prend environ une minute », puis « MJQbe est prêt » ou « MJQbe ne répond toujours pas ».
- Optionnel : après démarrage réussi, ouvrir l'accueil (`POST /home`) ; la TV reste gérée par le Majordome.

Exemple `devices.yaml` (proposition) :

```yaml
devices:
  mjqbe_hub:
    type: http_service
    host: mjqbe.local
    port: 8443
    scheme: https
    cert_sha256: "AB:CD:…"        # reçu à l'association, stocké en NVS chiffrée
    token_ref: nvs:mjqbe_token    # jamais en clair dans le YAML
    power_plug: plug_hub          # prise ESPHome dédiée, PAS la multiprise TV
    boot_timeout_s: 120
  plug_hub:
    type: esphome_plug
    name: prise-hub
```

Exemple `skill.yaml` (proposition) :

```yaml
skill: mjqbe
language: fr
intents:
  - id: mjqbe_start
    phrases: ["démarre mjqbe", "allume mjqbe", "allume le hub", "lance mjqbe"]
    steps:
      - action: url_get
        device: mjqbe_hub
        path: /api/v1/majordome/state
        timeout_s: 3
        on_ok: { say: "MJQbe est déjà allumé." }
        on_error:
          - action: plug_cycle
            device: plug_hub
            off_s: 5
          - say: "Je démarre MJQbe, ça prend environ une minute."
          - action: wait_until
            device: mjqbe_hub
            path: /api/v1/majordome/state
            every_s: 5
            max_s: 120
            on_ok: { say: "MJQbe est prêt." }
            on_timeout: { say: "MJQbe ne répond toujours pas." }
```

## 3. F3 à F8 · Commandes de pilotage

Toutes utilisent l'action générique « appeler une URL » du Majordome, avec l'URL **construite depuis `devices.yaml`** (schéma, hôte, port) plus un chemin fixe du skill. Aucun paramètre libre.

```yaml
intents:
  - id: mjqbe_open_app
    phrases: ["ouvre {app}", "lance {app}", "mets {app}"]
    params:
      app: { type: closed_list, source: mjqbe_apps }   # liste synchronisée par F8
    steps:
      - action: url_post
        device: mjqbe_hub
        path: "/api/v1/majordome/apps/{app.id}/open"
        on_204: { say: "J'ouvre {app.name}." }
        on_202: { say: "J'ouvre {app.name}." }
        on_404: { say: "Je ne connais pas cette application." }
        on_403: { say: "{app.name} n'est pas autorisée à la voix." }
  - id: mjqbe_pause
    phrases: ["pause", "mets en pause", "stop la vidéo"]
    steps:
      - action: url_post
        device: mjqbe_hub
        path: /api/v1/majordome/media/pause
        on_409: { say: "Rien n'est en cours de lecture." }
  - id: mjqbe_play
    phrases: ["reprends la lecture", "play", "continue la vidéo"]
    steps:
      - action: url_post
        device: mjqbe_hub
        path: /api/v1/majordome/media/play
        on_409: { say: "Aucune application n'est ouverte." }
  - id: mjqbe_home
    phrases: ["retour à l'accueil", "va à l'accueil", "affiche l'accueil"]
    steps:
      - action: url_post
        device: mjqbe_hub
        path: /api/v1/majordome/home
  - id: mjqbe_state
    phrases: ["qu'est-ce qui passe sur la télé", "qu'est-ce qui est ouvert", "quel est l'état de mjqbe"]
    steps:
      - action: url_get
        device: mjqbe_hub
        path: /api/v1/majordome/state
        say_template: "state_fr"
```

Formules vocales de `GET /state` (champ `screen`, `app_id`, `playing`, `user`, `ps4`) :
- `screen=home` : « MJQbe est sur l'accueil, profil {user}. »
- `screen=app`, `playing=true` : « {app} est en lecture. »
- `screen=app`, `playing=false` : « {app} est ouverte, en pause. »
- `ps4.update_available=true` (v2) : « La PS4 a une mise à jour système disponible. »

**F8 · Liste fermée.** À l'association, puis à chaque démarrage du Majordome et toutes les 24 h, appel de `GET /apps`. Le Majordome met à jour sa liste fermée `mjqbe_apps` (id, nom, alias) en NVS. Une app retirée ou non « ouvrable à la voix » côté admin disparaît du vocabulaire. Les alias viennent de MJQbe (ex. « yt » → `youtube`) pour éviter un second référentiel. Si la liste est vide ou si MJQbe est injoignable, on garde la dernière liste connue.

## 4. F1 · Association (pairing)

1. L'utilisateur lance l'association dans MJQbe (assistant ou Paramètres › Majordome et serveur) : code à 6 chiffres valable 5 minutes affiché sur la TV.
2. Côté Majordome : « associe MJQbe », puis l'utilisateur dicte ou saisit le code (écran du BOX-3 ou voix chiffre par chiffre). Le Majordome trouve le hub par mDNS `_mjqbe._tcp.local` (TXT `v=1`) et appelle :

```http
POST https://mjqbe.local:8443/api/v1/majordome/pair
{"code":"482913","client_name":"Majordome salon"}
```

3. Réponse `{"token":"mjq_…","cert_sha256":"AB:CD:…","hub_name":"mjqbe","api_version":1}`. Le Majordome stocke **jeton et empreinte dans la NVS chiffrée**, jamais dans un fichier YAML.
4. Pendant le pairing seulement, le certificat n'est pas encore connu : le Majordome accepte l'empreinte renvoyée et demande à l'utilisateur de la confirmer (affichée aussi sur la TV : 8 premiers octets). C'est une confiance à la première utilisation (TOFU) vérifiée par l'humain.
5. Erreurs : 5 faux codes annulent le code ; code expiré → « Le code a expiré, relancez l'association sur MJQbe ». Dissociation côté MJQbe → le Majordome reçoit `401` et propose de se ré-associer.

## 5. F9 · Sécurité côté Majordome

- **Jeton Bearer** : `Authorization: Bearer mjq_…` sur chaque appel ; jamais journalisé ni lu à voix haute.
- **Certificat épinglé** : le Majordome vérifie que l'empreinte SHA-256 du certificat serveur égale celle enregistrée, sans chaîne de confiance publique. Un changement d'empreinte doit être **refusé** et signalé (« Le certificat de MJQbe a changé, confirmez sur la TV »), sauf renouvellement annoncé (voir ci-dessous).
- **PKI MJQbe (décision du 15/12)** : MJQbe devient sa propre autorité (certificats serveur renouvelés automatiquement, certificats client pour les navigateurs, mTLS). Conséquences pour le Majordome :
  1. Épingler la **clé publique de l'AC MJQbe** (ou l'empreinte de la CA) plutôt que le certificat feuille, pour survivre aux renouvellements automatiques. Les 2 modes sont à prévoir : `pin: leaf` (v1 simple) et `pin: ca`.
  2. mTLS : l'admin émet un **certificat client « Majordome »** ; le Majordome le stocke avec sa clé privée en NVS chiffrée et le présente à la connexion. Le jeton Bearer reste exigé (double facteur). Si mTLS est obligatoire côté hub, un appel sans certificat client est rejeté avant l'API.
  3. Point technique à valider : le client TLS de l'ESP32 (mbedTLS) gère le certificat client et l'épinglage de CA (voir questions).
- **Liste fermée** : ids d'apps issus de F8 uniquement ; les chemins sont des constantes du skill ; l'hôte vient de `devices.yaml`. Aucune URL ni commande dictée.
- **Débit** : au plus 10 requêtes/s (sinon `429`) ; le Majordome limite ses appels à 2/s et réessaie une seule fois après 1 s.
- **Réseau** : pas de Wi-Fi IoT dédié, donc toutes les liaisons sont chiffrées ; aucune requête HTTP en clair vers MJQbe.

## 6. F10 · Erreurs et hors ligne

| Situation | Détection | Réponse du Majordome |
| --- | --- | --- |
| Hub éteint ou réseau coupé | timeout 3 s / connexion refusée | « MJQbe ne répond pas. Voulez-vous que je le démarre ? » (propose F2) |
| `401` | jeton révoqué | « Je ne suis plus associé à MJQbe. » (propose F1) |
| `403` | app non autorisée à la voix | « Cette application n'est pas autorisée à la voix. » |
| `404` | id inconnu | « Je ne connais pas cette application. » puis resynchronisation F8 |
| `409` | rien à mettre en pause / lire | « Aucune application n'est en cours. » |
| `429` | trop de requêtes | attendre 1 s, une nouvelle tentative, sinon « MJQbe est occupé » |
| `5xx` / réponse incohérente | | « MJQbe a un problème, réessayez dans un instant. » + journal |
| Certificat différent | échec d'épinglage | refus, aucune donnée envoyée, message d'alerte |

Principes : jamais de blocage de la boucle vocale (timeout 3 s, un seul réessai) ; la commande dite à la TV (hors MJQbe) n'est jamais affectée par une panne de MJQbe ; si MJQbe n'est pas configuré dans le Majordome, les intents `mjqbe_*` sont désactivés (aucune erreur).

## 7. F11 · Arrêt propre (v2, opt-in)

Évite de couper la prise à chaud. À ajouter côté MJQbe (hors de la liste fermée v1, donc **désactivé par défaut**, à activer par l'admin) : `POST /api/v1/majordome/system/shutdown`. Séquence Majordome : appel, attente de la disparition du hub (max 60 s), puis coupure de la prise du hub. Phrase : « Majordome, éteins MJQbe ».

## 8. Ce que MJQbe doit fournir en plus (à créer côté MJQbe)

Constaté en lisant 06 : rien ne permet encore de savoir si le hub est prêt sans jeton. Propositions :
- `GET /api/v1/majordome/state` suffit comme sonde (200 = prêt) ; **pas** de point d'accès anonyme.
- Champ `ready` ou `boot_phase` dans `state` pendant le démarrage (optionnel).
- Lecture de l'empreinte d'AC et du renouvellement à venir (en-tête ou champ `cert_valid_until` dans `state`).
- Endpoint F11 (v2).

## 9. Choix temporaires et questions ouvertes

Choix temporaires (à confirmer par Jade) :
1. « Démarrer MJQbe » = prise dédiée au hub (cycle ou allumage) + sondage `state` ; aucun réveil à distance du Pi lui-même.
2. Champs YAML (`url_get`, `url_post`, `plug_cycle`, `wait_until`, `closed_list`, `say_template`) sont des noms **inventés** : le format réel de Majordome n'est pas encore fixé (dépôt sans code).
3. Épinglage de l'AC MJQbe privilégié à l'épinglage de la feuille, à cause du renouvellement automatique.
4. Arrêt propre repoussé en v2 et opt-in.
5. Confirmation de l'empreinte par l'humain au pairing (TOFU), faute d'AC publique.

Questions ouvertes :
- Le BOX-3 (ESP32-S3) gère-t-il mTLS (certificat client) et l'épinglage de CA avec sa pile TLS ? Mémoire disponible pour une 2e connexion TLS en plus d'ESPHome ?
- L'action « appeler une URL » du Majordome accepte-t-elle HTTPS avec épinglage et en-tête Bearer ? (déjà notée dans 10-risques)
- Y a-t-il une prise dédiée libre pour le hub, ou le hub reste-t-il alimenté en continu (alors F2 se limite au cas 1) ?
- Qui écrit le skill `mjqbe` : le dépôt Majordome (hors de ce projet) doit recevoir cette spécification.
- Saisie du code à 6 chiffres : écran du BOX-3, ou voix ?
- Aliases d'apps : MJQbe les fournit-il tous, ou le Majordome ajoute-t-il des surnoms locaux ?

## English summary

The Majordome (ESP32, repo read-only here) must gain an `mjqbe` skill with these features: **pairing** (6-digit on-screen code, bearer token + cert fingerprint stored in encrypted NVS, human-confirmed fingerprint on first use), **start MJQbe** (probe `GET /state`; if the hub is down, power-cycle the hub's own dedicated plug, never the TV strip, then poll up to 120 s), **open app** (closed list synced from `GET /apps`), **pause / play / home**, **query state** with French spoken templates, **security** (pinned cert or, preferably, pinned MJQbe CA because of auto-renewal, mTLS client cert from the MJQbe PKI plus bearer token, rate limits, no free parameters), and **error/offline handling** (timeouts 3 s, one retry, clear French messages, intents disabled when MJQbe is not configured). **Safe shutdown** (`POST /system/shutdown`) and PS4 update status are v2 and opt-in. YAML examples are proposals since Majordome's real skill format is not fixed. Open items: ESP32 mTLS capacity, URL action with HTTPS pinning, dedicated plug for the hub, who writes the skill.
