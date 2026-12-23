//! Whose name the site shows: one program, a brand per site.
//!
//! A site with a `brand/` folder in its data folder shows that brand. Without
//! one, it shows the built-in brand (`brand/karbaft/brand.toml` in the
//! repository), so no site of ours depends on a file someone forgot to copy.
//! A folder that cannot be read stops the start: it never falls back to
//! another brand's name.
//!
//! One process serves one site, so the brand is read once and kept.

use anyhow::Context as _;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BUILT_IN: &str = include_str!("../../../brand/karbaft/brand.toml");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    name: String,
    #[serde(default)]
    names: BTreeMap<String, String>,
    #[serde(default)]
    payment_name: Option<String>,
    #[serde(default)]
    link: Option<String>,
    #[serde(default)]
    support: Option<String>,
    #[serde(default)]
    credit: Option<Credit>,
}

/// The developer credit under every page.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credit {
    pub name: String,
    pub href: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Files {
    BuiltIn,
    Folder(PathBuf),
    None,
}

#[derive(Debug, Clone)]
pub struct Brand {
    sheet: Sheet,
    files: Files,
}

/// The files a brand folder may hold, as the dashboard asks for them.
pub const ICONS: [&str; 4] = [
    "favicon.svg",
    "icons/apple-touch-icon.png",
    "icons/icon-192.png",
    "icons/icon-512.png",
];

impl Brand {
    pub fn built_in() -> Brand {
        Brand {
            sheet: parse(BUILT_IN).expect("the built-in brand reads"),
            files: Files::BuiltIn,
        }
    }

    /// No name, no logo, no credit.
    pub fn neutral() -> Brand {
        Brand {
            sheet: Sheet::default(),
            files: Files::None,
        }
    }

    /// The brand of the site whose data is in `data_dir`; `None` when it has
    /// no `brand/` folder.
    pub fn of_folder(data_dir: &Path) -> anyhow::Result<Option<Brand>> {
        let dir = data_dir.join("brand");
        if !dir.try_exists().unwrap_or(true) {
            return Ok(None);
        }
        let file = dir.join("brand.toml");
        let sheet = std::fs::read_to_string(&file)
            .map_err(anyhow::Error::from)
            .and_then(|text| parse(&text))
            .with_context(|| {
                format!(
                    "the site does not start because its brand file {} cannot be used",
                    file.display()
                )
            })?;
        Ok(Some(Brand {
            sheet,
            files: Files::Folder(dir),
        }))
    }

    /// Whether this is the program's own brand, served as built.
    pub fn is_built_in(&self) -> bool {
        self.files == Files::BuiltIn
    }

    /// The name in Latin letters; empty for no brand.
    pub fn name(&self) -> &str {
        &self.sheet.name
    }

    /// The name as written in `lang` (`fa`, `ar`, ...).
    pub fn local_name(&self, lang: &str) -> &str {
        self.sheet.names.get(lang).unwrap_or(&self.sheet.name)
    }

    pub fn payment_name(&self) -> &str {
        self.sheet
            .payment_name
            .as_deref()
            .unwrap_or(&self.sheet.name)
    }

    pub fn link(&self) -> Option<&str> {
        self.sheet.link.as_deref()
    }

    pub fn support(&self) -> Option<&str> {
        self.sheet.support.as_deref()
    }

    pub fn credit(&self) -> Option<&Credit> {
        self.sheet.credit.as_ref()
    }

    /// Put the name where a shipped text says `{brand}`; `lang` picks the
    /// spelling.
    pub fn fill(&self, text: &str, lang: &str) -> String {
        text.replace("{brand}", self.in_texts(lang))
    }

    /// The name inside a sentence; with no brand, "our team".
    pub fn in_texts(&self, lang: &str) -> &str {
        match self.local_name(lang) {
            "" if lang == "fa" => "تیم ما",
            "" if lang == "ar" => "فريقنا",
            "" => "our team",
            name => name,
        }
    }

    /// One of [`ICONS`] from the brand's folder.
    pub fn icon(&self, name: &str) -> Option<Vec<u8>> {
        match &self.files {
            Files::Folder(dir) if ICONS.contains(&name) => std::fs::read(dir.join(name)).ok(),
            _ => None,
        }
    }

    pub fn has_touch_icon(&self) -> bool {
        self.is_built_in() || self.icon("icons/apple-touch-icon.png").is_some()
    }

    /// The name's first letter on a plain tile, until a logo file comes.
    pub fn letter_icon(&self) -> String {
        let letter: String = self
            .name()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(1)
            .flat_map(char::to_uppercase)
            .collect();
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 512 512\"><rect width=\"512\" height=\"512\" rx=\"112\" fill=\"#222\"/><text x=\"256\" y=\"356\" font-family=\"sans-serif\" font-size=\"288\" text-anchor=\"middle\" fill=\"#fff\">{letter}</text></svg>"
        )
    }
}

fn parse(text: &str) -> anyhow::Result<Sheet> {
    let sheet: Sheet = toml::from_str(text).map_err(|e| anyhow::anyhow!("{}", e.message()))?;
    let names = std::iter::once(&sheet.name)
        .chain(sheet.names.values())
        .chain(sheet.payment_name.iter())
        .chain(sheet.credit.iter().map(|c| &c.name));
    for name in names {
        anyhow::ensure!(
            !name.trim().is_empty() && !name.contains(['<', '>', '{', '}', '"', '\\', '\n']),
            "a name is empty or holds < > {{ }} \" \\"
        );
    }
    let links = sheet
        .link
        .iter()
        .chain(sheet.credit.iter().map(|c| &c.href))
        .chain(sheet.support.iter());
    for link in links {
        anyhow::ensure!(
            ["https://", "http://", "mailto:", "tel:"]
                .iter()
                .any(|p| link.starts_with(p)),
            "a link must start with https://, mailto: or tel:"
        );
    }
    Ok(sheet)
}

static CURRENT: OnceLock<Brand> = OnceLock::new();

/// Keep this brand for the life of the process; the first one stays.
pub fn install(brand: Brand) {
    let _ = CURRENT.set(brand);
}

/// The site's brand.
pub fn current() -> &'static Brand {
    CURRENT.get_or_init(Brand::built_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(toml: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("brand")).unwrap();
        if let Some(text) = toml {
            std::fs::write(dir.path().join("brand/brand.toml"), text).unwrap();
        }
        dir
    }

    #[test]
    fn no_folder_is_no_brand_of_its_own() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Brand::of_folder(dir.path()).unwrap().is_none());
    }

    /// Never a fall back to another brand's name.
    #[test]
    fn a_folder_that_cannot_be_read_is_refused_in_one_sentence() {
        for toml in [
            None,
            Some(""),
            Some("name = "),
            Some("name = \"A\"\nlogo = 1"),
            Some("name = \"<b>\""),
            Some("name = \"A\"\nlink = \"javascript:x\""),
        ] {
            let dir = folder(toml);
            let error = Brand::of_folder(dir.path()).unwrap_err().to_string();
            assert!(
                error.starts_with("the site does not start because"),
                "{error}"
            );
            assert!(
                error.contains("brand.toml") && !error.contains('\n'),
                "{error}"
            );
        }
    }

    #[test]
    fn the_two_folders_in_the_repository_read() {
        assert_eq!(Brand::built_in().local_name("fa"), "کاربافت");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand/encadeiateia");
        let other = parse(&std::fs::read_to_string(root.join("brand.toml")).unwrap()).unwrap();
        assert_eq!(other.name, "Encadeiateia");
        assert!(other.credit.is_none() && other.support.is_none());
    }
}
