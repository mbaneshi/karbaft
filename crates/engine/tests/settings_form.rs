//! The settings form's schema contract (#107): every kernel settings group
//! names each choice in Persian (`x-labels`), lists its visible fields in
//! order (`x-order`) and marks internal fields hidden. The dashboard's
//! Playwright suite answers `/v1/schema` and `/v1/theme/derive` from a
//! fixture written here, so its screens show exactly what the server sends.
//! Refresh it with `UPDATE_FIXTURES=1 cargo test -p karb-engine --test settings_form`.

use karb_core::capability::AiSettings;
use karb_core::notify::NotifySettings;
use karb_core::settings::Registry;
use karb_core::site::theme::{BrandPreset, ThemeSettings};
use karb_engine::agent::brain::Brain;
use karb_pages::settings::chrome::ChromeSettings;
use karb_pages::settings::layout::LayoutSettings;
use karb_pages::settings::site::SiteSettings;
use karb_pages::settings::theme::ThemeGroup;
use serde_json::{Map, Value, json};
use std::path::PathBuf;

fn registry() -> Registry {
    let mut r = Registry::new();
    r.register::<SiteSettings>();
    r.register::<ThemeGroup>();
    r.register::<ChromeSettings>();
    r.register::<LayoutSettings>();
    r.register::<Brain>();
    r.register::<AiSettings>();
    r.register::<NotifySettings>();
    r
}

/// Checks one object schema and the object schemas under its `$defs`.
fn check_object(where_: &str, s: &Value) {
    let props = s["properties"].as_object().expect("properties");
    for (name, field) in props {
        if let Some(values) = field["enum"].as_array() {
            let labels = field["x-labels"]
                .as_array()
                .unwrap_or_else(|| panic!("{where_}/{name}: an enum without x-labels"));
            assert_eq!(labels.len(), values.len(), "{where_}/{name}");
        }
        assert!(
            field["x-label"].as_str().is_some_and(|l| !l.is_empty()),
            "{where_}/{name}: no x-label"
        );
        if let Some(when) = field.get("x-show-when") {
            for (other, _) in when.as_object().expect("x-show-when is an object") {
                assert!(
                    props.contains_key(other),
                    "{where_}/{name}: x-show-when {other}"
                );
            }
        }
    }
    let mut visible: Vec<&str> = props
        .iter()
        .filter(|(_, f)| f["x-hidden"] != true)
        .map(|(k, _)| k.as_str())
        .collect();
    if visible.len() > 1 {
        let mut order: Vec<&str> = s["x-order"]
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: no x-order"))
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        order.sort_unstable();
        visible.sort_unstable();
        assert_eq!(
            order, visible,
            "{where_}: x-order must list every visible field once"
        );
    }
}

#[test]
fn every_kernel_group_is_labelled_ordered_and_hides_internals() {
    let schemas = registry().schemas();
    for g in schemas["groups"].as_array().unwrap() {
        let name = g["group"].as_str().unwrap();
        check_object(name, &g["schema"]);
        if let Some(defs) = g["schema"]["$defs"].as_object() {
            for (d, s) in defs {
                if s.get("properties").is_some() {
                    check_object(&format!("{name}/$defs/{d}"), s);
                }
            }
        }
    }
    let theme = &schemas["groups"][1]["schema"];
    assert_eq!(theme["properties"]["derivation_version"]["x-hidden"], true);
    assert_eq!(
        theme["properties"]["density"]["x-labels"],
        json!(["جمع‌وجور", "راحت"])
    );
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/e2e/fixtures/settings.json")
}

/// `/v1/schema` for the kernel groups, and `/v1/theme/derive` for the
/// default theme with each brand preset (the dashboard e2e mock picks the
/// answer by `preset`), trimmed to the fields the preview reads.
fn fixture() -> Value {
    let mut derive = Map::new();
    for p in [
        BrandPreset::Orosi,
        BrandPreset::Firouzeh,
        BrandPreset::Anar,
        BrandPreset::Zafaran,
        BrandPreset::Sang,
        BrandPreset::Custom,
    ] {
        let t = ThemeSettings {
            preset: p,
            ..Default::default()
        };
        let d = t.derive().expect("every preset derives");
        // Trimmed to what the preview reads (bands, checks and css left out).
        let full = d.to_json();
        derive.insert(
            p.id().to_owned(),
            json!({
                "ok": true,
                "derivation_version": full["derivation_version"],
                "modes": full["modes"],
                "statics": full["statics"],
                "verdict": { "pass": full["verdict"]["pass"], "adjusted": full["verdict"]["adjusted"] },
            }),
        );
    }
    json!({
        "schema": registry().schemas(),
        "defaults": {
            "site": serde_json::to_value(SiteSettings::default()).unwrap(),
            "theme": serde_json::to_value(ThemeSettings::default()).unwrap(),
            "chrome": serde_json::to_value(ChromeSettings::default()).unwrap(),
            "layout": serde_json::to_value(LayoutSettings::default()).unwrap(),
            "brain": serde_json::to_value(Brain::default()).unwrap(),
            "ai": serde_json::to_value(AiSettings::default()).unwrap(),
            "notify": serde_json::to_value(NotifySettings::default()).unwrap(),
        },
        "derive": derive,
    })
}

#[test]
fn dashboard_fixture_is_current() {
    let want = serde_json::to_string_pretty(&fixture()).unwrap() + "\n";
    let path = fixture_path();
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "{} is stale; run UPDATE_FIXTURES=1 cargo test -p karb-engine --test settings_form",
        path.display()
    );
}
