//! Catalogue d'exemple, inséré au premier lancement seulement.

use rusqlite::{Connection, params};

use super::DbResult;

/// (id, nom, type, adresse, catégorie, ouvrable à la voix)
const SAMPLE: &[(&str, &str, &str, &str, &str, bool)] = &[
    (
        "netflix",
        "Netflix",
        "web-drm",
        "https://www.netflix.com",
        "streaming",
        true,
    ),
    (
        "youtube",
        "YouTube",
        "web",
        "https://www.youtube.com/tv",
        "streaming",
        true,
    ),
    (
        "twitch",
        "Twitch",
        "web",
        "https://www.twitch.tv",
        "streaming",
        true,
    ),
    (
        "disney-plus",
        "Disney+",
        "web-drm",
        "https://www.disneyplus.com",
        "streaming",
        true,
    ),
    (
        "spotify",
        "Spotify",
        "web",
        "https://open.spotify.com",
        "musique",
        true,
    ),
    (
        "navigateur",
        "Navigateur",
        "web",
        "about:home",
        "outils",
        false,
    ),
    (
        "meteo",
        "Météo",
        "web",
        "https://www.meteofrance.com",
        "outils",
        false,
    ),
    (
        "github",
        "GitHub",
        "web",
        "https://github.com",
        "outils",
        false,
    ),
    (
        "jellyfin",
        "Jellyfin",
        "server",
        "http://jellyfin.local:8096",
        "maison",
        false,
    ),
    (
        "parametres",
        "Paramètres",
        "system",
        "mjqbe://settings",
        "outils",
        false,
    ),
];

/// Insère les apps d'exemple si la table `apps` est vide. Renvoie le nombre
/// d'apps ajoutées.
pub fn seed_sample_catalog(conn: &Connection) -> DbResult<usize> {
    let existing: i64 = conn.query_row("SELECT count(*) FROM apps", [], |r| r.get(0))?;
    if existing > 0 {
        return Ok(0);
    }
    for (id, name, kind, target, cat, voice) in SAMPLE {
        conn.execute(
            "INSERT INTO apps(id,name,type,target,default_category_id,voice_openable)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![id, name, kind, target, cat, voice],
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
