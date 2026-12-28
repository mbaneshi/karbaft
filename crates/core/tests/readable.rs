//! A page whose text fails the readability measure is not saved (the founder,
//! 28 December), on three conditions; each has its test here.

use karb_core::theme::finding::{FileKind, Finding, Level, Measure, Nearest};
use karb_core::theme::free::Role;
use karb_core::theme::readable::{VEILS, on_veil, unreadable};
use karb_core::theme::{Derived, Input, PRESETS, derive};
use serde_json::{Value, json};

fn look() -> Derived {
    let p = &PRESETS[0];
    derive(&Input::with_colors(p.primary, p.accent)).unwrap()
}

fn picture_box(id: &str, scrim: &str) -> Value {
    json!({"id": id, "type": "box", "props": {"backdrop": "f1"},
           "style": {"surface": "inverse", "scrim": scrim}, "children": []})
}

fn page(blocks: Vec<Value>) -> Value {
    json!({"slug": "a", "title": "t", "published": false,
           "doc": {"sections": [{"blocks": blocks}]}})
}

// Condition 1: the refusal names the nearest value that passes.
#[test]
fn the_offered_value_passes() {
    let new = page(vec![picture_box("b", "soft")]);
    let found = unreadable(&new, None, &look());
    assert_eq!(found[0].at, "/doc/sections/0/blocks/0/style/scrim");
    assert!(found[0].found < found[0].limit);
    assert_eq!(found[0].nearest, Some(Nearest::Veil("strong")));
    let taken = page(vec![picture_box("b", "strong")]);
    assert!(unreadable(&taken, None, &look()).is_empty());
}

#[test]
fn where_no_veil_passes_a_text_colour_that_does_is_offered() {
    for (veil, _) in VEILS {
        let (_, nearest) = on_veil(Role::TextMuted, veil, &look()).expect("muted text fails");
        assert_eq!(nearest, Some(Nearest::Text(Role::TextDefault)), "{veil}");
    }
    assert_eq!(on_veil(Role::TextDefault, "strong", &look()), None);
}

// Condition 2: what was stored is not refused again; what is added or changed is measured.
#[test]
fn a_stored_veil_stays_through_an_unrelated_change() {
    let old = page(vec![picture_box("b", "soft")]);
    let words = json!({"id": "w", "type": "paragraph", "props": {"text": "new"}});
    let new = page(vec![words, picture_box("b", "soft")]);
    assert!(unreadable(&new, [&old], &look()).is_empty());
}

#[test]
fn a_veil_added_or_changed_is_measured() {
    let old = page(vec![picture_box("b", "strong")]);
    let changed = page(vec![picture_box("b", "soft")]);
    assert_eq!(unreadable(&changed, [&old], &look()).len(), 1);
    let old = page(vec![picture_box("b", "soft")]);
    let copied = page(vec![picture_box("b", "soft"), picture_box("c", "soft")]);
    assert_eq!(unreadable(&copied, [&old], &look()).len(), 1);
}

/// Condition 3: every finding here stops a visitor, so none only warns; a
/// draft is measured like a public page.
#[test]
fn unreadable_text_is_refused_in_a_draft_too() {
    let draft = page(vec![picture_box("b", "soft")]);
    assert_eq!(unreadable(&draft, None, &look()).len(), 1);
}

/// One shape for a refusal and a warning, the same for a person's screen and
/// for the assistant.
#[test]
fn a_finding_says_what_how_much_and_whether_it_stops() {
    let refused = &unreadable(&page(vec![picture_box("b", "soft")]), None, &look())[0];
    let data = serde_json::to_value(refused).unwrap();
    assert_eq!(data["measure"], "contrast");
    assert_eq!(data["level"], "refuse");
    assert_eq!(data["limit"], 4.5);
    assert_eq!(data["nearest"], json!({"veil": "strong"}));
    let warned = Finding {
        measure: Measure::PageWeight,
        level: Level::Warn,
        found: 3_000_000.0,
        limit: 2_000_000.0,
        at: String::new(),
        nearest: Some(Nearest::File {
            kind: FileKind::Picture,
            name: "/media/a".into(),
            bytes: 1_500_000,
            most: Some(900_000),
        }),
    };
    let data = serde_json::to_value(warned).unwrap();
    assert_eq!(data["level"], "warn");
    assert_eq!(data["measure"], "page_weight");
    assert_eq!(data["nearest"]["file"]["kind"], "picture");
    assert_eq!(data["nearest"]["file"]["most"], 900_000);
}

/// The opacities measured here are the ones the server draws.
#[test]
fn the_measured_veils_are_the_drawn_ones() {
    let css = include_str!("../../server/src/style.rs");
    for (name, alpha) in VEILS {
        let drawn = format!("{:.2}", f64::from(alpha) / 255.0);
        let drawn = drawn.trim_start_matches('0');
        assert!(css.contains(&format!("\"{drawn}\"")), "{name} {drawn}");
    }
}
