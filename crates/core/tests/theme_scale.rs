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
                            type_pair: pair,
                            roundness,
                            density,
                            motion,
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

// ---- Task 2: the data and `Scales` ----

use karb_core::theme::scale::{self, Css, LOOK_TOKENS, SPACE_STEPS, Scales};
use karb_core::theme::{Input, Rgb};
use std::collections::BTreeMap;

fn tokens(file: &str) -> serde_json::Value {
    let path = format!("{}/../../design/tokens/{file}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Every string leaf under `v`, with its path.
fn leaves(v: &serde_json::Value, at: String, out: &mut Vec<(String, String)>) {
    match v {
        serde_json::Value::String(s) => out.push((at, s.clone())),
        serde_json::Value::Array(a) => a
            .iter()
            .enumerate()
            .for_each(|(i, x)| leaves(x, format!("{at}/{i}"), out)),
        serde_json::Value::Object(o) => o
            .iter()
            .for_each(|(k, x)| leaves(x, format!("{at}/{k}"), out)),
        _ => {}
    }
}

#[test]
fn the_data_files_parse_and_every_value_is_safe_css() {
    let d = scale::data();
    assert_eq!(d.space.len(), SPACE_STEPS.len());
    assert!(!scale::looks().is_empty());
    // Every leaf of both files except names, labels and ids is a safe CSS value.
    for file in ["site-scales.json", "looks.json"] {
        let mut out = vec![];
        leaves(&tokens(file)["v1"], String::new(), &mut out);
        for (at, s) in out {
            let name = at.ends_with("/id")
                || at.ends_with("/label")
                || at.contains("/density/")
                || at.contains("/type_pairs/") && !at.ends_with("/weight");
            if !name {
                assert!(Css::try_from(s.clone()).is_ok(), "{file}{at}: {s}");
            }
        }
    }
}

#[test]
fn every_preset_has_a_row() {
    let d = scale::data();
    for r in ROUNDNESS {
        assert!(d.roundness.contains_key(&scale::row_id(r)), "{r:?}");
    }
    for x in DENSITY {
        let roles = &d.density[&scale::row_id(x)];
        for role in ["page", "card", "stack", "inline", "section"] {
            assert!(d.space.contains_key(&roles[role]), "{x:?} {role}");
        }
    }
    for m in MOTION {
        assert!(d.motion.contains_key(&scale::row_id(m)), "{m:?}");
    }
    for p in PAIRS {
        let row = &d.type_pairs[&scale::row_id(p)];
        for f in [&row.heading, &row.body].into_iter().chain(&row.preload) {
            assert!(scale::face(f).is_some(), "{p:?} names {f}");
        }
        for f in &row.preload {
            assert!(scale::face(f).unwrap().file.is_some(), "{p:?} preloads {f}");
        }
    }
    let keys: Vec<&str> = d.space.keys().map(String::as_str).collect();
    let mut want = SPACE_STEPS.to_vec();
    want.sort_unstable();
    assert_eq!(keys, want);
}

#[test]
fn every_look_sets_only_look_tokens_and_ids_are_unique() {
    let looks = scale::looks();
    assert_eq!(looks.len(), 11);
    assert_eq!(looks[0].id, "classic");
    assert!(looks[0].set.is_empty());
    let mut ids: Vec<&str> = looks.iter().map(|l| l.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 11);
    for l in looks {
        assert!(!l.label.is_empty(), "{}", l.id);
        for k in l.set.keys() {
            assert!(LOOK_TOKENS.contains(&k.as_str()), "{}: {k}", l.id);
        }
    }
}

/// `derive.rs::statics` as it stood on the base (crates/core/src/theme/derive.rs:563-607).
fn before(input: &Input) -> BTreeMap<&'static str, String> {
    let mut s = BTreeMap::new();
    let (control, card) = match input.roundness {
        Roundness::Sharp => ("0.125rem", "0.25rem"),
        Roundness::Soft => ("0.5rem", "0.75rem"),
        Roundness::Round => ("1.5rem", "1.25rem"),
    };
    s.insert("radius.control", control.to_owned());
    s.insert("radius.card", card.to_owned());
    s.insert("radius.pill", "999px".to_owned());
    let (page, card, stack, inline, section) = match input.density {
        Density::Comfortable => ("2rem", "1.25rem", "1rem", "0.5rem", "2.5rem"),
        Density::Compact => ("1rem", "0.75rem", "0.5rem", "0.5rem", "1.5rem"),
    };
    s.insert("space.inset.page", page.to_owned());
    s.insert("space.inset.card", card.to_owned());
    s.insert("space.gap.stack", stack.to_owned());
    s.insert("space.gap.inline", inline.to_owned());
    s.insert("space.gap.section", section.to_owned());
    let vazir = "'Vazirmatn', system-ui, sans-serif";
    let system = "system-ui, 'Vazirmatn', sans-serif";
    let markazi = "'Markazi Text', 'Vazirmatn', serif";
    let estedad = "'Estedad', 'Vazirmatn', sans-serif";
    let lalezar = "'Lalezar', 'Vazirmatn', sans-serif";
    let (body, heading, weight) = match input.type_pair {
        TypePair::Vazirmatn => (vazir, vazir, "800"),
        TypePair::VazirmatnDisplay => (vazir, vazir, "900"),
        TypePair::VazirmatnSystem => (system, vazir, "700"),
        TypePair::Markazi => (markazi, markazi, "700"),
        TypePair::Estedad => (estedad, estedad, "800"),
        TypePair::LalezarVazirmatn => (vazir, lalezar, "400"),
    };
    s.insert("font.body", body.to_owned());
    s.insert("font.heading", heading.to_owned());
    s.insert("font.heading-weight", weight.to_owned());
    let (fast, base, distance) = match input.motion {
        Motion::None => ("0ms", "0ms", "0px"),
        Motion::Subtle => ("120ms", "200ms", "2px"),
        Motion::Expressive => ("180ms", "320ms", "6px"),
    };
    s.insert("motion.fast", fast.to_owned());
    s.insert("motion.base", base.to_owned());
    s.insert("motion.distance", distance.to_owned());
    s
}

fn every_input() -> Vec<Input> {
    let mut out = vec![];
    for type_pair in PAIRS {
        for roundness in ROUNDNESS {
            for density in DENSITY {
                for motion in MOTION {
                    out.push(Input {
                        type_pair,
                        roundness,
                        density,
                        motion,
                        ..Input::with_colors(
                            Rgb::parse("#16235A").unwrap(),
                            Rgb::parse("#C8553D").unwrap(),
                        )
                    });
                }
            }
        }
    }
    out
}

#[test]
fn statics_are_todays_for_every_choice() {
    let all = every_input();
    assert_eq!(all.len(), 108);
    for i in all {
        assert_eq!(Scales::of(&i).statics(), before(&i), "{i:?}");
    }
}

#[test]
fn space_and_type_steps_agree_with_the_primitive_tokens() {
    let p = tokens("primitive.json");
    let d = scale::data();
    let rem = |v: &serde_json::Value| {
        let n = v["$value"]["value"].as_f64().unwrap();
        format!("{}{}", n, v["$value"]["unit"].as_str().unwrap())
    };
    for (step, key) in SPACE_STEPS[1..]
        .iter()
        .zip(["1", "2", "3", "4", "5", "6", "8", "10"])
    {
        assert_eq!(d.space[*step].as_str(), rem(&p["space"][key]), "{step}");
    }
    let t = &d.type_;
    for (css, key) in [(&t.sm, "sm"), (&t.md, "md"), (&t.lg, "lg"), (&t.xl, "xl")] {
        assert_eq!(css.as_str(), rem(&p["font"]["size"][key]), "{key}");
    }
    let subtle = &d.motion["subtle"];
    assert_eq!(subtle.fast.as_str(), rem(&p["duration"]["fast"]));
    assert_eq!(subtle.base.as_str(), rem(&p["duration"]["base"]));
    assert_eq!(subtle.distance.as_str(), rem(&p["distance"]["subtle"]));
}

#[test]
fn css_refuses_what_could_break_out_of_a_rule() {
    for bad in [
        "1rem;color:red",
        "}",
        "</style>",
        "a/*b",
        "clamp(1rem",
        "",
        "a)(b",
    ] {
        assert!(Css::try_from(bad.to_owned()).is_err(), "{bad}");
    }
    for ok in [
        "0",
        ".25rem",
        "999px",
        "clamp(2rem, 6vw, 3.5rem)",
        "'Vazirmatn', sans-serif",
    ] {
        assert!(Css::try_from(ok.to_owned()).is_ok(), "{ok}");
    }
    assert!(Css::try_from("x".repeat(65)).is_err());
}

// ---- Task 5: a look is its values plus a motif ----

/// The value part of each look's rule in themes/default/looks.html as it
/// stood at Task 1 (before the values moved into looks.json).
const LOOK_RULES: [(&str, &str); 10] = [
    (
        "soft",
        r#"html[data-look="soft"]{--radius-card:1.5rem;--radius-control:999px}"#,
    ),
    (
        "minimal",
        r#"html[data-look="minimal"]{--radius-card:0;--radius-control:0;--font-heading-weight:300}"#,
    ),
    (
        "civic",
        r#"html[data-look="civic"]{--radius-card:.25rem;--radius-control:.25rem;--font-heading-weight:700}"#,
    ),
    (
        "editorial",
        r#"html[data-look="editorial"]{--radius-card:0;--radius-control:0;--font-heading-weight:300}"#,
    ),
    (
        "bento",
        r#"html[data-look="bento"]{--radius-card:1.75rem;--radius-control:1rem}"#,
    ),
    (
        "neo",
        r#"html[data-look="neo"]{--radius-card:.5rem;--radius-control:.5rem;--font-heading-weight:900}"#,
    ),
    (
        "nature",
        r#"html[data-look="nature"]{--radius-card:2.5rem;--radius-control:999px}"#,
    ),
    (
        "haft-rang",
        r#"html[data-look="haft-rang"]{--radius-card:1rem;--radius-control:999px}"#,
    ),
    (
        "girih",
        r#"html[data-look="girih"]{--radius-card:0;--radius-control:0;--font-heading-weight:500}"#,
    ),
    (
        "orosi",
        r#"html[data-look="orosi"]{--radius-card:.5rem;--radius-control:.5rem}"#,
    ),
];

#[test]
fn a_look_is_its_values_plus_a_motif() {
    for (id, rule) in LOOK_RULES {
        let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
        v["look"] = json!(id);
        let t: ThemeSettings = serde_json::from_value(v).unwrap();
        assert_eq!(t.look_css(), rule, "{id}");
    }
    assert_eq!(ThemeSettings::default().look_css(), "");
}

// ---- Task 6: fonts from data ----

#[test]
fn each_pair_loads_only_its_faces() {
    let want: [(TypePair, &[&str], &[&str]); 6] = [
        (TypePair::Vazirmatn, &["vazirmatn.woff2"], &["Vazirmatn"]),
        (
            TypePair::VazirmatnDisplay,
            &["vazirmatn.woff2"],
            &["Vazirmatn"],
        ),
        (
            TypePair::VazirmatnSystem,
            &["vazirmatn.woff2"],
            &["Vazirmatn"],
        ),
        (
            TypePair::Markazi,
            &["markazi-text.woff2"],
            &["Vazirmatn", "Markazi Text"],
        ),
        (
            TypePair::Estedad,
            &["estedad.woff2"],
            &["Vazirmatn", "Estedad"],
        ),
        (
            TypePair::LalezarVazirmatn,
            &["lalezar.woff2", "vazirmatn.woff2"],
            &["Vazirmatn", "Lalezar"],
        ),
    ];
    for (pair, preload, faces) in want {
        let f = scale::fonts_for(pair);
        assert_eq!(f.preload, preload, "{pair:?}");
        let families: Vec<&str> = f.faces.iter().map(|d| d.family.as_str()).collect();
        assert_eq!(families, faces, "{pair:?}");
        for d in &f.faces {
            let adjust = (d.family == "Markazi Text").then(|| "125%".to_owned());
            assert_eq!(d.size_adjust, adjust, "{pair:?} {}", d.family);
        }
        let t = ThemeSettings {
            type_pair: pair,
            ..Default::default()
        };
        assert_eq!(t.fonts(), f);
    }
}

// ---- Task 7: a theme a later binary wrote ----

#[test]
fn a_theme_from_a_later_binary_reads_without_its_new_keys() {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["scales"] = json!({"space": {"m": 1.125}});
    v["heading_face"] = json!("lalezar");
    v["body_face"] = json!("estedad");
    assert!(serde_json::from_value::<ThemeSettings>(v.clone()).is_err());
    let t: ThemeSettings = serde_json::from_value(ThemeSettings::upgrade_value(v)).unwrap();
    assert_eq!(t, ThemeSettings::default());
}
