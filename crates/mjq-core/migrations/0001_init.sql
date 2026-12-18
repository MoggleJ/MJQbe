-- Modèle de données v1 (docs/05-modele-donnees.md). Dates en UTC ISO 8601.
CREATE TABLE users (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,
  role TEXT NOT NULL CHECK (role IN ('admin','user','guest')),
  avatar_color TEXT NOT NULL DEFAULT '#4f8cff',
  created_at TEXT NOT NULL,
  disabled INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE user_auth (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  password_hash TEXT,
  pin_hash TEXT,
  failed_attempts INTEGER NOT NULL DEFAULT 0,
  lock_count INTEGER NOT NULL DEFAULT 0,
  locked_until TEXT
);
CREATE TABLE linked_identities (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  provider TEXT NOT NULL CHECK (provider IN ('google','github')),
  subject TEXT NOT NULL,
  email TEXT,
  linked_at TEXT NOT NULL,
  UNIQUE (provider, subject)
);
CREATE TABLE sessions (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  token_hash TEXT NOT NULL UNIQUE,
  client TEXT NOT NULL CHECK (client IN ('tv','lan')),
  user_agent TEXT,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);
CREATE TABLE default_categories (
  id TEXT PRIMARY KEY,
  name_fr TEXT NOT NULL,
  name_en TEXT NOT NULL,
  position INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE apps (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  type TEXT NOT NULL CHECK (type IN ('web','web-drm','native','server','system')),
  target TEXT NOT NULL,
  icon TEXT,
  bg TEXT,
  fg TEXT,
  default_category_id TEXT REFERENCES default_categories(id) ON DELETE SET NULL,
  enabled INTEGER NOT NULL DEFAULT 1,
  voice_openable INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE app_visibility (
  app_id TEXT NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
  role_or_user TEXT NOT NULL,
  PRIMARY KEY (app_id, role_or_user)
);
CREATE TABLE user_categories (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  position INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE user_app_category (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  app_id TEXT NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
  category_id TEXT REFERENCES user_categories(id) ON DELETE SET NULL,
  PRIMARY KEY (user_id, app_id)
);
CREATE TABLE favorites (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  app_id TEXT NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
  position INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (user_id, app_id)
);
CREATE TABLE user_settings (
  user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  theme TEXT NOT NULL DEFAULT 'nuit',
  icon_size TEXT NOT NULL DEFAULT 'm',
  text_size TEXT NOT NULL DEFAULT 'm',
  layout TEXT NOT NULL DEFAULT 'grid',
  animations INTEGER NOT NULL DEFAULT 1,
  language TEXT NOT NULL DEFAULT 'fr',
  time_format TEXT NOT NULL DEFAULT '24h'
);
CREATE TABLE system_settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
CREATE TABLE ir_profiles (
  id TEXT PRIMARY KEY,
  brand TEXT NOT NULL,
  protocol TEXT NOT NULL,
  address TEXT,
  keymap_json TEXT NOT NULL DEFAULT '{}',
  source TEXT NOT NULL CHECK (source IN ('preset','learned')),
  active INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX one_active_ir ON ir_profiles(active) WHERE active = 1;
CREATE TABLE usage_sessions (
  id TEXT PRIMARY KEY,
  user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  app_id TEXT,
  screen TEXT NOT NULL CHECK (screen IN ('tv','pc')),
  started_at TEXT NOT NULL,
  ended_at TEXT
);
CREATE TABLE news_sources (
  id TEXT PRIMARY KEY,
  app_id TEXT REFERENCES apps(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  url TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE news_items (
  id TEXT PRIMARY KEY,
  source_id TEXT REFERENCES news_sources(id) ON DELETE CASCADE,
  app_id TEXT,
  kind TEXT NOT NULL CHECK (kind IN ('new','live','old')),
  title TEXT NOT NULL,
  url TEXT,
  poster_path TEXT,
  published_at TEXT,
  fetched_at TEXT NOT NULL
);
CREATE TABLE activity_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  at TEXT NOT NULL,
  user_id TEXT,
  action TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  source TEXT NOT NULL CHECK (source IN ('mjtv','mjdesktop','lan','majordome','system'))
);
CREATE INDEX activity_log_at ON activity_log(at);
CREATE TABLE devices (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('ps4')),
  host_id TEXT,
  name TEXT NOT NULL,
  address TEXT,
  last_status TEXT,
  running_title_id TEXT,
  running_title_name TEXT,
  system_version TEXT,
  last_seen TEXT
);
CREATE TABLE device_update_checks (
  device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
  latest_version TEXT NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('sony','bundled','admin')),
  checked_at TEXT NOT NULL
);
CREATE TABLE integrations (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('majordome','server')),
  name TEXT NOT NULL,
  host TEXT,
  port INTEGER,
  token_hash TEXT,
  cert_fingerprint TEXT,
  paired_at TEXT,
  last_seen TEXT,
  status TEXT NOT NULL DEFAULT 'ok'
);
INSERT INTO system_settings(key,value) VALUES
  ('tv_watts','90'),('pc_watts','60'),('hub_watts','5'),('price_kwh','0.19'),
  ('co2_g_kwh','30'),('hostname','mjqbe'),('lan_access','1'),
  ('screen_sleep_min','30'),('timezone','Europe/Paris'),('wizard_done','0');
INSERT INTO default_categories(id,name_fr,name_en,position) VALUES
  ('streaming','Streaming','Streaming',0),
  ('musique','Musique','Music',1),
  ('outils','Outils','Tools',2),
  ('maison','Maison','Home',3);
