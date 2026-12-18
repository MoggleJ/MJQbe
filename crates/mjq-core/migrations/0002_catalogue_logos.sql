-- Noms anglais et mots-clés des apps (#6). Les logos et couleurs du catalogue
-- d'exemple sont insérés par `db/seed.rs`.
-- `icon` : « brand:<clé> » (Simple Icons, CC0), « glyph:<clé> » (pictogramme
-- maison) ou « text:<lettres> » (repli, ex. « text:D+ »). Les tracés sont dans
-- le binaire (crates/mjq-core/src/catalog/logos.rs) : aucun accès internet.
ALTER TABLE apps ADD COLUMN name_en TEXT;
ALTER TABLE apps ADD COLUMN keywords TEXT NOT NULL DEFAULT '';
