//! The CSS `karb-sheet` writes, held byte for byte for every preset. The
//! hashes were written by the server's own `style.rs` and `tokens.rs` before
//! they moved. A change of design changes them on purpose:
//! `UPDATE_GOLDEN=1 cargo test -p karb-sheet --test same_css`.

use karb_sheet::{style, tokens};
use karb_theme::settings::{BrandPreset, ThemeSettings};
use karb_tree::{node::Style, page::Section};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use style::StyleUse;

/// Every step a style key can name, read from the style's own schema.
fn names(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            for (k, v) in o {
                if k == "enum" {
                    out.extend(
                        v.as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|s| s.as_str().map(str::to_owned)),
                    );
                }
                if k == "const" {
                    out.extend(v.as_str().map(str::to_owned));
                }
                names(v, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|v| names(v, out)),
        _ => {}
    }
}

/// One style for each key, step and way of writing it that the reader takes.
fn styles() -> Vec<Style> {
    const KEYS: [&str; 21] = [
        "surface",
        "gap",
        "direction",
        "columns",
        "tracks",
        "align",
        "justify",
        "flow",
        "pad",
        "radius",
        "height",
        "scrim",
        "space_after",
        "hide_below",
        "hide_from",
        "enter",
        "hover",
        "size",
        "span",
        "span_rows",
        "stay",
    ];
    let mut steps = BTreeSet::new();
    names(
        &serde_json::to_value(schemars::schema_for!(Style)).unwrap(),
        &mut steps,
    );
    let mut out = vec![];
    for key in KEYS {
        let before = out.len();
        for step in &steps {
            for value in [
                json!(step),
                json!({"base": step}),
                json!({"base": step, "tablet": step, "desktop": step}),
            ] {
                out.extend(serde_json::from_value::<Style>(json!({ key: value })).ok());
            }
        }
        assert!(out.len() > before, "no step of {key} is read");
    }
    out
}

const PRIMITIVES: [&str; 19] = [
    "stack",
    "grid",
    "rail",
    "rail_slider",
    "box",
    "divider",
    "paragraph",
    "icon",
    "facts",
    "facts_line",
    "facts_cells",
    "button_brand",
    "steps",
    "drawing",
    "frame",
    "stage",
    "stage_stripes",
    "stage_choose",
    "backdrop",
];

fn uses(styles: &[Style]) -> Vec<StyleUse<'static>> {
    let mut out = vec![StyleUse::CompactFormInColumn];
    // Every primitive with a base rule of its own.
    for type_ in PRIMITIVES {
        out.push(StyleUse::Primitive { type_ });
    }
    for st in styles {
        for (key, screen, step) in style::layout_steps(st) {
            for type_ in ["stack", "grid", "box"] {
                out.push(StyleUse::Layout {
                    type_,
                    key,
                    screen,
                    step,
                });
            }
        }
        for (key, step) in style::block_steps(st) {
            out.push(StyleUse::Section { key, step });
            out.push(StyleUse::Block { id: "b", key, step });
            out.push(StyleUse::Nested { id: "n", key, step });
        }
        for parent in [None, Some(("grid", st)), Some(("stack", st))] {
            for (screen, decl) in style::place_steps(&style::placed(parent, st)) {
                out.push(StyleUse::Place {
                    id: "p",
                    screen,
                    decl,
                });
            }
        }
    }
    out
}

fn sections() -> Vec<Section> {
    let bands = [
        json!(null),
        json!("light"),
        json!("muted"),
        json!("brand"),
        json!("inverse"),
    ];
    let hides = [
        json!({}),
        json!({"hide_below": "tablet"}),
        json!({"hide_from": "desktop"}),
    ];
    let mut out = vec![];
    for band in &bands {
        for next in &bands {
            for hide in &hides {
                for band in [band, next] {
                    let mut s = hide.clone();
                    s["band"] = band.clone();
                    s["blocks"] = json!([]);
                    out.push(serde_json::from_value(s).unwrap());
                }
            }
        }
    }
    out
}

fn hash(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn every_preset_writes_the_same_css() {
    let styles = styles();
    let plain = ThemeSettings::default().scales();
    for type_ in PRIMITIVES {
        let one = [StyleUse::Primitive { type_ }];
        assert!(!style::node_css(&plain, &one).is_empty(), "{type_}");
    }
    let uses = uses(&styles);
    let surfaces = styles.iter().filter_map(|s| s.surface).collect();
    let sections = sections();
    let mut out = format!("uses {}\n", uses.len());
    for preset in [
        BrandPreset::Orosi,
        BrandPreset::Firouzeh,
        BrandPreset::Anar,
        BrandPreset::Zafaran,
        BrandPreset::Sang,
        BrandPreset::Custom,
    ] {
        let mut theme = ThemeSettings {
            preset,
            ..Default::default()
        };
        if preset == BrandPreset::Custom {
            (theme.primary, theme.accent) = ("#2e7d32".into(), "#6a1b9a".into());
        }
        let scales = theme.scales();
        let mut joins = String::new();
        for page in sections.chunks(2) {
            joins += &style::joins_css(&scales, page);
        }
        joins += &style::joins_css(&scales, &sections);
        for (what, css) in [
            ("tokens", tokens::site_css(&theme).to_string()),
            ("nodes", style::node_css(&scales, &uses)),
            ("schemes", style::schemes_css(&theme, &surfaces)),
            ("joins", joins),
        ] {
            assert!(!css.is_empty(), "{what}");
            out += &format!("{} {what} {} {}\n", preset.id(), css.len(), hash(&css));
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/css.txt");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &out).unwrap();
    }
    assert_eq!(out, std::fs::read_to_string(path).unwrap_or_default());
}
