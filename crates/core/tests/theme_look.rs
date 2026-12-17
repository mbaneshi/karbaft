//! The theme's `look`: a named set of shape and surface choices that never
//! touches a colour, so every site keeps its contrast guarantees.

use karb_core::site::theme::ThemeSettings;
use serde_json::{Value, json};

fn stored() -> Value {
    serde_json::to_value(ThemeSettings::default()).unwrap()
}

#[test]
fn the_default_look_is_classic() {
    assert_eq!(stored()["look"], "classic");
}

#[test]
fn a_theme_stored_before_looks_loads_as_classic() {
    let mut v = stored();
    v.as_object_mut().unwrap().remove("look");
    let t: ThemeSettings = serde_json::from_value(v).expect("an old theme still loads");
    assert_eq!(serde_json::to_value(&t).unwrap()["look"], "classic");
}

#[test]
fn every_look_round_trips_and_an_unknown_one_is_refused() {
    for id in [
        "classic",
        "soft",
        "minimal",
        "civic",
        "editorial",
        "bento",
        "neo",
        "nature",
        "haft-rang",
        "girih",
        "orosi",
    ] {
        let mut v = stored();
        v["look"] = json!(id);
        let t: ThemeSettings = serde_json::from_value(v).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(serde_json::to_value(&t).unwrap()["look"], id);
    }
    let mut v = stored();
    v["look"] = json!("nope");
    assert!(serde_json::from_value::<ThemeSettings>(v).is_err());
}

#[test]
fn the_schema_offers_each_look_with_a_persian_name() {
    let schema = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
    let look = &schema["properties"]["look"];
    let ids = look["enum"].as_array().expect("an inline enum");
    let labels = look["x-labels"].as_array().expect("one label per id");
    assert_eq!(ids.len(), 11);
    assert_eq!(ids.len(), labels.len());
    assert!(labels.iter().all(|l| {
        l.as_str()
            .is_some_and(|s| s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)))
    }));
}

#[test]
fn choosing_a_look_does_not_change_a_single_derived_colour() {
    let base = ThemeSettings::default();
    let mut other = base.clone();
    other.look = serde_json::from_value(json!("orosi")).unwrap();
    assert_eq!(base.derive().unwrap().css(), other.derive().unwrap().css());
}
