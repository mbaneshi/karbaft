//! An error put into words of our own (`anyhow!("…: {e}")`) loses its kind: the
//! database's then passes for one bad row in `CommandError::row_fault`, and a
//! timed job goes on in silence where it must stop. `.context("…")` says the
//! same and keeps the kind.
//!
//! So every place in the modules, the kernel and `karb-site` stands in [`KNOWN`], with how
//! many there are in a file. The list is closed: one more is red.
//!
//! Not seen: an error made into words without its name between the marks, as
//! `anyhow!(e.to_string())` or `anyhow!(format!(…))`; a reader looks for those.

#[path = "support/code_only.rs"]
mod code_only;

use code_only::code_only;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `file: how many, how many of them may hold the database's error`. The rest
/// are about a text of our own that doesn't parse, a setting or a schema.
/// None of them is called in a loop that asks `row_fault` (31 December 2026).
const KNOWN: &str = "
core/src/auth.rs: 1, 0
core/src/config.rs: 1, 0
core/src/entity/agent_read.rs: 1, 0
core/src/entity/mod.rs: 3, 0
core/src/named_read.rs: 1, 0
core/src/settings/mod.rs: 3, 0
core/src/site/change.rs: 1, 0
core/src/wallet.rs: 4, 2
modules/charges/src/setup.rs: 1, 1
modules/crm/src/offer.rs: 1, 1
modules/redirects/src/lib.rs: 1, 1
modules/work/src/pass.rs: 1, 1
site/src/changeset.rs: 3, 0
";

/// The names an error goes by.
const NAMES: [&str; 5] = ["e", "err", "error", "why", "cause"];

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" && name != "target" {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// What stands between the bracket `text` begins with and its partner; a
/// bracket inside a string doesn't count.
fn inside(text: &str) -> &str {
    let (mut depth, mut quoted, mut escaped) = (0, false, false);
    for (at, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return &text[1..at];
                }
            }
            _ => {}
        }
    }
    text
}

/// How many times `code` puts an error into words, over several lines too.
fn error_in_words(code: &str) -> usize {
    let mut found = 0;
    for call in ["anyhow!(", "bail!(", "ensure!(", "Error::msg("] {
        for (at, _) in code.match_indices(call) {
            let words = inside(&code[at + call.len() - 1..]);
            let named = NAMES.iter().any(|name| {
                let argument = |part: &str| part.trim().trim_start_matches('&') == *name;
                words.contains(&format!("{{{name}}}"))
                    || words.contains(&format!("{{{name}:"))
                    || words.split(',').skip(1).any(argument)
            });
            found += usize::from(named);
        }
    }
    found
}

#[test]
fn no_further_error_is_put_into_words() {
    let mut files = Vec::new();
    sources(&crates().join("modules"), &mut files);
    sources(&crates().join("core/src"), &mut files);
    sources(&crates().join("site/src"), &mut files);
    let mut found = BTreeMap::new();
    for file in files {
        let code = code_only(&std::fs::read_to_string(&file).unwrap(), true);
        let n = error_in_words(&code);
        if n > 0 {
            let name = file.strip_prefix(crates()).unwrap();
            found.insert(name.to_string_lossy().replace('\\', "/"), n);
        }
    }
    let known: BTreeMap<String, usize> = KNOWN
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(file, n)| {
            (
                file.to_owned(),
                n.split(',').next().unwrap().parse().unwrap(),
            )
        })
        .collect();
    let mut wrong = Vec::new();
    for file in found.keys().chain(known.keys()) {
        let of = |list: &BTreeMap<String, usize>| list.get(file).copied().unwrap_or(0);
        let (now, listed) = (of(&found), of(&known));
        if now > listed {
            wrong.push(format!(
                "{file}: {now} errors put into words, {listed} known: use .context(\"…\")"
            ));
        } else if now < listed {
            wrong.push(format!("{file}: it fell to {now}, lower it from {listed}"));
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_reader_sees_what_it_must() {
    let of = |code: &str| error_in_words(&code_only(code, true));
    for seen in [
        r#"x.map_err(|e| anyhow!("no: {e}"))"#,
        r#"x.map_err(|e| anyhow::anyhow!("no ({}): {e:?}", id(1)))"#,
        "bail!(\n    \"no {}: {}\",\n    id,\n    err\n)",
        r#"ensure!(ok, "no: {error:#}")"#,
    ] {
        assert_eq!(of(seen), 1, "{seen}");
    }
    for not in [
        r#"x.context("no")"#,
        r#"anyhow!("slot.taken")"#,
        r#"anyhow!("no {id}"); e"#,
        r#"// anyhow!("no: {e}")"#,
        r#"tracing::warn!("no: {e}")"#,
    ] {
        assert_eq!(of(not), 0, "{not}");
    }
}
