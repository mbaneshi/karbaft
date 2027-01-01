//! One stored time format: a time that is kept is written by
//! `karb_core::clock::to_db` (fixed width, so the order of the text is the order
//! of the times). `to_rfc3339` writes another form, so every place that calls it
//! is named here, and a new one turns this test red. Old rows are not converted.
//!
//! The test reads the source: it does not see a `DateTime` that serde writes,
//! nor a `format` of its own.

use std::path::{Path, PathBuf};

#[path = "support/code_only.rs"]
mod code_only_support;
use code_only_support::code_only;

/// Today's places that keep what they write. The list only loses lines.
const STORED_TODAY: &[(&str, &str)] = &[
    ("hub/src/store.rs", "ts"),
    ("modules/content/src/lib.rs", "execute"),
    ("modules/content/src/lib.rs", "execute"),
    ("modules/content/src/lib.rs", "set_status"),
    ("modules/fleet/src/request.rs", "execute"),
    ("modules/fleet/src/request.rs", "start_job"),
    ("modules/leads/src/follow_up.rs", "execute"),
    ("modules/leads/src/follow_up.rs", "execute"),
    ("modules/leads/src/follow_up.rs", "execute"),
    ("server/src/fleet/jobs.rs", "apply"),
    ("server/src/fleet/jobs.rs", "apply"),
    ("server/src/fleet/jobs.rs", "certificate"),
    ("server/src/fleet/jobs.rs", "certificate"),
    ("visits/src/store/visits.rs", "stored"),
];

/// Calls that store nothing: a time said to a caller, sent by a host's agent, or
/// only compared in a query.
const NOT_STORED: &[(&str, &str)] = &[
    ("agent/src/verbs.rs", "backup_time"),
    ("agent/src/verbs.rs", "build_status"),
    ("core/src/agent_door.rs", "has_room"),
    // The time a read of whom a card messages is asked at.
    ("engine/src/brief_today.rs", "receiver"),
    ("modules/appointments/src/browse.rs", "answer"),
    ("modules/appointments/src/browse.rs", "slot_token"),
    ("modules/appointments/src/hours.rs", "outside"),
    ("public/src/rss.rs", "day_bounds"),
    ("server/src/api/fleet.rs", "add_today"),
    ("visits/src/api/bazdid.rs", "live"),
    ("visits/src/api/bazdid.rs", "live"),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !["tests", "target", "node_modules"].contains(&name.as_str()) {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

/// The function each call of `to_rfc3339` or `to_rfc3339_opts` stands in.
fn calls(code: &str) -> Vec<String> {
    code.match_indices("to_rfc3339")
        .map(|(at, _)| {
            let before = &code[..at];
            let name = before.rmatch_indices("fn ").find_map(|(i, _)| {
                let word = |c: char| c.is_alphanumeric() || c == '_';
                let whole = !before[..i].ends_with(word);
                let name: String = before[i + 3..].chars().take_while(|c| word(*c)).collect();
                (whole && !name.is_empty()).then_some(name)
            });
            name.unwrap_or_default()
        })
        .collect()
}

#[test]
fn a_stored_time_has_one_format() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    sources(&crates, &mut files);
    let mut found = Vec::new();
    for file in files {
        let code = code_only(&std::fs::read_to_string(&file).unwrap(), false);
        let short = file.strip_prefix(&crates).unwrap();
        let short = short.to_string_lossy().replace('\\', "/");
        found.extend(calls(&code).into_iter().map(|f| (short.clone(), f)));
    }
    found.sort();
    let mut listed: Vec<(String, String)> = STORED_TODAY
        .iter()
        .chain(NOT_STORED)
        .map(|(file, f)| ((*file).to_owned(), (*f).to_owned()))
        .collect();
    listed.sort();
    assert_eq!(
        found, listed,
        "a time that is stored is written with karb_core::clock::to_db; a call that \
         stores nothing is named in NOT_STORED, and a line whose call is gone leaves its list"
    );
}
