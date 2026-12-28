//! The free value (docs/architecture/UI_ENGINE.md, point 5): what reads, what
//! is refused, and that one value has one written form.

use karb_core::theme::free::{Free, StepOr};
use karb_core::theme::scale::{Responsive, SpaceStep};
use karb_core::theme::see_through::seen;
use karb_core::theme::{Input, Mode, ModeTokens, PRESETS, Rgb, derive};
use serde_json::{Value, json};

fn reads(v: &Value) -> Free {
    serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"))
}

fn refused(v: Value) {
    assert!(
        serde_json::from_value::<Free>(v.clone()).is_err(),
        "{v} was read"
    );
}

fn red() -> Value {
    json!({"l": 0.628, "c": 0.2577, "h": 29.23, "a": 1})
}

fn paint() -> Value {
    json!({"light": red(), "dark": red()})
}

#[test]
fn every_kind_is_written_as_it_was_read() {
    let (paint, role) = (paint(), json!({"role": "text.muted"}));
    for v in [
        json!({"len": 1.5, "unit": "rem"}),
        json!({"len": -24, "unit": "px"}),
        json!({"len": 100, "unit": "%"}),
        json!({"deg": -12.25}),
        role.clone(),
        paint.clone(),
        json!({"kind": "linear", "angle": {"deg": 90},
               "stops": [{"color": paint, "at": 0}, {"color": role, "at": 100}]}),
        json!({"kind": "radial",
               "stops": [{"color": paint, "at": 0}, {"color": paint, "at": 40.5}]}),
    ] {
        assert_eq!(serde_json::to_value(reads(&v)).unwrap(), v);
    }
}

#[test]
fn a_free_colour_has_one_spelling() {
    let role = json!({"role": "text.muted"});
    refused(red());
    refused(json!({"l": 0.5}));
    refused(json!({"light": red()}));
    refused(json!({"dark": red()}));
    refused(json!({"light": red(), "dark": null}));
    // A role stands bare; inside a mode it would be a second spelling.
    refused(json!({"light": role, "dark": role}));
}

#[test]
fn the_screen_is_outside_and_the_mode_inside() {
    type Key = Responsive<StepOr<SpaceStep>>;
    let right = json!({"base": paint(), "desktop": paint()});
    let read: Key = serde_json::from_value(right.clone()).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), right);
    let reverse = json!({"light": {"base": red()}, "dark": {"base": red()}});
    assert!(serde_json::from_value::<Key>(reverse).is_err());
    refused(json!({"light": {"base": red()}, "dark": red()}));
}

/// The hex a colour is painted as after it was written at the type's decimals.
fn painted(colour: Rgb, tokens: &ModeTokens) -> Option<(Rgb, u8)> {
    let o = colour.to_oklch();
    let q = |x: f64, s: f64| (x * s).round() / s;
    let lch = json!({"l": q(o.l, 1e5), "c": q(o.c, 1e5), "h": q(o.h, 100.0) % 360.0, "a": 1});
    let Free::Colour(held) = reads(&json!({"light": lch, "dark": lch})) else {
        panic!("not a colour")
    };
    seen(held, Mode::Light, tokens)
}

/// Every preset's brand colour and a sample of all hex colours come back the
/// same.
#[test]
fn a_hex_colour_survives_being_stored() {
    let p = &PRESETS[0];
    let derived = derive(&Input::with_colors(p.primary, p.accent)).unwrap();
    let tokens = &derived.modes[&Mode::Light];
    let step = || (0..=255u8).step_by(5);
    let sample = step().flat_map(|r| step().flat_map(move |g| step().map(move |b| Rgb(r, g, b))));
    let changed: Vec<String> = PRESETS
        .iter()
        .flat_map(|p| [p.primary, p.accent])
        .chain(sample)
        .filter(|&c| painted(c, tokens) != Some((c, 255)))
        .map(|c| c.to_string())
        .collect();
    assert!(
        changed.is_empty(),
        "{} changed: {:?}",
        changed.len(),
        &changed[..changed.len().min(5)]
    );
}

#[test]
fn a_number_has_one_written_form() {
    let v: Value = serde_json::from_str(r#"{"len": 1.50, "unit": "rem"}"#).unwrap();
    let out = serde_json::to_string(&reads(&v)).unwrap();
    assert_eq!(out, r#"{"len":1.5,"unit":"rem"}"#);
    let out = serde_json::to_string(&reads(&json!({"deg": 90.0}))).unwrap();
    assert_eq!(out, r#"{"deg":90}"#);
}

#[test]
fn more_decimals_than_the_type_holds_are_refused() {
    refused(json!({"len": 1.234, "unit": "rem"}));
    refused(json!({"len": 1.500000001, "unit": "rem"}));
    refused(json!({"deg": 0.001}));
    for (key, value) in [
        ("l", 0.628001),
        ("c", 0.200001),
        ("h", 29.001),
        ("a", 0.0001),
    ] {
        let mut lch = red();
        lch[key] = json!(value);
        refused(json!({"light": lch, "dark": red()}));
    }
}

#[test]
fn nothing_that_is_css_reads() {
    refused(json!({"len": "calc(100% - 2px)", "unit": "px"}));
    refused(json!({"len": 1, "unit": "em"}));
    refused(json!({"role": "var(--x)"}));
    refused(json!({"url": "https://example.com/a.png"}));
    refused(json!("12px"));
    refused(json!(12));
}

#[test]
fn an_object_is_one_kind_and_nothing_more() {
    refused(json!({}));
    refused(json!({"len": 1, "unit": "px", "deg": 3}));
    refused(json!({"len": 1, "unit": "px", "extra": true}));
    refused(json!({"len": 1}));
    refused(json!({"len": 1, "unit": "px", "light": red(), "dark": red()}));
    refused(json!({"role": "text.muted", "light": red(), "dark": red()}));
    refused(json!({"role": "text.muted", "kind": "radial"}));
    refused(json!({"unit": "px"}));
}

#[test]
fn a_value_per_screen_is_not_a_free_value() {
    for key in ["base", "tablet", "desktop"] {
        refused(json!({"role": "text.muted", (key): 1}));
        refused(json!({ (key): {"len": 1, "unit": "rem"} }));
        refused(json!({"len": 1, "unit": "rem", (key): 1}));
    }
}

#[test]
fn outside_its_bounds_a_number_is_refused() {
    refused(json!({"len": 5000, "unit": "px"}));
    refused(json!({"len": 101, "unit": "%"}));
    refused(json!({"deg": 361}));
    let mut last = red();
    last["h"] = json!(359.99);
    reads(&json!({"light": last, "dark": last}));
    for (key, value) in [("l", 1.001), ("c", 0.5), ("h", 360.0), ("a", -0.1)] {
        let mut lch = red();
        lch[key] = json!(value);
        refused(json!({"light": red(), "dark": lch}));
    }
}

#[test]
fn a_gradient_holds_two_to_five_stops_in_order() {
    let stop = |at: u32| json!({"color": {"role": "text.default"}, "at": at});
    let linear = |stops: Vec<Value>| json!({"kind": "linear", "angle": {"deg": 0}, "stops": stops});
    refused(linear(vec![stop(0)]));
    refused(linear((0..6).map(|i| stop(i * 10)).collect()));
    refused(linear(vec![stop(60), stop(40)]));
    refused(linear(vec![stop(0), stop(101)]));
    refused(json!({"kind": "linear", "stops": [stop(0), stop(100)]}));
    refused(json!({"kind": "radial", "angle": {"deg": 1}, "stops": [stop(0), stop(100)]}));
    reads(&linear((0..5).map(|i| stop(i * 25)).collect()));
}

#[test]
fn a_step_and_a_free_value_stand_side_by_side() {
    type Key = Responsive<StepOr<SpaceStep>>;
    for v in [
        json!("l"),
        json!({"len": 2, "unit": "rem"}),
        json!({"base": "s", "desktop": {"len": 4, "unit": "rem"}}),
        json!({"base": {"len": 1, "unit": "rem"}, "tablet": "l"}),
    ] {
        let read: Key = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert_eq!(serde_json::to_value(read).unwrap(), v);
    }
    for v in [json!("12px"), json!({"base": {"base": "l"}})] {
        assert!(serde_json::from_value::<Key>(v).is_err());
    }
}
