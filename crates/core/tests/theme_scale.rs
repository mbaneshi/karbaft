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
    karb_module_blocks::install();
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
        let f = scale::fonts_for(pair, None, None);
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

// 3a stripped these keys on read so that 3b could be reverted to it
// (`LATER_KEYS`). 3b reads them: the shim is empty and the keys survive
// the upgrade (Task 8 empties `LATER_KEYS`, so this test changes with it).
#[test]
fn a_theme_from_a_later_binary_reads_without_its_new_keys() {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["scales"] = json!({"space": {"m": 1.125}});
    v["heading_face"] = json!("lalezar");
    v["body_face"] = json!("estedad");
    assert!(karb_core::site::theme::LATER_KEYS.is_empty());
    assert_eq!(ThemeSettings::upgrade_value(v.clone()), v);
    let t: ThemeSettings = serde_json::from_value(ThemeSettings::upgrade_value(v)).unwrap();
    assert_ne!(t, ThemeSettings::default());
    assert_eq!(t.heading_face.as_ref().map(|f| f.as_str()), Some("lalezar"));
}

// ---- Task 8 (3b): the site's own values ----

fn with(v: serde_json::Value) -> ThemeSettings {
    let mut t = serde_json::to_value(ThemeSettings::default()).unwrap();
    for (k, x) in v.as_object().unwrap() {
        t[k] = x.clone();
    }
    serde_json::from_value(t).unwrap()
}

#[test]
fn an_empty_scales_object_changes_nothing() {
    let d = ThemeSettings::default();
    for empty in [json!({"scales": {}}), json!({"scales": {"space": {}}})] {
        let t = with(empty);
        assert_eq!(t, d);
        assert_eq!(t.derive().unwrap().css(), d.derive().unwrap().css());
    }
    let v = serde_json::to_value(&d).unwrap();
    for k in ["scales", "heading_face", "body_face"] {
        assert!(v.get(k).is_none(), "{k}");
    }
}

#[test]
fn own_values_reach_the_css() {
    let t = with(json!({"density": "comfortable",
        "scales": {"space": {"2xl": 2.5}, "radius": {"card": 2}, "motion": {"base": 300}}}));
    let css = t.derive().unwrap().css();
    for want in [
        "--space-inset-page:2.5rem;",
        "--radius-card:2rem;",
        "--motion-base:300ms;",
    ] {
        assert!(css.contains(want), "{want}");
    }
}

#[test]
fn a_site_value_beats_the_look() {
    let t = with(json!({"look": "soft", "scales": {"radius": {"card": 0.5}}}));
    assert_eq!(
        t.look_css(),
        r#"html[data-look="soft"]{--radius-card:0.5rem;--radius-control:999px}"#
    );
}

fn order_errors(scales: serde_json::Value) -> Vec<(String, String)> {
    let t = with(json!({ "scales": scales }));
    scale::check_order(&t.input().unwrap())
}

#[test]
fn out_of_order_steps_are_refused() {
    assert_eq!(
        order_errors(json!({"space": {"m": 2, "l": 1}})),
        [("/scales/space/l".to_owned(), "scale.order".to_owned())]
    );
    assert_eq!(
        order_errors(json!({"screen": {"tablet": 50, "desktop": 45}})),
        [(
            "/scales/screen/desktop".to_owned(),
            "scale.order".to_owned()
        )]
    );
    assert!(order_errors(json!({"space": {"m": 1.1}, "screen": {"tablet": 42}})).is_empty());
    use karb_core::settings::SettingsGroup;
    let e = with(json!({"scales": {"space": {"m": 2, "l": 1}}}))
        .check()
        .unwrap_err();
    assert_eq!(
        e.codes.get("/scales/space/l").map(String::as_str),
        Some("scale.order")
    );
}

#[tokio::test]
async fn out_of_range_and_unknown_steps_are_refused_by_the_schema() {
    use karb_core::settings::{Registry, SettingsError, SettingsStore};
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<ThemeSettings>();
    let store = SettingsStore::new(
        pool,
        std::sync::Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    let base = serde_json::to_value(ThemeSettings::default()).unwrap();
    let check = |scales: serde_json::Value| {
        let mut v = base.clone();
        v["scales"] = scales;
        store.check("theme", v, karb_core::text::Lang::Fa)
    };
    for (scales, at, code) in [
        (json!({"space": {"m": 9}}), "/scales/space/m", "maximum"),
        // Up to 2xl a space step stops at 2.75rem (a 360 px phone, measured); 3xl at 6.
        (json!({"space": {"2xl": 3}}), "/scales/space/2xl", "maximum"),
        (json!({"screen": {"phone": 30}}), "/scales/screen", ""),
        (json!({"type": {"md": 1.1}}), "/scales/type", ""),
    ] {
        match check(scales.clone()) {
            Err(SettingsError::Invalid(e)) => {
                let got = e.codes.get(at).unwrap_or_else(|| panic!("{scales}: {e:?}"));
                if !code.is_empty() {
                    assert_eq!(got, code, "{scales}");
                }
            }
            other => panic!("{scales}: {other:?}"),
        }
    }
    let ok = check(json!({"space": {"m": 1.125, "3xl": 6}, "type": {"heading_weight": 700}}));
    assert!(ok.is_ok(), "{ok:?}");
    let weight = check(json!({"type": {"heading_weight": 650}}));
    assert!(weight.is_err(), "a weight is a multiple of 100");
}

#[test]
fn the_body_size_is_not_a_site_value() {
    let s = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
    let type_ = &s["properties"]["scales"]["properties"]["type"];
    assert!(type_["properties"]["sm"].is_object(), "{type_}");
    assert!(type_["properties"].get("md").is_none());
    assert_eq!(type_["additionalProperties"], json!(false));
}

#[test]
fn scales_never_change_a_colour() {
    let full = json!({
        "space": {"2xs": 0.5, "xs": 0.75, "s": 1, "m": 1.5, "l": 2, "xl": 2.5, "2xl": 2.75, "3xl": 4},
        "radius": {"control": 1, "card": 2},
        "type": {"sm": 0.8, "lg": 1.5, "xl": 2, "display": 5, "heading_weight": 600},
        "width": {"narrow": 30, "page": 70},
        "screen": {"small": 20, "tablet": 36, "desktop": 60},
        "motion": {"fast": 100, "base": 300, "distance": 4}
    });
    for preset in PRESETS {
        let mut plain = ThemeSettings {
            preset,
            ..Default::default()
        };
        if preset == BrandPreset::Custom {
            plain.primary = "#17323A".into();
            plain.accent = "#006B70".into();
        }
        let mut v = serde_json::to_value(&plain).unwrap();
        v["scales"] = full.clone();
        let own: ThemeSettings = serde_json::from_value(v).unwrap();
        let (a, b) = (plain.derive().unwrap(), own.derive().unwrap());
        assert_eq!(a.modes, b.modes, "{}", preset.id());
        assert_eq!(a.bands, b.bands, "{}", preset.id());
        assert_eq!(a.checks, b.checks, "{}", preset.id());
        assert_ne!(a.statics, b.statics);
    }
}

#[test]
fn reduced_motion_zeroes_own_motion() {
    let t = with(json!({"scales": {"motion": {"base": 500}}}));
    let css = t.derive().unwrap().css();
    assert!(css.contains("--motion-base:500ms;"));
    assert!(css.ends_with(
        "@media (prefers-reduced-motion: reduce){:root{--motion-fast:0ms;--motion-base:0ms;--motion-distance:0px;}}\n"
    ));
}

#[test]
fn the_schema_passes_the_vocabulary() {
    let s = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
    let errors = karb_core::definition::check_schema(&s);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(s["properties"]["heading_face"]["x-label"], "فونت عنوان‌ها");
    let order = s["x-order"].as_array().unwrap();
    let tail: Vec<&str> = order[order.len() - 4..order.len() - 1]
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(tail, ["heading_face", "body_face", "scales"]);
    assert_eq!(order.last().unwrap(), "palette");
}

#[test]
fn type_sizes_are_emitted_only_when_the_site_sets_them() {
    let plain = ThemeSettings::default().derive().unwrap().css();
    assert!(!plain.contains("--font-size-"));
    let t = with(json!({"scales": {"type": {"lg": 1.5, "display": 4.5}}}));
    let css = t.derive().unwrap().css();
    assert!(css.contains("--font-size-lg:1.5rem;"));
    assert!(!css.contains("--font-size-sm"));
    assert_eq!(
        t.scales().type_.steps.display.as_str(),
        "clamp(2rem, 6vw, 4.5rem)"
    );
}

#[test]
fn a_face_choice_replaces_the_pairs_face() {
    let t = with(json!({"heading_face": "lalezar", "body_face": "estedad"}));
    let f = t.fonts();
    assert_eq!(f.preload, ["lalezar.woff2", "estedad.woff2"]);
    let families: Vec<&str> = f.faces.iter().map(|d| d.family.as_str()).collect();
    assert_eq!(families, ["Vazirmatn", "Lalezar", "Estedad"]);
    let statics = t.derive().unwrap().statics;
    assert!(statics["font.heading"].starts_with("'Lalezar'"));
    assert!(statics["font.body"].starts_with("'Estedad'"));
    let v = serde_json::to_value(ThemeSettings::default()).unwrap();
    let mut bad = v.clone();
    bad["heading_face"] = json!("comic-sans");
    assert!(serde_json::from_value::<ThemeSettings>(bad).is_err());
}

#[test]
fn a_step_or_face_left_to_the_platform_is_stored_absent() {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["heading_face"] = json!(null);
    v["body_face"] = json!("estedad");
    v["scales"] = json!({"space": {"m": null, "l": 1.5}, "radius": {"card": null}, "type": {}});
    let up = ThemeSettings::upgrade_value(v);
    assert!(up.get("heading_face").is_none());
    assert_eq!(up["body_face"], "estedad");
    assert_eq!(up["scales"], json!({"space": {"l": 1.5}}));
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["scales"] = json!({"space": {"m": null}});
    let up = ThemeSettings::upgrade_value(v);
    assert_eq!(up, serde_json::to_value(ThemeSettings::default()).unwrap());
}

// ---- Steps on a node (#670 package 1): the 2xl type step ----

#[test]
fn the_2xl_step_is_data_and_a_site_may_set_it() {
    use karb_core::settings::SettingsGroup;
    let plain = ThemeSettings::default();
    let steps = plain.scales().type_.steps;
    assert_eq!(steps.xxl.as_str(), "clamp(1.5rem, 4vw, 2.5rem)");
    // Nothing drawn today reads it: the derived CSS does not name it.
    assert!(!plain.derive().unwrap().css().contains("2xl"));
    let r = karb_core::theme::scale::range("type", "2xl").unwrap();
    assert_eq!((r.min, r.max, r.unit.as_deref()), (1.5, 4.0, Some("rem")));
    let own = with(json!({"scales": {"type": {"2xl": 3}}}));
    assert!(own.check().is_ok());
    assert_eq!(
        own.scales().type_.steps.xxl.as_str(),
        "clamp(1.5rem, 4vw, 3rem)"
    );
    assert_eq!(own.derive().unwrap().css(), plain.derive().unwrap().css());
    let schema = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
    let field = &schema["properties"]["scales"]["properties"]["type"]["properties"]["2xl"];
    assert_eq!(field["minimum"], 1.5);
    assert_eq!(field["maximum"], 4.0);
    assert_eq!(field["x-label"], "عنوان‌های بزرگ");
}

#[test]
fn a_sites_2xl_keeps_its_place_between_xl_and_display() {
    use karb_core::settings::SettingsGroup;
    let codes = |t: &ThemeSettings| t.check().err().map(|e| e.codes);
    let order = |at: &str| {
        Some(std::collections::BTreeMap::from([(
            at.to_owned(),
            "scale.order".to_owned(),
        )]))
    };
    // Its own 2xl below its xl, or above its display, is refused on 2xl.
    let low = with(json!({"scales": {"type": {"xl": 2.5, "2xl": 2}}}));
    assert_eq!(codes(&low), order("/scales/type/2xl"));
    let high = with(json!({"scales": {"type": {"2xl": 4, "display": 3}}}));
    assert_eq!(codes(&high), order("/scales/type/2xl"));
    assert_eq!(
        codes(&with(json!({"scales": {"type": {"2xl": 3.5}}}))),
        None
    );
    // Left to the platform it follows the site: never below xl, never above
    // display, and a theme that does not set it is never refused for it.
    let big_xl = with(json!({"scales": {"type": {"xl": 3}}}));
    assert_eq!(codes(&big_xl), None);
    assert_eq!(
        big_xl.scales().type_.steps.xxl.as_str(),
        "clamp(3rem, 4vw, 3rem)"
    );
    let small_display = with(json!({"scales": {"type": {"display": 2}}}));
    assert_eq!(codes(&small_display), None);
    assert_eq!(
        small_display.scales().type_.steps.xxl.as_str(),
        "clamp(1.5rem, 4vw, 2rem)"
    );
}

#[test]
fn the_type_ladder_stays_ordered_at_the_ends_of_what_a_site_may_set() {
    use karb_core::settings::SettingsGroup;
    use karb_core::theme::scale::range;
    let (xl, xxl, display) = (
        range("type", "xl").unwrap(),
        range("type", "2xl").unwrap(),
        range("type", "display").unwrap(),
    );
    let top = |css: &str| -> f64 {
        let last = css.rsplit(", ").next().unwrap_or(css);
        let n = last.trim_end_matches(')').trim_end_matches("rem");
        n.parse().unwrap()
    };
    // Every corner of the three ranges: a theme that saves with its xl at
    // most its display keeps xl <= 2xl <= display; a 2xl out of place is
    // refused, never reordered.
    let ends = |min: f64, max: f64| [None, Some(min), Some(max)];
    let (mut saved, mut refused) = (0, 0);
    for a in ends(xl.min, xl.max) {
        for b in ends(xxl.min, xxl.max) {
            for c in ends(display.min, display.max) {
                let mut own = serde_json::Map::new();
                for (k, v) in [("xl", a), ("2xl", b), ("display", c)] {
                    if let Some(v) = v {
                        own.insert(k.to_owned(), json!(v));
                    }
                }
                let t = with(json!({"scales": {"type": own}}));
                if t.check().is_err() {
                    refused += 1;
                    continue;
                }
                saved += 1;
                let s = t.scales().type_.steps;
                let (x, y, z) = (
                    top(s.xl.as_str()),
                    top(s.xxl.as_str()),
                    top(s.display.as_str()),
                );
                if x <= z {
                    assert!(x <= y && y <= z, "{a:?} {b:?} {c:?}: {x} {y} {z}");
                } else {
                    // A site may set its xl above its display (accepted before
                    // this step existed, and still): 2xl then stays at xl,
                    // never below it, and such a theme sets no 2xl of its own.
                    assert_eq!((b, y), (None, x), "{a:?} {c:?}");
                }
                // On a narrow screen a fluid size sits at its floor: there
                // too `2xl` is at least `xl`, and never under 1.5 rem.
                let floor = x.max(1.5).min(y);
                assert_eq!(s.xxl.as_str(), format!("clamp({floor}rem, 4vw, {y}rem)"));
            }
        }
    }
    assert!(
        saved >= 8 && refused >= 4,
        "{saved} saved, {refused} refused"
    );
    // The smallest and the largest 2xl a site may set, beside steps that allow them.
    let small = with(json!({"scales": {"type": {"2xl": xxl.min}}}));
    assert!(small.check().is_ok());
    assert_eq!(
        small.scales().type_.steps.xxl.as_str(),
        "clamp(1.5rem, 4vw, 1.5rem)"
    );
    let large = with(json!({"scales": {"type": {"2xl": xxl.max, "display": display.max}}}));
    assert!(large.check().is_ok());
    assert_eq!(
        large.scales().type_.steps.xxl.as_str(),
        "clamp(1.5rem, 4vw, 4rem)"
    );
    // A site with a large `xl`: its `2xl` starts there, not at 1.5 rem, so a
    // phone never draws `2xl` under `xl`.
    let big = with(json!({"scales": {"type": {"xl": 2, "2xl": 2.5}}}));
    assert!(big.check().is_ok());
    assert_eq!(
        big.scales().type_.steps.xxl.as_str(),
        "clamp(2rem, 4vw, 2.5rem)"
    );
    let left = with(json!({"scales": {"type": {"xl": xl.max}}}));
    assert_eq!(
        left.scales().type_.steps.xxl.as_str(),
        "clamp(3rem, 4vw, 3rem)"
    );
    // Out of the range it is refused as any step is.
    for out in [xxl.min - 0.1, xxl.max + 0.1] {
        let t = with(json!({"scales": {"type": {"2xl": out}}}));
        assert!(t.check().is_err(), "{out}");
    }
}

#[test]
fn a_pinned_mode_changes_no_derived_byte_and_auto_is_stored_absent() {
    use karb_core::settings::SettingsGroup;
    let auto = ThemeSettings::default();
    let css = auto.derive().unwrap().css();
    assert!(serde_json::to_value(&auto).unwrap().get("mode").is_none());
    assert_eq!(auto.mode.pinned(), None);
    for mode in ["light", "dark"] {
        let t = with(json!({"mode": mode}));
        assert!(t.check().is_ok());
        assert_eq!(t.mode.pinned(), Some(mode));
        assert_eq!(serde_json::to_value(&t).unwrap()["mode"], mode);
        assert_eq!(t.derive().unwrap().css(), css, "{mode}");
    }
    assert!(
        serde_json::to_value(with(json!({"mode": "auto"})))
            .unwrap()
            .get("mode")
            .is_none()
    );
    let mut bad = serde_json::to_value(&auto).unwrap();
    bad["mode"] = json!("sepia");
    assert!(serde_json::from_value::<ThemeSettings>(bad).is_err());
}

#[tokio::test]
async fn a_stored_key_this_program_does_not_know_is_left_out_on_read_only() {
    use karb_core::settings::{Registry, SettingsStore};
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<ThemeSettings>();
    let store = SettingsStore::new(
        pool.clone(),
        std::sync::Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    let mut stored = serde_json::to_value(ThemeSettings::default()).unwrap();
    stored["primary"] = json!("#123456");
    stored["from_a_later_version"] = json!("x");
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('theme', ?, 1, 'system', '2026-01-01T00:00:00Z')"#,
    )
    .bind(stored.to_string())
    .execute(&pool)
    .await
    .unwrap();
    // The rest reads: the brand's colour is not lost with the unknown key.
    let read: ThemeSettings = store.get_typed().await.unwrap();
    assert_eq!(read.primary, "#123456");
    // Writing is as strict as before.
    let refused = store.check("theme", stored, karb_core::text::Lang::Fa);
    assert!(refused.is_err());
}
