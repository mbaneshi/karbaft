//! No key of the stored look is written before a release reads it: the type
//! holds exactly the keys named in `stored_shapes::LOOK_KEYS`.

use karb_core::site::theme::{LATER_KEYS, ThemeSettings};
use karb_core::stored_shapes::LOOK_KEYS;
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
         reads the key, live, then the one that stores it (stored_shapes::LOOK_KEYS)"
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
