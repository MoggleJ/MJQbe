//! Catalogue d'applications : lecture en base et conversion au format de
//! l'interface.
//!
//! Le JSON produit suit exactement le contrat de `ui/src/lib/catalog/types.ts`
//! (`Catalog`, `CatalogApp`, `CatalogCategory`, `AppLogo`). Les logos sont des
//! tracés SVG embarqués dans le binaire : tout s'affiche réseau coupé.
//! Schéma et données d'exemple : `db/` et `migrations/`.

pub mod logos;

use rusqlite::{Connection, Row};
use serde::{Deserialize, Serialize};

/// Texte traduit : une chaîne si elle est identique dans toutes les langues,
/// sinon `{ "fr": …, "en": … }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalizedText {
    Plain(String),
    Localized {
        fr: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        en: Option<String>,
    },
}

impl LocalizedText {
    fn from_columns(fr: String, en: Option<String>) -> Self {
        match en {
            Some(en) if en != fr => Self::Localized { fr, en: Some(en) },
            _ => Self::Plain(fr),
        }
    }

    /// Texte en français (langue par défaut).
    pub fn fr(&self) -> &str {
        match self {
            Self::Plain(s) => s,
            Self::Localized { fr, .. } => fr,
        }
    }
}

/// Type d'app. `native` est réservé à la v2 (APK, Waydroid).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppKind {
    /// Site web ouvert dans la WebView.
    Web,
    /// Site avec DRM (Netflix, Disney+, Spotify) : Chromium lancé à la demande.
    WebDrm,
    /// Service du serveur maison : masqué si le serveur n'est pas configuré.
    Server,
    /// Écran interne de MJQbe (`mjqbe://…`).
    System,
    /// Application installée (v2).
    Native,
}

impl AppKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::WebDrm => "web-drm",
            Self::Server => "server",
            Self::System => "system",
            Self::Native => "native",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [
            Self::Web,
            Self::WebDrm,
            Self::Server,
            Self::System,
            Self::Native,
        ]
        .into_iter()
        .find(|k| k.as_str() == s)
    }
}

/// Logo embarqué (tracé 24×24) ou lettres de repli.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum AppLogo {
    /// Tracé Simple Icons rempli.
    Brand {
        path: String,
        bg: String,
        fg: String,
    },
    /// Pictogramme au trait.
    Glyph {
        path: String,
        bg: String,
        fg: String,
    },
    /// Lettres (ex. « D+ »).
    Text {
        text: String,
        bg: String,
        fg: String,
    },
}

impl AppLogo {
    /// Résout un logo stocké en base. Une clé inconnue (logo retiré, base
    /// modifiée à la main) donne les initiales de l'app : jamais d'erreur.
    pub fn resolve(kind: &str, reference: &str, name: &str, bg: String, fg: String) -> Self {
        match kind {
            "brand" => {
                if let Some(b) = logos::brand(reference) {
                    return Self::Brand {
                        path: b.path.into(),
                        bg,
                        fg,
                    };
                }
            }
            "glyph" => {
                if let Some(path) = logos::glyph(reference) {
                    return Self::Glyph {
                        path: path.into(),
                        bg,
                        fg,
                    };
                }
            }
            "text" if !reference.trim().is_empty() => {
                return Self::Text {
                    text: reference.into(),
                    bg,
                    fg,
                };
            }
            _ => {}
        }
        Self::Text {
            text: monogram(name),
            bg,
            fg,
        }
    }
}

/// Initiales de repli : « Disney+ » → « D+ », « Prime Video » → « PV »,
/// « Météo » → « M ».
pub fn monogram(name: &str) -> String {
    let plus = name.trim_end().ends_with('+');
    let mut out: String = name
        .split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if plus {
        out.truncate(out.chars().next().map_or(0, char::len_utf8));
        out.push('+');
    }
    if out.is_empty() { "?".into() } else { out }
}

/// Application du catalogue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogApp {
    pub id: String,
    pub name: LocalizedText,
    pub kind: AppKind,
    pub url: String,
    pub category: Option<String>,
    pub logo: AppLogo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub requires_server: bool,
}

/// Catégorie globale (copiée pour chaque nouveau compte, #12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogCategory {
    pub id: String,
    pub name: LocalizedText,
    pub order: i64,
}

/// Catalogue complet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub apps: Vec<CatalogApp>,
    pub categories: Vec<CatalogCategory>,
}

/// Logo depuis la colonne `icon` (`brand:<clé>`, `glyph:<clé>`, `text:<lettres>`).
/// Valeur vide, inconnue ou couleurs absentes : repli sur les initiales, jamais
/// d'erreur.
fn logo_from_columns(
    icon: Option<&str>,
    name: &str,
    bg: Option<String>,
    fg: Option<String>,
) -> AppLogo {
    let bg = bg.unwrap_or_else(|| "#2A303A".into());
    let fg = fg.unwrap_or_else(|| "#FFFFFF".into());
    let (kind, reference) = icon.and_then(|i| i.split_once(':')).unwrap_or(("", ""));
    AppLogo::resolve(kind, reference, name, bg, fg)
}

const APP_COLUMNS: &str =
    "id, name, name_en, type, target, icon, bg, fg, default_category_id, keywords";

fn app_from_row(row: &Row<'_>) -> rusqlite::Result<CatalogApp> {
    let name: String = row.get(1)?;
    let type_str: String = row.get(3)?;
    let kind = AppKind::parse(&type_str).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            format!("type d'app inconnu : {type_str}").into(),
        )
    })?;
    let icon: Option<String> = row.get(5)?;
    let logo = logo_from_columns(icon.as_deref(), &name, row.get(6)?, row.get(7)?);
    let keywords: String = row.get(9)?;
    Ok(CatalogApp {
        id: row.get(0)?,
        name: LocalizedText::from_columns(name, row.get(2)?),
        kind,
        url: row.get(4)?,
        category: row.get(8)?,
        logo,
        keywords: keywords.split_whitespace().map(str::to_owned).collect(),
        requires_server: kind == AppKind::Server,
    })
}

/// Apps activées, dans l'ordre d'insertion (ordre d'affichage par défaut).
pub fn enabled_apps(conn: &Connection) -> rusqlite::Result<Vec<CatalogApp>> {
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT {APP_COLUMNS} FROM apps WHERE enabled = 1 ORDER BY rowid"
    ))?;
    stmt.query_map([], app_from_row)?.collect()
}

/// Une app par identifiant (activée ou non).
pub fn app(conn: &Connection, id: &str) -> rusqlite::Result<Option<CatalogApp>> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {APP_COLUMNS} FROM apps WHERE id = ?1"))?;
    let mut rows = stmt.query_map([id], app_from_row)?;
    rows.next().transpose()
}

/// Catégories globales, dans l'ordre.
pub fn categories(conn: &Connection) -> rusqlite::Result<Vec<CatalogCategory>> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, name_fr, name_en, position FROM default_categories ORDER BY position, id",
    )?;
    stmt.query_map([], |row| {
        Ok(CatalogCategory {
            id: row.get(0)?,
            name: LocalizedText::from_columns(row.get(1)?, row.get(2)?),
            order: row.get(3)?,
        })
    })?
    .collect()
}

/// Catalogue complet (apps activées + catégories).
pub fn load(conn: &Connection) -> rusqlite::Result<Catalog> {
    Ok(Catalog {
        apps: enabled_apps(conn)?,
        categories: categories(conn)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Db, seed_sample_catalog};

    fn seeded() -> Db {
        let db = Db::open_in_memory().unwrap();
        seed_sample_catalog(&db.conn()).unwrap();
        db
    }

    fn catalog() -> Catalog {
        load(&seeded().conn()).unwrap()
    }

    #[test]
    fn sample_catalog_is_complete() {
        let catalog = catalog();
        let ids: Vec<_> = catalog.apps.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "netflix",
                "youtube",
                "twitch",
                "disney-plus",
                "spotify",
                "navigateur",
                "meteo",
                "github",
                "jellyfin",
                "parametres"
            ]
        );
        let cats: Vec<_> = catalog.categories.iter().map(|c| c.id.as_str()).collect();
        for app in &catalog.apps {
            let cat = app.category.as_deref().expect("catégorie");
            assert!(cats.contains(&cat), "{} → {cat}", app.id);
        }
    }

    /// Critère de #6 : tous les logos sont embarqués (aucun repli imprévu).
    #[test]
    fn every_sample_logo_is_embedded() {
        for app in &catalog().apps {
            match &app.logo {
                AppLogo::Brand { path, .. } | AppLogo::Glyph { path, .. } => {
                    assert!(path.len() > 20, "{} : tracé vide", app.id);
                }
                AppLogo::Text { text, .. } => {
                    assert_eq!((app.id.as_str(), text.as_str()), ("disney-plus", "D+"))
                }
            }
        }
    }

    #[test]
    fn json_matches_ui_contract() {
        let db = seeded();
        let conn = db.conn();
        let netflix = serde_json::to_value(app(&conn, "netflix").unwrap().unwrap()).unwrap();
        assert_eq!(netflix["name"], "Netflix");
        assert_eq!(netflix["kind"], "web-drm");
        assert_eq!(netflix["url"], "https://www.netflix.com");
        assert_eq!(netflix["category"], "streaming");
        assert_eq!(netflix["logo"]["kind"], "brand");
        assert_eq!(netflix["logo"]["bg"], "#E50914");
        assert!(netflix.get("keywords").is_none());
        assert!(netflix.get("requiresServer").is_none());

        let browser = serde_json::to_value(app(&conn, "navigateur").unwrap()).unwrap();
        assert_eq!(
            browser["name"],
            serde_json::json!({"fr": "Navigateur", "en": "Browser"})
        );
        assert_eq!(browser["keywords"], serde_json::json!(["web", "internet"]));

        let jellyfin = serde_json::to_value(app(&conn, "jellyfin").unwrap()).unwrap();
        assert_eq!(jellyfin["requiresServer"], true);

        let disney = serde_json::to_value(app(&conn, "disney-plus").unwrap()).unwrap();
        assert_eq!(
            disney["logo"],
            serde_json::json!({"kind": "text", "text": "D+", "bg": "#0E2A6E", "fg": "#FFFFFF"})
        );

        let cats = serde_json::to_value(categories(&conn).unwrap()).unwrap();
        assert_eq!(
            cats[1],
            serde_json::json!({"id": "musique", "name": {"fr": "Musique", "en": "Music"}, "order": 1})
        );
    }

    #[test]
    fn disabled_apps_are_hidden_and_category_delete_keeps_apps() {
        let db = seeded();
        {
            let conn = db.conn();
            conn.execute("UPDATE apps SET enabled = 0 WHERE id = 'github'", [])
                .unwrap();
            conn.execute("DELETE FROM default_categories WHERE id = 'musique'", [])
                .unwrap();
        }
        let catalog = load(&db.conn()).unwrap();
        assert!(catalog.apps.iter().all(|a| a.id != "github"));
        let spotify = catalog.apps.iter().find(|a| a.id == "spotify").unwrap();
        assert_eq!(spotify.category, None);
    }

    #[test]
    fn missing_or_unknown_logo_falls_back_to_monogram() {
        let logo = logo_from_columns(None, "Prime Video", None, None);
        assert!(matches!(logo, AppLogo::Text { ref text, .. } if text == "PV"));
        let logo = logo_from_columns(Some("brand:absent"), "Arte", Some("#000000".into()), None);
        assert!(
            matches!(logo, AppLogo::Text { ref text, ref bg, .. } if text == "A" && bg == "#000000")
        );
    }

    #[test]
    fn monograms() {
        assert_eq!(monogram("Disney+"), "D+");
        assert_eq!(monogram("Apple TV+"), "A+");
        assert_eq!(monogram("Prime Video"), "PV");
        assert_eq!(monogram("météo"), "M");
        assert_eq!(monogram("  "), "?");
    }

    #[test]
    fn kinds_round_trip() {
        for k in ["web", "web-drm", "server", "system", "native"] {
            let kind = AppKind::parse(k).unwrap();
            assert_eq!(kind.as_str(), k);
            assert_eq!(serde_json::to_value(kind).unwrap(), k);
        }
        assert_eq!(AppKind::parse("apk"), None);
    }
}
