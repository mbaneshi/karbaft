//! The free value (docs/architecture/UI_ENGINE.md, point 5): what reads, what
//! is refused, and that one value has one written form.

use karb_core::theme::free::{Free, StepOr};
use karb_core::theme::scale::{Responsive, SpaceStep};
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

#[test]
fn every_kind_is_written_as_it_was_read() {
    let red = json!({"l": 0.628, "c": 0.258, "h": 29.2, "a": 1});
    let role = json!({"role": "text.muted"});
    for v in [
        json!({"len": 1.5, "unit": "rem"}),
        json!({"len": -24, "unit": "px"}),
        json!({"len": 100, "unit": "%"}),
        json!({"deg": -12.25}),
        red.clone(),
        role.clone(),
        json!({"light": red}),
        json!({"light": red, "dark": role}),
        json!({"kind": "linear", "angle": {"deg": 90},
               "stops": [{"color": red, "at": 0}, {"color": role, "at": 100}]}),
        json!({"kind": "radial",
               "stops": [{"color": red, "at": 0}, {"color": red, "at": 40.5}]}),
    ] {
        assert_eq!(serde_json::to_value(reads(&v)).unwrap(), v);
    }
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
    refused(json!({"l": 0.6281, "c": 0.2, "h": 29, "a": 1}));
    refused(json!({"l": 0.6, "c": 0.2, "h": 29.25, "a": 1}));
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
    refused(json!({"l": 0.5, "c": 0.1, "h": 10}));
    refused(json!({"light": {"role": "text.muted"}, "dark": null}));
}

#[test]
fn a_value_per_screen_is_not_a_free_value() {
    for key in ["base", "tablet", "desktop"] {
        refused(json!({ (key): {"len": 1, "unit": "rem"} }));
        refused(json!({"len": 1, "unit": "rem", (key): 1}));
    }
}

#[test]
fn outside_its_bounds_a_number_is_refused() {
    refused(json!({"len": 5000, "unit": "px"}));
    refused(json!({"len": 101, "unit": "%"}));
    refused(json!({"deg": 361}));
    refused(json!({"l": 1.001, "c": 0, "h": 0, "a": 1}));
    refused(json!({"l": 0.5, "c": 0.5, "h": 0, "a": 1}));
    refused(json!({"l": 0.5, "c": 0.1, "h": 0, "a": -0.1}));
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
