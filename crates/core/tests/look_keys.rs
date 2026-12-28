//! A new field of the look's or the palette's type stops this file from
//! compiling, and a new key in their schema turns it red: first a release that
//! reads the key, live, then the one that stores it. The full guard is
//! `shapes.txt` (`karb-server`, `names_list.rs`), not this list.
//!
//! v0.18.40 is the first release that keeps the owner's look beside a top-level
//! key it does not know. A top-level key waits in `site::theme::LATER_KEYS`;
//! inside `palette` or `scales` nothing tolerates one yet.

use karb_core::site::theme::{LATER_KEYS, ThemeSettings};
use karb_core::theme::palette::{Palette, Stops};
use serde_json::Value;
use std::collections::BTreeSet;

fn keys(v: &Value, at: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                if k == "properties" {
                    for (name, p) in x.as_object().into_iter().flatten() {
                        let path = format!("{at}{name}");
                        keys(p, &format!("{path}."), out);
                        out.insert(path);
                    }
                } else if !k.starts_with("x-") {
                    keys(x, at, out);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| keys(x, at, out)),
        _ => {}
    }
}

const LOOK_KEYS: &str = "accent body_face density derivation_version heading_face look motion \
    preset primary roundness type_pair palette palette.ground palette.blends palette.blends.blend-1 \
    palette.blends.blend-1.from palette.blends.blend-1.to palette.blends.blend-2 \
    palette.blends.blend-2.from palette.blends.blend-2.to palette.blends.blend-3 \
    palette.blends.blend-3.from palette.blends.blend-3.to palette.tones palette.tones.tone-1 \
    palette.tones.tone-2 palette.tones.tone-3 palette.tones.tone-4 palette.tones.tone-5 \
    palette.tones.tone-6 scales scales.motion scales.motion.base scales.motion.distance \
    scales.motion.fast scales.radius scales.radius.card scales.radius.control scales.screen \
    scales.screen.desktop scales.screen.small scales.screen.tablet scales.space scales.space.2xl \
    scales.space.2xs scales.space.3xl scales.space.l scales.space.m scales.space.s scales.space.xl \
    scales.space.xs scales.type scales.type.2xl scales.type.display scales.type.heading_weight \
    scales.type.lg scales.type.sm scales.type.xl scales.width scales.width.narrow scales.width.page";

/// The palette's schema is written by hand, so its struct could gain a field
/// the schema does not show. A new field stops this file from compiling.
fn _every_field(t: ThemeSettings, p: Palette, s: Stops) {
    let ThemeSettings {
        preset: _,
        primary: _,
        accent: _,
        look: _,
        type_pair: _,
        roundness: _,
        density: _,
        motion: _,
        heading_face: _,
        body_face: _,
        scales: _,
        palette: _,
        derivation_version: _,
    } = t;
    let Palette {
        ground: _,
        tones: _,
        blends: _,
    } = p;
    let Stops { from: _, to: _ } = s;
}

#[test]
fn the_look_holds_no_key_that_no_release_reads() {
    let schema = schemars::generate::SchemaSettings::default()
        .with(|s| s.inline_subschemas = true)
        .into_generator()
        .into_root_schema_for::<ThemeSettings>();
    let mut held = BTreeSet::new();
    keys(&serde_json::to_value(schema).unwrap(), "", &mut held);
    let named: BTreeSet<String> = LOOK_KEYS.split_whitespace().map(str::to_owned).collect();
    let added: Vec<_> = held.difference(&named).collect();
    assert!(
        added.is_empty(),
        "{added:?} can be stored and no release is named as reading it: first a release that \
         reads the key, live, then the one that stores it (LOOK_KEYS, tests/look_keys.rs)"
    );
    let gone: Vec<_> = named.difference(&held).collect();
    assert!(
        gone.is_empty(),
        "{gone:?} is stored by sites and no longer read"
    );
    for key in LATER_KEYS {
        assert!(
            !held.contains(key),
            "{key} is only to be read, and the type writes it"
        );
    }
}
