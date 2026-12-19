# Log Book · test/pki-navigateurs

- **Branche** : `test/pki-navigateurs` (depuis `dev`) · **Agent** : Claude (fil PKI) · **Créé le** : 2026-12-19
- **Objectif** : essayer la PKI avec de vrais navigateurs (demande de Jade : Firefox, Chrome, Explorer).
- **Travail** : exemple `crates/mjq-api/examples/serve_tls.rs`, script `scripts/test-navigateurs.mjs`.
- **Résultats** : Chromium OK (12 contrôles). Firefox : navigateur absent du conteneur, non testé. Windows/Edge : non testé.
- **Piège trouvé** : l'écran du hub (127.0.0.1) est dispensé de certificat, donc l'essai doit passer par l'adresse réseau ; le proxy sortant du conteneur coupait les navigations de page vers cette adresse (réglé avec `NO_PROXY`). Aucun défaut du hub.
- **Réponses de Jade** : phrase de secours sur papier (P-Q1) ; navigateurs Firefox, Chrome, Explorer (P-Q3).
