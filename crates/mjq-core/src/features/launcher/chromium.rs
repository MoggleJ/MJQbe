//! Ligne de commande et extension de Chromium en mode kiosque.

use std::io;
use std::path::Path;

/// Noms possibles du binaire, par ordre de préférence.
pub const CHROMIUM_NAMES: &[&str] = &["chromium", "chromium-browser", "google-chrome-stable"];

const MANIFEST: &str = include_str!("extension/manifest.json");
const CONTENT: &str = include_str!("extension/content.js");
const BACKGROUND: &str = include_str!("extension/background.js");

/// Écrit l'extension « touche Accueil » dans `dir` (créé au besoin).
pub fn install_extension(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("manifest.json"), MANIFEST)?;
    std::fs::write(dir.join("content.js"), CONTENT)?;
    std::fs::write(dir.join("background.js"), BACKGROUND)
}

/// Arguments de Chromium : kiosque, profil dédié, extension, sobre en mémoire.
pub fn chromium_args(url: &str, profile: &Path, extension: &Path, wayland: bool) -> Vec<String> {
    let mut args = vec![
        "--kiosk".to_owned(),
        format!("--user-data-dir={}", profile.display()),
        format!("--load-extension={}", extension.display()),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--noerrdialogs".into(),
        "--disable-infobars".into(),
        "--disable-translate".into(),
        "--disable-background-networking".into(),
        "--password-store=basic".into(),
        "--autoplay-policy=no-user-gesture-required".into(),
        // Pi 4 2 Go : peu de processus de rendu, cache disque borné.
        "--renderer-process-limit=2".into(),
        "--disk-cache-size=67108864".into(),
    ];
    if wayland {
        args.push("--ozone-platform=wayland".into());
    }
    // `--` : l'adresse n'est jamais prise pour une option.
    args.push("--".into());
    args.push(url.to_owned());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_are_kiosk_with_extension_and_url_last() {
        let a = chromium_args(
            "https://www.youtube.com/tv",
            Path::new("/p"),
            Path::new("/e"),
            true,
        );
        assert!(a.contains(&"--kiosk".to_owned()));
        assert!(a.contains(&"--user-data-dir=/p".to_owned()));
        assert!(a.contains(&"--load-extension=/e".to_owned()));
        assert!(a.contains(&"--ozone-platform=wayland".to_owned()));
        assert_eq!(&a[a.len() - 2..], ["--", "https://www.youtube.com/tv"]);
        let no_wayland = chromium_args("https://x.fr", Path::new("/p"), Path::new("/e"), false);
        assert!(!no_wayland.iter().any(|x| x.contains("ozone")));
    }

    #[test]
    fn extension_is_written() {
        let dir = std::env::temp_dir().join(format!("mjqbe-ext-test-{}", std::process::id()));
        install_extension(&dir).unwrap();
        for f in ["manifest.json", "content.js", "background.js"] {
            assert!(dir.join(f).is_file(), "{f} manquant");
        }
        let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        assert!(manifest.contains("\"manifest_version\": 3"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
