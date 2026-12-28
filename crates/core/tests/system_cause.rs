//! A system actor's ledger row says `system` and nothing about which job or
//! tool wrote it, unless its cause does. This reads the source: every function
//! that makes a system actor sets a cause, or is listed below with what else
//! names the writer.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// `file under crates/`, `function`, and why its rows need no cause.
const WITHOUT_A_CAUSE: &[(&str, &str, &str)] = &[
    ("core/src/auth.rs", "system", "the constructor itself"),
    ("core/src/auth.rs", "job", "the constructor itself"),
    (
        "core/src/auth.rs",
        "insert_user",
        "event user.created with no command: the command line",
    ),
    (
        "core/src/bot_link.rs",
        "redeem",
        "event user.chat_linked has one writer",
    ),
    (
        "core/src/end_user.rs",
        "sweep",
        "passes the cause `retention` as an argument",
    ),
    (
        "core/src/entitlement.rs",
        "close_ended",
        "entitlement.ended with no command: the start of the server",
    ),
    (
        "core/src/module.rs",
        "build_gated",
        "a module switched with no command: the start of the server",
    ),
    (
        "core/src/phone_signin.rs",
        "set_phone",
        "event user.phone_set by the system: the command line",
    ),
    (
        "engine/src/assistant/turn.rs",
        "new",
        "the engine; not shown to reach the ledger",
    ),
    (
        "server/src/app.rs",
        "backfill_documents",
        "command document.backfill has one writer",
    ),
    (
        "server/src/booking.rs",
        "release_hold",
        "command appointment.release_hold by the system has one caller",
    ),
    (
        "server/src/content_deliver.rs",
        "deliver_once",
        "the content.publication commands have one caller",
    ),
    (
        "server/src/engine.rs",
        "engine_tick",
        "the engine; not shown to reach the ledger",
    ),
    (
        "server/src/main.rs",
        "data_import",
        "the row names operator:cli",
    ),
    (
        "server/src/main.rs",
        "entitlement_grant",
        "command entitlement.grant by the system: the command line",
    ),
    (
        "server/src/pack_demo_remove.rs",
        "touched",
        "reads the actor name, writes nothing",
    ),
    (
        "server/src/proactive.rs",
        "offer_seen",
        "command crm.offer.opened has one caller",
    ),
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.map(|e| e.expect("a directory entry").path()) {
        if path.is_dir() {
            if !["tests", "target"].iter().any(|d| path.ends_with(d)) {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs")
            && !["tests.rs", "testkit.rs"].iter().any(|f| path.ends_with(f))
        {
            out.push(path);
        }
    }
}

fn starts_a_function(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    if rest.starts_with("//") {
        return None;
    }
    let at = rest.find("fn ")?;
    if at > 0 && !rest[..at].ends_with(' ') {
        return None;
    }
    let name = &rest[at + 3..];
    let end = name.find(|c: char| !c.is_alphanumeric() && c != '_')?;
    (end > 0).then(|| &name[..end])
}

fn makes_a_system_actor(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or_default();
    code.contains("Actor::system()")
        || code.contains("Actor::job(")
        || code.trim_end().ends_with("kind: ActorKind::System,")
        || code.trim_end().ends_with("kind: auth::ActorKind::System,")
}

#[test]
fn a_system_actor_says_what_it_is() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    let mut found = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a source file");
        let code = text
            .split("\n#[cfg(test)]\nmod ")
            .next()
            .unwrap_or_default();
        let lines: Vec<&str> = code.lines().collect();
        let starts: Vec<usize> = (0..lines.len())
            .filter(|&i| starts_a_function(lines[i]).is_some())
            .collect();
        for (n, &from) in starts.iter().enumerate() {
            let to = starts.get(n + 1).copied().unwrap_or(lines.len());
            let body = &lines[from..to];
            if !body.iter().any(|l| makes_a_system_actor(l)) {
                continue;
            }
            if body
                .iter()
                .any(|l| l.contains("cause: Some(") || l.contains("cause = Some("))
            {
                continue;
            }
            let name = file.strip_prefix(&crates).expect("under crates/");
            found.insert((
                name.to_string_lossy().into_owned(),
                starts_a_function(lines[from])
                    .expect("a function")
                    .to_owned(),
            ));
        }
    }
    let listed: BTreeSet<(String, String)> = WITHOUT_A_CAUSE
        .iter()
        .map(|(file, function, _)| ((*file).to_owned(), (*function).to_owned()))
        .collect();
    let new: Vec<_> = found.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "a system actor without a cause: {new:#?}\nSet `cause` to what runs it, \
         or list the function with what else names the writer."
    );
    let gone: Vec<_> = listed.difference(&found).collect();
    assert!(
        gone.is_empty(),
        "no longer without a cause, take off the list: {gone:#?}"
    );
}
