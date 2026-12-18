//! Keymaps au format TOML de `ir-keytable` (v4l-utils, `rc_keymaps/*.toml`).
//!
//! ```toml
//! [[protocols]]
//! name = "samsung"
//! protocol = "nec"
//! variant = "necx"
//! [protocols.scancodes]
//! 0x070760 = "KEY_UP"
//! ```

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;

/// Correspondance nom de protocole noyau (`ir-keytable -t`, sysfs) ↔ couple
/// `protocol`/`variant` des fichiers TOML.
const PROTOCOLS: &[(&str, &str, Option<&str>)] = &[
    ("nec", "nec", Some("nec")),
    ("necx", "nec", Some("necx")),
    ("nec32", "nec", Some("nec32")),
    ("rc-5", "rc5", Some("rc5")),
    ("rc-5x-20", "rc5", Some("rc5x_20")),
    ("rc-5-sz", "rc5", Some("rc5_sz")),
    ("rc-6-0", "rc6", Some("rc6_0")),
    ("rc-6-6a-20", "rc6", Some("rc6_6a_20")),
    ("rc-6-6a-24", "rc6", Some("rc6_6a_24")),
    ("rc-6-6a-32", "rc6", Some("rc6_6a_32")),
    ("rc-6-mce", "rc6", Some("rc6_mce")),
    ("sony-12", "sony", Some("sony12")),
    ("sony-15", "sony", Some("sony15")),
    ("sony-20", "sony", Some("sony20")),
    ("jvc", "jvc", None),
    ("sanyo", "sanyo", None),
    ("sharp", "sharp", None),
    ("xmp", "xmp", None),
    ("rc-mm-12", "rc-mm", Some("rc-mm-12")),
    ("rc-mm-24", "rc-mm", Some("rc-mm-24")),
    ("rc-mm-32", "rc-mm", Some("rc-mm-32")),
    ("imon", "imon", None),
];

/// Variante par défaut quand un fichier TOML n'en donne pas.
const DEFAULT_VARIANT: &[(&str, &str)] = &[
    ("nec", "nec"),
    ("rc5", "rc-5"),
    ("rc6", "rc-6-0"),
    ("sony", "sony-12"),
    ("rc-mm", "rc-mm-32"),
];

/// Une keymap pour un seul protocole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Keymap {
    pub name: String,
    /// Nom de protocole noyau (`necx`, `rc-6-0`…).
    pub protocol: String,
    /// Scancode → code de touche Linux (`KEY_UP`…).
    pub scancodes: BTreeMap<u32, String>,
}

impl Keymap {
    /// Lit un fichier `rc_keymaps` (une keymap par section `[[protocols]]`).
    pub fn parse_toml(text: &str) -> Result<Vec<Keymap>, String> {
        let value: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let sections = value
            .get("protocols")
            .and_then(|p| p.as_array())
            .ok_or("section [[protocols]] absente")?;
        let mut out = Vec::new();
        for section in sections {
            let Some(table) = section.as_table() else {
                continue;
            };
            let name = table
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("sans nom");
            let Some(protocol) = table.get("protocol").and_then(|v| v.as_str()) else {
                continue;
            };
            let variant = table.get("variant").and_then(|v| v.as_str());
            let Some(kernel) = kernel_name(protocol, variant) else {
                continue;
            };
            let mut scancodes = BTreeMap::new();
            if let Some(codes) = table.get("scancodes").and_then(|v| v.as_table()) {
                for (code, key) in codes {
                    if let (Some(code), Some(key)) = (parse_hex(code), key.as_str()) {
                        scancodes.insert(code, key.to_owned());
                    }
                }
            }
            out.push(Keymap {
                name: name.to_owned(),
                protocol: kernel,
                scancodes,
            });
        }
        Ok(out)
    }

    /// Sérialise au format lu par `ir-keytable -w`.
    pub fn to_toml(&self) -> String {
        let (protocol, variant) = toml_pair(&self.protocol);
        let mut out = String::from("# Keymap écrite par MJQbe.\n[[protocols]]\n");
        let _ = writeln!(out, "name = {:?}", self.name);
        let _ = writeln!(out, "protocol = {protocol:?}");
        if let Some(variant) = variant {
            let _ = writeln!(out, "variant = {variant:?}");
        }
        out.push_str("[protocols.scancodes]\n");
        for (code, key) in &self.scancodes {
            let _ = writeln!(out, "0x{code:x} = {key:?}");
        }
        out
    }
}

/// Nom noyau à partir du couple TOML.
pub fn kernel_name(protocol: &str, variant: Option<&str>) -> Option<String> {
    let variant = variant.or_else(|| {
        DEFAULT_VARIANT
            .iter()
            .find(|(p, _)| *p == protocol)
            .map(|(_, v)| *v)
    });
    PROTOCOLS
        .iter()
        .find(|(kernel, p, v)| {
            *p == protocol && (variant.is_none() || *v == variant || Some(*kernel) == variant)
        })
        .map(|(kernel, _, _)| (*kernel).to_owned())
}

/// Couple TOML à partir du nom noyau (protocole inconnu : repris tel quel).
pub fn toml_pair(kernel: &str) -> (&str, Option<&str>) {
    PROTOCOLS
        .iter()
        .find(|(k, _, _)| *k == kernel)
        .map(|(_, p, v)| (*p, *v))
        .unwrap_or((kernel, None))
}

fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim();
    match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[[protocols]]
name = "samsung"
protocol = "nec"
variant = "necx"
[protocols.scancodes]
0x070760 = "KEY_UP"
0x070768 = "KEY_OK"

[[protocols]]
name = "philips"
protocol = "rc6"
[protocols.scancodes]
0x58 = "KEY_UP"
"#;

    #[test]
    fn parses_v4l_utils_format() {
        let maps = Keymap::parse_toml(SAMPLE).unwrap();
        assert_eq!(maps.len(), 2);
        assert_eq!(maps[0].protocol, "necx");
        assert_eq!(maps[0].scancodes[&0x070760], "KEY_UP");
        assert_eq!(maps[1].protocol, "rc-6-0");
        assert_eq!(maps[1].scancodes[&0x58], "KEY_UP");
    }

    #[test]
    fn round_trips() {
        let map = &Keymap::parse_toml(SAMPLE).unwrap()[0];
        let again = Keymap::parse_toml(&map.to_toml()).unwrap();
        assert_eq!(&again[0], map);
    }

    #[test]
    fn maps_protocol_names() {
        assert_eq!(
            kernel_name("sony", Some("sony12")).as_deref(),
            Some("sony-12")
        );
        assert_eq!(kernel_name("nec", None).as_deref(), Some("nec"));
        assert_eq!(toml_pair("rc-6-mce"), ("rc6", Some("rc6_mce")));
        assert_eq!(toml_pair("bizarre"), ("bizarre", None));
        assert!(Keymap::parse_toml("pas du toml [").is_err());
    }
}
