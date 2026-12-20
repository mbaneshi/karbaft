//! Scale (UI primitives stage 3, #670): the design values a site is drawn
//! with, as named steps held as data.
//!
//! The first two tests freeze what the derivation produces before any value
//! moves into data. Never refresh their files to make a test pass: a diff is
//! a bug in the change. (`UPDATE_GOLDEN=1` wrote them once.)

use karb_core::entity::EntityDef;
use karb_core::site::Page;
use karb_core::site::theme::{BrandPreset, ThemeSettings};
use karb_core::theme::{Density, Motion, Roundness, TypePair};
use serde_json::json;
use sha2::{Digest, Sha256};

fn golden(file: &str, body: &str) {
    let path = format!("{}/tests/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{file} changed; this stage must not change it");
}

fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn id<T: serde::Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}

const PRESETS: [BrandPreset; 6] = [
    BrandPreset::Orosi,
    BrandPreset::Firouzeh,
    BrandPreset::Anar,
    BrandPreset::Zafaran,
    BrandPreset::Sang,
    BrandPreset::Custom,
];
const PAIRS: [TypePair; 6] = [
    TypePair::Vazirmatn,
    TypePair::VazirmatnDisplay,
    TypePair::VazirmatnSystem,
    TypePair::Markazi,
    TypePair::Estedad,
    TypePair::LalezarVazirmatn,
];
const ROUNDNESS: [Roundness; 3] = [Roundness::Sharp, Roundness::Soft, Roundness::Round];
const DENSITY: [Density; 2] = [Density::Compact, Density::Comfortable];
const MOTION: [Motion; 3] = [Motion::None, Motion::Subtle, Motion::Expressive];

#[test]
fn derived_css_is_unchanged_for_every_choice() {
    let mut lines = vec![];
    for preset in PRESETS {
        for pair in PAIRS {
            for roundness in ROUNDNESS {
                for density in DENSITY {
                    for motion in MOTION {
                        let mut t = ThemeSettings {
                            preset,
                            type_pair: pair.into(),
                            roundness: roundness.into(),
                            density: density.into(),
                            motion: motion.into(),
                            ..Default::default()
                        };
                        if preset == BrandPreset::Custom {
                            t.primary = "#17323A".into();
                            t.accent = "#006B70".into();
                        }
                        let css = t.derive().unwrap().css();
                        lines.push(format!(
                            "{} {} {} {} {} {}",
                            preset.id(),
                            id(pair),
                            id(roundness),
                            id(density),
                            id(motion),
                            sha256_hex(&css)
                        ));
                    }
                }
            }
        }
    }
    assert_eq!(lines.len(), 648);
    golden("derived_css.txt", &(lines.join("\n") + "\n"));
}

#[test]
fn the_page_and_theme_schemas_are_unchanged() {
    let schemas = json!({
        "page": EntityDef::of::<Page>("site").schema,
        "theme": schemars::schema_for!(ThemeSettings),
    });
    golden(
        "schemas.json",
        &(serde_json::to_string_pretty(&schemas).unwrap() + "\n"),
    );
}
