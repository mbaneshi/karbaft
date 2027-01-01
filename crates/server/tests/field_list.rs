//! Every field a record type or a settings group ever had stands in
//! `fields.txt`. A field that leaves its type is still kept on stored rows
//! (docs/architecture/unknown-fields.md), so its name must not be lost: mark
//! its line ` gone` and, one version later, name it in `RETIRED`. A name
//! marked `gone` is never a field again.
//!
//! A settings field's name is not changed except by a change of shape
//! (`SettingsGroup::upgrade`), which rewrites what is stored.
//!
//! `UPDATE_FIELDS=1 cargo test -p karb-server --test field_list` adds the lines
//! of new fields; it removes and marks nothing.

use karb_core::config::Config;
use karb_server::app::{build_state, capabilities};
use std::collections::{BTreeMap, BTreeSet};

const LIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fields.txt");

#[tokio::test]
async fn a_field_that_has_gone_has_its_name_in_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let caps = capabilities(&config).unwrap();
    let state = build_state(config, karb_modules::all(), caps)
        .await
        .unwrap();
    let doc = karb_server::contract::export(&state);

    // `type` or `settings:group` -> the fields of this build.
    let mut now: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (list, key, prefix) in [("records", "type", ""), ("settings", "group", "settings:")] {
        for entry in doc[list].as_array().unwrap() {
            let name = format!("{prefix}{}", entry[key].as_str().unwrap());
            let fields = entry["schema"]["properties"].as_object();
            let fields = fields.into_iter().flat_map(|f| f.keys().cloned());
            now.entry(name).or_default().extend(fields);
        }
    }
    assert!(now.len() > 10, "the contract lists the types");

    let text = std::fs::read_to_string(LIST).unwrap_or_default();
    let mut lines: BTreeSet<String> = text.lines().map(str::to_owned).collect();
    if std::env::var_os("UPDATE_FIELDS").is_some() {
        for (name, fields) in &now {
            for field in fields {
                let gone = format!("{name}.{field} gone");
                if !lines.contains(&gone) {
                    lines.insert(format!("{name}.{field}"));
                }
            }
        }
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(LIST, text).unwrap();
    }

    let mut wrong = Vec::new();
    for (name, fields) in &now {
        for field in fields {
            if !lines.contains(&format!("{name}.{field}")) {
                wrong.push(format!("{name}.{field}: a new field, not in fields.txt"));
            }
        }
    }
    for line in lines.iter().filter(|l| !l.ends_with(" gone")) {
        let (name, field) = line.rsplit_once('.').unwrap();
        // A type this build does not have cannot be judged.
        if now.get(name).is_some_and(|f| !f.contains(field)) {
            wrong.push(format!("{line}: gone from its type, mark the line ` gone`"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// No real record type declares a change of shape yet: one that does has the
/// command `<type>.settle`.
#[tokio::test]
async fn no_type_of_this_build_changes_its_shape_yet() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let caps = capabilities(&config).unwrap();
    let state = build_state(config, karb_modules::all(), caps)
        .await
        .unwrap();
    let doc = karb_server::contract::export(&state);
    let commands = doc["commands"].as_array().unwrap();
    assert!(!commands.is_empty(), "the contract lists the commands");
    let changed: Vec<&str> = commands
        .iter()
        .filter_map(|c| c["name"].as_str()?.strip_suffix(".settle"))
        .collect();
    assert!(
        changed.is_empty(),
        "{changed:?}: the first real type to change its shape? First the two guards \
         of docs/architecture/change-of-shape.md (`writes: true` only where the release \
         before read the same change; no SQL or Find names a field being changed), \
         then the founder's yes; there-and-back takes a changed row that day."
    );
}
