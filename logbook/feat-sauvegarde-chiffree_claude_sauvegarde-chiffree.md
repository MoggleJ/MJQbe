# Log Book · feat/sauvegarde-chiffree

- **Projet** : MJQbe · **Branche** : `feat/sauvegarde-chiffree` (depuis `dev`) · **Auteur** : Claude · **Créé le** : 2026-12-19
- **Issue** : #34 (suite de la PR #68) · **Décision de Jade (2026-12-19)** : « Chiffrer oui », le fichier de sauvegarde est chiffré.
- **Objectif** : sauvegarde protégée par mot de passe (le fichier contient les empreintes de mots de passe et les jetons).
- **Composants** : `mjq-core/src/db/backup.rs` (+ nouveau `backup_crypto.rs`), `Cargo.toml` (chacha20poly1305).

## Journal

### 2026-12-19 · conception
- **Format** : `MJQBK1` (6 octets) + sel Argon2id (16) + nonce (12) + texte chiffré ChaCha20-Poly1305 (authentifié, en-tête lié comme données associées). Clé dérivée du mot de passe par Argon2id (19 Mio, 2 passes : même réglage que les mots de passe, supportable sur le Pi 4 2 Go).
- **Choix** : ChaCha20-Poly1305 (rapide sans instruction AES, cas du Pi). Mot de passe d'au moins 8 caractères. Mot de passe faux ou fichier modifié : même erreur (on ne distingue pas). Le clair ne passe que par un fichier temporaire en mode 0600 supprimé aussitôt (le VACUUM INTO écrit dans un fichier).
- **Les sauvegardes non chiffrées** (`backup_to`/`restore_from`) restent des fonctions internes pour les tests ; l'API publique destinée à l'admin sera chiffrée.
