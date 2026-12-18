//! Catalogue d'exemple, inséré au premier lancement seulement.

use rusqlite::{Connection, params};

use super::DbResult;

/// Une app d'exemple. `icon` : `brand:<clé>`, `glyph:<clé>` ou `text:<lettres>`
/// (voir `catalog::logos`). `name_en` vide = même nom dans les deux langues.
struct Sample {
    id: &'static str,
    name: &'static str,
    name_en: Option<&'static str>,
    kind: &'static str,
    target: &'static str,
    icon: &'static str,
    bg: &'static str,
    fg: &'static str,
    category: &'static str,
    keywords: &'static str,
}

/// Apps ouvrables à la voix par défaut (Majordome).
const VOICE_OPENABLE: &[&str] = &["netflix", "youtube", "twitch", "disney-plus", "spotify"];

const fn app(
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    target: &'static str,
    category: &'static str,
    icon: &'static str,
    (bg, fg): (&'static str, &'static str),
) -> Sample {
    Sample {
        id,
        name,
        name_en: None,
        kind,
        target,
        icon,
        bg,
        fg,
        category,
        keywords: "",
    }
}

const WHITE: &str = "#FFFFFF";

const SAMPLE: &[Sample] = &[
    app(
        "netflix",
        "Netflix",
        "web-drm",
        "https://www.netflix.com",
        "streaming",
        "brand:netflix",
        ("#E50914", WHITE),
    ),
    app(
        "youtube",
        "YouTube",
        "web",
        "https://www.youtube.com/tv",
        "streaming",
        "brand:youtube",
        ("#FF0000", WHITE),
    ),
    app(
        "twitch",
        "Twitch",
        "web",
        "https://www.twitch.tv",
        "streaming",
        "brand:twitch",
        ("#9146FF", WHITE),
    ),
    Sample {
        keywords: "disney",
        ..app(
            "disney-plus",
            "Disney+",
            "web-drm",
            "https://www.disneyplus.com",
            "streaming",
            "text:D+",
            ("#0E2A6E", WHITE),
        )
    },
    app(
        "spotify",
        "Spotify",
        "web",
        "https://open.spotify.com",
        "musique",
        "brand:spotify",
        ("#1ED760", "#000000"),
    ),
    Sample {
        name_en: Some("Browser"),
        keywords: "web internet",
        ..app(
            "navigateur",
            "Navigateur",
            "web",
            "about:home",
            "outils",
            "glyph:globe",
            ("#1B2A33", "#7FD3F0"),
        )
    },
    Sample {
        name_en: Some("Weather"),
        ..app(
            "meteo",
            "Météo",
            "web",
            "https://www.meteofrance.com",
            "outils",
            "glyph:weather",
            ("#2A2A18", "#F0DD7F"),
        )
    },
    app(
        "github",
        "GitHub",
        "web",
        "https://github.com",
        "outils",
        "brand:github",
        ("#2D333B", WHITE),
    ),
    app(
        "jellyfin",
        "Jellyfin",
        "server",
        "http://jellyfin.local:8096",
        "maison",
        "brand:jellyfin",
        ("#00A4DC", WHITE),
    ),
    Sample {
        name_en: Some("Settings"),
        ..app(
            "parametres",
            "Paramètres",
            "system",
            "mjqbe://settings",
            "outils",
            "glyph:gear",
            ("#2A303A", "#C5CCD8"),
        )
    },
];

/// Insère les apps d'exemple si la table `apps` est vide. Renvoie le nombre
/// d'apps ajoutées.
pub fn seed_sample_catalog(conn: &Connection) -> DbResult<usize> {
    let existing: i64 = conn.query_row("SELECT count(*) FROM apps", [], |r| r.get(0))?;
    if existing > 0 {
        return Ok(0);
    }
    for a in SAMPLE {
        conn.execute(
            "INSERT INTO apps(id,name,name_en,type,target,icon,bg,fg,default_category_id,keywords,voice_openable)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                a.id, a.name, a.name_en, a.kind, a.target, a.icon, a.bg, a.fg, a.category,
                a.keywords,
                VOICE_OPENABLE.contains(&a.id)
            ],
        )?;
    }
    Ok(SAMPLE.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn seeds_once() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(seed_sample_catalog(&db.conn()).unwrap(), 10);
        assert_eq!(seed_sample_catalog(&db.conn()).unwrap(), 0);
    }
}
