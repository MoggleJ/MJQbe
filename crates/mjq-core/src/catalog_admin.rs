//! Gestion admin du catalogue d'applications et des catégories par défaut
//! (la lecture pour l'interface est dans `catalog`).
//! Les apps web n'acceptent que des URL http(s) enregistrées par l'admin ;
//! les apps natives sont un tableau d'arguments exécuté sans shell.

use std::sync::Arc;

use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::accounts::{Role, User, random_hex};
use crate::db::Db;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CatalogError {
    #[error("introuvable")]
    NotFound,
    #[error("donnée invalide : {0}")]
    Invalid(&'static str),
    #[error("identifiant déjà utilisé")]
    Duplicate,
    #[error("erreur interne : {0}")]
    Internal(String),
}

impl From<rusqlite::Error> for CatalogError {
    fn from(e: rusqlite::Error) -> Self {
        match &e {
            rusqlite::Error::SqliteFailure(f, _)
                if f.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                CatalogError::Duplicate
            }
            _ => CatalogError::Internal(e.to_string()),
        }
    }
}

pub type CatalogResult<T> = Result<T, CatalogError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    /// `web`, `web-drm`, `native`, `server` ou `system`.
    #[serde(rename = "type")]
    pub kind: String,
    /// URL (web) ou commande JSON `["prog","arg"]` (native).
    pub target: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub bg: Option<String>,
    #[serde(default)]
    pub fg: Option<String>,
    #[serde(default)]
    pub default_category_id: Option<String>,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub voice_openable: bool,
    /// Vide = visible pour tous. Sinon rôles (`admin`,`user`,`guest`) ou ids d'utilisateurs.
    #[serde(default)]
    pub visible_to: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DefaultCategory {
    pub id: String,
    pub name_fr: String,
    pub name_en: String,
    pub position: i64,
}

fn yes() -> bool {
    true
}

const KINDS: &[&str] = &["web", "web-drm", "native", "server", "system"];

fn validate(app: &App) -> CatalogResult<()> {
    let id_ok = !app.id.is_empty()
        && app.id.len() <= 40
        && app
            .id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !id_ok {
        return Err(CatalogError::Invalid("identifiant (a-z, 0-9, -)"));
    }
    if app.name.trim().is_empty() || app.name.chars().count() > 60 {
        return Err(CatalogError::Invalid("nom"));
    }
    if !KINDS.contains(&app.kind.as_str()) {
        return Err(CatalogError::Invalid("type"));
    }
    match app.kind.as_str() {
        "web" | "web-drm" | "server" => {
            let t = app.target.as_str();
            if !(t.starts_with("http://") || t.starts_with("https://"))
                || t.contains(char::is_whitespace)
            {
                return Err(CatalogError::Invalid("adresse http(s)"));
            }
        }
        "native" => {
            let argv: Result<Vec<String>, _> = serde_json::from_str(&app.target);
            match argv {
                Ok(v) if !v.is_empty() && !v[0].is_empty() => {}
                _ => return Err(CatalogError::Invalid("commande (tableau JSON d'arguments)")),
            }
        }
        _ => {
            if app.target.trim().is_empty() {
                return Err(CatalogError::Invalid("adresse"));
            }
        }
    }
    Ok(())
}

#[derive(Clone)]
pub struct CatalogAdmin {
    db: Arc<Db>,
}

const APP_SELECT: &str =
    "SELECT id,name,type,target,icon,bg,fg,default_category_id,enabled,voice_openable FROM apps";

fn row_to_app(r: &Row<'_>) -> rusqlite::Result<App> {
    Ok(App {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        target: r.get(3)?,
        icon: r.get(4)?,
        bg: r.get(5)?,
        fg: r.get(6)?,
        default_category_id: r.get(7)?,
        enabled: r.get(8)?,
        voice_openable: r.get(9)?,
        visible_to: Vec::new(),
    })
}

impl CatalogAdmin {
    pub fn new(db: Arc<Db>) -> Self {
        Self { db }
    }

    fn with_visibility(&self, mut apps: Vec<App>) -> CatalogResult<Vec<App>> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare("SELECT role_or_user FROM app_visibility WHERE app_id=?1")?;
        for a in &mut apps {
            a.visible_to = stmt
                .query_map([&a.id], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            a.visible_to.sort();
        }
        Ok(apps)
    }

    /// Toutes les apps (vue admin).
    pub fn list_all(&self) -> CatalogResult<Vec<App>> {
        let apps = {
            let conn = self.db.conn();
            let mut stmt = conn.prepare(&format!("{APP_SELECT} ORDER BY name COLLATE NOCASE"))?;
            stmt.query_map([], row_to_app)?
                .collect::<Result<Vec<_>, _>>()?
        };
        self.with_visibility(apps)
    }

    pub fn get(&self, id: &str) -> CatalogResult<App> {
        let app = self
            .db
            .conn()
            .query_row(&format!("{APP_SELECT} WHERE id=?1"), [id], row_to_app)
            .optional()?
            .ok_or(CatalogError::NotFound)?;
        Ok(self.with_visibility(vec![app])?.remove(0))
    }

    /// Apps activées et visibles pour cet utilisateur.
    pub fn list_for_user(&self, user: &User) -> CatalogResult<Vec<App>> {
        Ok(self
            .list_all()?
            .into_iter()
            .filter(|a| a.enabled && visible(a, user))
            .collect())
    }

    /// Apps que le Majordome peut ouvrir : activées, marquées « ouvrable à la
    /// voix » et visibles pour tous.
    pub fn voice_openable(&self) -> CatalogResult<Vec<App>> {
        Ok(self
            .list_all()?
            .into_iter()
            .filter(|a| a.enabled && a.voice_openable && a.visible_to.is_empty())
            .collect())
    }

    pub fn create(&self, app: &App) -> CatalogResult<App> {
        validate(app)?;
        self.write(app, true)?;
        self.get(&app.id)
    }

    pub fn update(&self, app: &App) -> CatalogResult<App> {
        validate(app)?;
        self.get(&app.id)?;
        self.write(app, false)?;
        self.get(&app.id)
    }

    fn write(&self, app: &App, insert: bool) -> CatalogResult<()> {
        let mut conn = self.db.conn();
        let tx = conn.transaction()?;
        if insert {
            tx.execute(
                "INSERT INTO apps(id,name,type,target,icon,bg,fg,default_category_id,enabled,voice_openable)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![app.id, app.name.trim(), app.kind, app.target, app.icon, app.bg, app.fg,
                    app.default_category_id, app.enabled, app.voice_openable],
            )?;
        } else {
            tx.execute(
                "UPDATE apps SET name=?2,type=?3,target=?4,icon=?5,bg=?6,fg=?7,
                 default_category_id=?8,enabled=?9,voice_openable=?10 WHERE id=?1",
                params![
                    app.id,
                    app.name.trim(),
                    app.kind,
                    app.target,
                    app.icon,
                    app.bg,
                    app.fg,
                    app.default_category_id,
                    app.enabled,
                    app.voice_openable
                ],
            )?;
            tx.execute("DELETE FROM app_visibility WHERE app_id=?1", [&app.id])?;
        }
        for v in &app.visible_to {
            tx.execute(
                "INSERT OR IGNORE INTO app_visibility(app_id,role_or_user) VALUES (?1,?2)",
                params![app.id, v],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Supprime l'app : favoris et liens de catégorie partent avec, l'historique
    /// d'usage reste.
    pub fn delete(&self, id: &str) -> CatalogResult<()> {
        let n = self
            .db
            .conn()
            .execute("DELETE FROM apps WHERE id=?1", [id])?;
        if n == 0 {
            Err(CatalogError::NotFound)
        } else {
            Ok(())
        }
    }

    // ----- Catégories par défaut -----

    pub fn list_categories(&self) -> CatalogResult<Vec<DefaultCategory>> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare(
            "SELECT id,name_fr,name_en,position FROM default_categories ORDER BY position,id",
        )?;
        Ok(stmt
            .query_map([], |r| {
                Ok(DefaultCategory {
                    id: r.get(0)?,
                    name_fr: r.get(1)?,
                    name_en: r.get(2)?,
                    position: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    pub fn create_category(&self, name_fr: &str, name_en: &str) -> CatalogResult<DefaultCategory> {
        if name_fr.trim().is_empty() || name_en.trim().is_empty() {
            return Err(CatalogError::Invalid("nom"));
        }
        let id = format!("cat_{}", random_hex(4));
        self.db.conn().execute(
            "INSERT INTO default_categories(id,name_fr,name_en,position)
             VALUES (?1,?2,?3,(SELECT COALESCE(MAX(position)+1,0) FROM default_categories))",
            params![id, name_fr.trim(), name_en.trim()],
        )?;
        self.list_categories()?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or(CatalogError::NotFound)
    }

    pub fn update_category(
        &self,
        id: &str,
        name_fr: &str,
        name_en: &str,
        position: i64,
    ) -> CatalogResult<()> {
        if name_fr.trim().is_empty() || name_en.trim().is_empty() {
            return Err(CatalogError::Invalid("nom"));
        }
        let n = self.db.conn().execute(
            "UPDATE default_categories SET name_fr=?2,name_en=?3,position=?4 WHERE id=?1",
            params![id, name_fr.trim(), name_en.trim(), position],
        )?;
        if n == 0 {
            Err(CatalogError::NotFound)
        } else {
            Ok(())
        }
    }

    /// Les apps de cette catégorie passent à « sans catégorie » ; les copies
    /// déjà faites chez les utilisateurs ne bougent pas.
    pub fn delete_category(&self, id: &str) -> CatalogResult<()> {
        let n = self
            .db
            .conn()
            .execute("DELETE FROM default_categories WHERE id=?1", [id])?;
        if n == 0 {
            Err(CatalogError::NotFound)
        } else {
            Ok(())
        }
    }
}

fn visible(app: &App, user: &User) -> bool {
    if app.visible_to.is_empty() || user.role == Role::Admin {
        return true;
    }
    app.visible_to
        .iter()
        .any(|v| v == user.role.as_str() || *v == user.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::{Accounts, NewUser};
    use crate::activity::ActivityLog;
    use crate::clock::Clock;
    use crate::db::seed_sample_catalog;

    fn setup() -> (CatalogAdmin, Accounts) {
        let db = Arc::new(Db::open_in_memory().unwrap());
        seed_sample_catalog(&db.conn()).unwrap();
        let clock = Clock::system();
        let log = ActivityLog::new(db.clone(), clock.clone());
        (CatalogAdmin::new(db.clone()), Accounts::new(db, clock, log))
    }

    fn web(id: &str) -> App {
        App {
            id: id.into(),
            name: "Mon site".into(),
            kind: "web".into(),
            target: "https://exemple.fr".into(),
            icon: None,
            bg: None,
            fg: None,
            default_category_id: Some("outils".into()),
            enabled: true,
            voice_openable: false,
            visible_to: vec![],
        }
    }

    fn user(acc: &Accounts, name: &str) -> User {
        acc.create_user(
            &NewUser {
                name,
                role: Role::User,
                password: None,
                pin: None,
            },
            None,
        )
        .unwrap()
    }

    #[test]
    fn admin_adds_app_visible_to_allowed_users_only() {
        let (cat, acc) = setup();
        let a = user(&acc, "A");
        let b = user(&acc, "B");
        let mut app = web("mon-site");
        app.visible_to = vec![a.id.clone()];
        cat.create(&app).unwrap();
        let ids = |u: &User| -> Vec<String> {
            cat.list_for_user(u)
                .unwrap()
                .into_iter()
                .map(|x| x.id)
                .collect()
        };
        assert!(ids(&a).contains(&"mon-site".to_string()));
        assert!(!ids(&b).contains(&"mon-site".to_string()));
    }

    #[test]
    fn disabled_app_is_hidden() {
        let (cat, acc) = setup();
        let a = user(&acc, "A");
        let mut app = cat.get("netflix").unwrap();
        app.enabled = false;
        cat.update(&app).unwrap();
        assert!(
            !cat.list_for_user(&a)
                .unwrap()
                .iter()
                .any(|x| x.id == "netflix")
        );
    }

    #[test]
    fn validation_rejects_bad_input() {
        let (cat, _) = setup();
        let mut a = web("x");
        a.target = "javascript:alert(1)".into();
        assert!(matches!(cat.create(&a), Err(CatalogError::Invalid(_))));
        let mut a = web("X Y");
        a.target = "https://ok.fr".into();
        assert!(matches!(cat.create(&a), Err(CatalogError::Invalid(_))));
        let mut a = web("nat");
        a.kind = "native".into();
        a.target = "kodi --fullscreen".into();
        assert!(matches!(cat.create(&a), Err(CatalogError::Invalid(_))));
        a.target = r#"["kodi","--fullscreen"]"#.into();
        assert!(cat.create(&a).is_ok());
        assert_eq!(cat.create(&a), Err(CatalogError::Duplicate));
    }

    #[test]
    fn voice_list_is_closed() {
        let (cat, _) = setup();
        let ids: Vec<_> = cat
            .voice_openable()
            .unwrap()
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert!(ids.contains(&"youtube".to_string()));
        assert!(!ids.contains(&"github".to_string()));
        let mut yt = cat.get("youtube").unwrap();
        yt.visible_to = vec!["admin".into()];
        cat.update(&yt).unwrap();
        assert!(
            !cat.voice_openable()
                .unwrap()
                .iter()
                .any(|a| a.id == "youtube")
        );
    }

    #[test]
    fn category_crud() {
        let (cat, _) = setup();
        let c = cat.create_category("Jeux", "Games").unwrap();
        assert_eq!(cat.list_categories().unwrap().len(), 5);
        cat.update_category(&c.id, "Jeux vidéo", "Video games", 9)
            .unwrap();
        cat.delete_category(&c.id).unwrap();
        assert_eq!(cat.delete_category(&c.id), Err(CatalogError::NotFound));
    }

    #[test]
    fn delete_app() {
        let (cat, _) = setup();
        cat.delete("github").unwrap();
        assert_eq!(cat.get("github"), Err(CatalogError::NotFound));
    }
}
