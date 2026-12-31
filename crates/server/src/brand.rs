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
use karb_core::config::{Config, Lane};
use karb_theme::{Rgb, contrast};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

const MAX_SHEET: u64 = 16 * 1024;
const MAX_PICTURE: u64 = 512 * 1024;
const BUILT_IN: &str = include_str!("../../../brand/karbaft/brand.toml");

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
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
    #[serde(default)]
    colors: Colors,
}

/// The dashboard's one brand hue, per mode, as `#rrggbb`: buttons, brand
/// text, the focus ring and the browser bar. Absent: the built-in teal.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Colors {
    primary: Option<String>,
    primary_dark: Option<String>,
}

const PRIMARY: &str = "#006b70";
/// The dashboard surfaces the colour is read on, then the text written on it,
/// light and dark. A test keeps them equal to the dashboard's tokens.
const LIGHT: [&str; 4] = ["#f6f7f8", "#ffffff", "#eef1f3", "#ffffff"];
const DARK: [&str; 4] = ["#0e1114", "#161a1e", "#090b0d", "#0e1114"];

/// The theme's pairs for a brand hue: 4.5 to 1 as text on the page surfaces
/// and under the button's text, which also covers the focus ring's 3 to 1.
fn check_color(key: &str, hex: &str, against: [&str; 4]) -> anyhow::Result<()> {
    let color = Rgb::parse(hex).with_context(|| format!("{key} is not a colour like #006b70"))?;
    for other in against {
        let other = Rgb::parse(other).expect("a dashboard colour reads");
        anyhow::ensure!(
            contrast(color, other) >= 4.5,
            "{key} {hex} is too faint to read on the dashboard (4.5 to 1 is needed)"
        );
    }
    Ok(())
}

/// The developer credit under every page.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credit {
    pub name: String,
    pub href: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Files {
    BuiltIn,
    /// A folder's pictures, read once at start.
    Own(BTreeMap<&'static str, Vec<u8>>),
    None,
}

#[derive(Debug, Clone, PartialEq)]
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
    /// The light page surface: the colour of a splash screen.
    pub(crate) const PAGE: &str = LIGHT[0];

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

    /// The brand of the site this config names: its `brand/` folder, or
    /// else the one its lane gives.
    pub fn of_site(config: &Config) -> anyhow::Result<Brand> {
        Ok(match Brand::of_folder(&config.data_dir)? {
            Some(brand) => brand,
            None if config.lane == Lane::Foreign => Brand::neutral(),
            None => Brand::built_in(),
        })
    }

    /// The brand of the site whose data is in `data_dir`; `None` when it has
    /// no `brand/` folder.
    pub fn of_folder(data_dir: &Path) -> anyhow::Result<Option<Brand>> {
        let dir = data_dir.join("brand");
        // The entry itself, so a link that leads nowhere is not "no folder".
        let entry = match std::fs::symlink_metadata(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            other => other,
        };
        let read = || -> anyhow::Result<Brand> {
            anyhow::ensure!(entry?.is_dir(), "brand/ is not a plain folder");
            let text = plain_file(&dir.join("brand.toml"), MAX_SHEET)?
                .context("there is no brand.toml")?;
            Ok(Brand {
                sheet: std::str::from_utf8(&text)
                    .map_err(anyhow::Error::from)
                    .and_then(parse)
                    .map_err(|e| anyhow::anyhow!("brand.toml: {e}"))?,
                files: Files::Own(pictures(&dir)?),
            })
        };
        read().map(Some).map_err(|e| {
            anyhow::anyhow!(
                "the site does not start because its brand folder {} cannot be used: {e}",
                dir.display()
            )
        })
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

    /// The colour of the browser bar of an installed dashboard.
    pub fn primary(&self) -> &str {
        self.sheet.colors.primary.as_deref().unwrap_or(PRIMARY)
    }

    /// The style sheet that puts the brand's colours over the dashboard's;
    /// `None` when the brand names none.
    pub fn css(&self) -> Option<String> {
        let colors = &self.sheet.colors;
        let rule = |mode: &str, hex: &Option<String>| {
            hex.as_ref().map(|c| {
                format!(":root:root{mode}{{--color-surface-inverse:{c};--color-text-brand:{c};--color-focus-ring:{c}}}\n")
            })
        };
        let css: String = [
            rule(":not([data-mode='dark'])", &colors.primary),
            rule("[data-mode='dark']", &colors.primary_dark),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!css.is_empty()).then_some(css)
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
    pub fn icon(&self, name: &str) -> Option<&[u8]> {
        match &self.files {
            Files::Own(pictures) => pictures.get(name).map(Vec::as_slice),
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
    if let Some(c) = &sheet.colors.primary {
        check_color("primary", c, LIGHT)?;
    }
    if let Some(c) = &sheet.colors.primary_dark {
        check_color("primary_dark", c, DARK)?;
    }
    Ok(sheet)
}

/// A link or anything else that is not a plain file of at most `limit` bytes
/// is refused; `None` when there is nothing by that name.
fn plain_file(path: &Path, limit: u64) -> anyhow::Result<Option<Vec<u8>>> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let entry = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    anyhow::ensure!(entry.is_file(), "{name} is not a plain file");
    anyhow::ensure!(entry.len() <= limit, "{name} is over {} KiB", limit / 1024);
    Ok(Some(std::fs::read(path)?))
}

fn pictures(dir: &Path) -> anyhow::Result<BTreeMap<&'static str, Vec<u8>>> {
    match std::fs::symlink_metadata(dir.join("icons")) {
        Ok(entry) => anyhow::ensure!(entry.is_dir(), "icons is not a plain folder"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let mut out = BTreeMap::new();
    for name in ICONS {
        let Some(bytes) = plain_file(&dir.join(name), MAX_PICTURE)? else {
            continue;
        };
        let is_named_type = if name.ends_with(".svg") {
            std::str::from_utf8(&bytes).is_ok_and(|t| {
                let t = t.trim_start_matches('\u{feff}').trim_start();
                (t.starts_with("<svg") || t.starts_with("<?xml")) && t.contains("<svg")
            })
        } else {
            bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        };
        anyhow::ensure!(is_named_type, "{name} is not the picture its name says");
        out.insert(name, bytes);
    }
    Ok(out)
}

static CURRENT: OnceLock<Brand> = OnceLock::new();

/// Read the site's brand and keep it for the life of the process. Call it
/// before anything names the product; a second call for the same brand is
/// fine.
pub fn install_for(config: &Config) -> anyhow::Result<()> {
    install(Brand::of_site(config)?)?;
    karb_modules::install_brand_name(current().in_texts("fa"));
    karb_packs::install_brand_name(current().in_texts("fa"))
}

/// Where no site is open: our own brand, said aloud, so that a pack can be
/// read. A site that is opened after this must have the same brand.
pub fn install_own() -> anyhow::Result<()> {
    install(Brand::built_in())?;
    karb_packs::install_brand_name(current().in_texts("fa"))
}

/// Keep this brand. Another one already in use is an error, never ignored:
/// something named the product before the site's brand was read.
fn install(brand: Brand) -> anyhow::Result<()> {
    let neutral = brand == Brand::neutral();
    match CURRENT.set(brand) {
        Ok(()) => {
            if neutral {
                tracing::warn!(
                    "foreign lane and no brand/ folder: the site shows no name, logo or credit"
                );
            }
            Ok(())
        }
        Err(brand) => {
            anyhow::ensure!(
                *current() == brand,
                "the site does not start because another brand is already in use in this process"
            );
            Ok(())
        }
    }
}

/// The site's brand.
pub fn current() -> &'static Brand {
    CURRENT.get_or_init(Brand::built_in)
}

/// A release note with our name in it; `None` under a brand of its own.
pub(crate) fn note(text: &str) -> Option<String> {
    let brand = current();
    brand.is_built_in().then(|| brand.fill(text, "fa"))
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
            Some("name = \"A\"\n[colors]\nprimary = \"red;}\""),
            Some("name = \"A\"\n[colors]\nprimary = \"#7aa0cc\""),
            Some("name = \"A\"\n[colors]\nprimary_dark = \"#131212\""),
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

    /// Brand files are read as plain pictures with a limit.
    #[test]
    fn only_plain_files_of_their_type_and_size_are_read() {
        const PNG: &[u8] = b"\x89PNG\r\n\x1a\n....";
        let ok = folder(Some("name = \"A\""));
        let brand = ok.path().join("brand");
        std::fs::create_dir(brand.join("icons")).unwrap();
        std::fs::write(brand.join("icons/icon-192.png"), PNG).unwrap();
        std::fs::write(brand.join("favicon.svg"), "<?xml version=\"1.0\"?><svg/>").unwrap();
        assert!(Brand::of_folder(ok.path()).unwrap().is_some());
        for (file, bytes) in [
            ("icons/icon-192.png", b"<svg/>".to_vec()),
            ("favicon.svg", PNG.to_vec()),
            ("favicon.svg", b"<html>".to_vec()),
            ("icons/icon-512.png", [PNG, &vec![0; 600 * 1024]].concat()),
        ] {
            let before = std::fs::read(brand.join(file)).ok();
            std::fs::write(brand.join(file), bytes).unwrap();
            assert!(Brand::of_folder(ok.path()).is_err(), "{file}");
            match before {
                Some(b) => std::fs::write(brand.join(file), b).unwrap(),
                None => std::fs::remove_file(brand.join(file)).unwrap(),
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_refused_wherever_it_stands() {
        use std::os::unix::fs::symlink;
        let real = folder(Some("name = \"A\""));
        // `brand/` itself, leading somewhere and leading nowhere.
        for to in [real.path().join("brand"), real.path().join("gone")] {
            let site = tempfile::tempdir().unwrap();
            symlink(to, site.path().join("brand")).unwrap();
            assert!(Brand::of_folder(site.path()).is_err());
        }
        for name in ["brand.toml", "favicon.svg", "icons"] {
            let site = folder((name != "brand.toml").then_some("name = \"A\""));
            symlink(
                real.path().join("brand/brand.toml"),
                site.path().join("brand").join(name),
            )
            .unwrap();
            assert!(Brand::of_folder(site.path()).is_err(), "{name}");
        }
    }

    /// A wrong order is never silent.
    #[test]
    fn a_second_brand_in_one_process_is_an_error() {
        install(Brand::built_in()).unwrap();
        install(Brand::built_in()).unwrap();
        assert!(install(Brand::neutral()).is_err());
    }

    #[test]
    fn the_contrast_check_reads_the_dashboards_own_colours() {
        let tokens = include_str!("../../../web/dashboard/src/lib/tokens/tokens.css");
        let (light, dark) = tokens.split_once(":root[data-mode='dark']").unwrap();
        let names = [
            "surface-page",
            "surface-raised",
            "surface-sunken",
            "text-on-inverse",
        ];
        for (css, want) in [(light, LIGHT), (dark, DARK)] {
            for (name, hex) in names.iter().zip(want) {
                assert!(
                    css.contains(&format!("--color-{name}: {hex};")),
                    "{name} {hex}"
                );
            }
        }
        assert!(light.contains(&format!("--color-surface-inverse: {PRIMARY};")));
        assert!(Brand::neutral().css().is_none());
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
