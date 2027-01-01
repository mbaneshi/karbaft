//! The boundary between the kernel, the server and the modules can only get
//! better. Eight leaks are counted here; none may grow, and when one shrinks the
//! same pull request must write the smaller number into `boundary_ratchet.json`.
//!
//! Why the rule exists (the sentence a failure prints): a module that is
//! reached by name from the server, or that holds a database connection, cannot
//! be added, switched off or replaced on its own, so every such line makes the
//! next module harder to build.
//!
//! The eight counts (all line counts, reproducible with a text search):
//! - L1  server SQL naming a table of a module, of files, packs or the engine
//!   (`crates/server/src`, `crates/packs/src`): after `FROM|INTO|UPDATE|JOIN|TABLE`,
//!   or a module's table as a quoted name handed to SQL the server runs itself
//! - L2  a module crate depending on another module crate (`Cargo.toml`)
//! - L3  `sqlx::` in module source (`crates/modules/*/src`, its `src/sql` apart, and the
//!   shared programs beside them, `crates/core/tests/support/shared_programs.rs`)
//! - L4  a module id as a string literal in server source, outside test code;
//!   a JSON key or an index that spells an id is not counted
//! - L5  a write (`INSERT INTO`, `UPDATE x`, `DELETE FROM`) in server source,
//!   outside the named bookkeeping files and outside test code
//! - L6  `pool.begin()` in any crate's source outside test code: a deferred
//!   transaction past the write queue (#608); a line that names `read_pool` is
//!   a read and is skipped. The queue's own file (`crates/core/src/db.rs`) is
//!   the one place that begins a queued write.
//!   `begin_with(` and a raw `"BEGIN IMMEDIATE"` are not counted here:
//!   `crates/core/tests/write_rule.rs` refuses them, with a number of lines per
//!   allowed file. That rule cannot see a plain `pool.begin()`; this one does.
//! - L7  SQL in a module's source naming another module's table, outside test
//!   code: after `FROM|INTO|UPDATE|JOIN|TABLE` (so `DELETE FROM` too), with or
//!   without a quote, or as a quoted entity table (`"crm_crm_…"`). Zero since
//!   channels reads a contact through the CRM: its limit is 0.
//! - L8  the fields of the server's `AppState` (`crates/server/src/app.rs`):
//!   each is one more thing every address can reach. A row that leaves takes
//!   its own fields with it in the same commit (`docs/architecture/LEAVES.md`).
//!
//! Counting is plain text on purpose: no parser, no new dependency, a few
//! milliseconds. A count can be fooled by a rename; the ratchet stops drift, it
//! is not a proof. The first real reduction (L1, booking) is its own change.

#[path = "../../core/tests/support/shared_programs.rs"]
mod programs;

use programs::shared_programs;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const BASELINE: &str = include_str!("boundary_ratchet.json");

const WHY: &str = "Why this test exists: a module that the server names, or that holds a raw database connection, cannot be added, switched off or replaced on its own, so every such line makes the next module harder to build.";

/// Bookkeeping the server writes by design (idempotency keys, the
/// heartbeat); L5 does not count these. Paths are relative to
/// `crates/server/src`.
const BOOKKEEPING: &[&str] = &["api/keyed.rs", "health.rs"];

/// What one leak found: file key -> line numbers.
type Found = BTreeMap<String, Vec<usize>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn rel(path: &Path) -> String {
    let full = std::fs::canonicalize(path).unwrap();
    let base = std::fs::canonicalize(root()).unwrap();
    full.strip_prefix(base)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

fn lines_of(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap()
        .split('\n')
        .map(str::to_owned)
        .collect()
}

fn add(found: &mut Found, key: String, line: usize) {
    found.entry(key).or_default().push(line);
}

/// Module crates: directories of `crates/modules` with a `Cargo.toml`, except
/// the wiring crate `all`.
fn module_dirs() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root().join("crates/modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("Cargo.toml").is_file())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .filter(|n| n != "all")
        .collect();
    names.sort();
    names
}

/// The directories whose code is held as a module's: every module, and the
/// shared programs beside them. The files service brought its own SQL along;
/// `debt_guard.rs` counts it apart (`FILES_HOLD`), its `sqlx::` lines too.
fn held_dirs() -> Vec<PathBuf> {
    let modules = root().join("crates/modules");
    let mut dirs: Vec<PathBuf> = module_dirs().iter().map(|m| modules.join(m)).collect();
    dirs.extend(shared_programs(&root()));
    dirs.retain(|dir| !dir.ends_with("crates/files"));
    dirs
}

/// The id each module declares in its `module.toml` (first `id = "..."`).
fn module_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for dir in module_dirs() {
        let file = root().join("crates/modules").join(dir).join("module.toml");
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        for line in text.split('\n') {
            let Some(rest) = line.strip_prefix("id") else {
                continue;
            };
            let Some(rest) = rest.trim_start().strip_prefix('=') else {
                continue;
            };
            let Some(rest) = rest.trim_start().strip_prefix('"') else {
                continue;
            };
            if let Some(end) = rest.find('"') {
                ids.push(rest[..end].to_owned());
                break;
            }
        }
    }
    ids
}

fn server_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    rust_files(&root().join("crates/server/src"), &mut files);
    // Left the server on 31 December; held to the same lists.
    rust_files(&root().join("crates/packs/src"), &mut files);
    files
}

/// Tables of files and of packs, which no module id begins:
/// `(table, the owner's crate)`.
const OWNED: &[(&str, &str)] = &[
    ("storage_object", "crates/files"),
    ("storage_quota", "crates/files"),
    ("storage_share", "crates/files"),
    ("storage_variant", "crates/files"),
    ("pack_seed", "crates/packs"),
];

/// The tables of the modules and of the engine, by their lines in
/// `docs/architecture/TABLES.md`, which `h0_safety.rs` holds to a fresh site.
fn owners_tables() -> Vec<String> {
    let ids = module_ids();
    let page = std::fs::read_to_string(root().join("docs/architecture/TABLES.md")).unwrap();
    page.lines()
        .filter_map(|line| {
            let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);
            let table = cells.next()?.trim_matches('`');
            let owner = cells.next()?;
            (owner == "engine" || ids.iter().any(|id| id == owner)).then(|| table.to_owned())
        })
        .collect()
}

/// The lines of `text` (lower case) where a table `theirs` says yes to is
/// named after `FROM|INTO|UPDATE|JOIN|TABLE`, across line ends, and the
/// tables that follow it after commas.
fn named_after_a_keyword(text: &str, theirs: &dyn Fn(&str) -> bool) -> Vec<usize> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let gap = |c: char| c.is_whitespace() || "\\\"`'".contains(c);
    let mut lines = Vec::new();
    for kw in ["from", "into", "update", "join", "table"] {
        for (at, _) in text.match_indices(kw) {
            let mut rest = &text[at + kw.len()..];
            if text[..at].ends_with(word) || !rest.starts_with(gap) {
                continue;
            }
            loop {
                rest = rest.trim_start_matches(gap);
                let name = &rest[..rest.find(|c| !word(c)).unwrap_or(rest.len())];
                if theirs(name) {
                    lines.push(text[..text.len() - rest.len()].matches('\n').count() + 1);
                }
                // One alias, `AS` or not, may stand before the comma.
                rest = rest[name.len()..].trim_start();
                rest = rest.strip_prefix("as ").unwrap_or(rest);
                rest = rest.trim_start().trim_start_matches(word).trim_start();
                match rest.strip_prefix(',') {
                    Some(more) if !name.is_empty() => rest = more,
                    _ => break,
                }
            }
        }
    }
    lines
}

/// L1: a table of a module (`<its id>_…`, ADR 0022), of the engine, or of
/// [`OWNED`], outside the owner's own crate: after a keyword, in any case and
/// over a line's end, or its whole name in quotes, since a name that reaches
/// SQL through a variable is found by no other search.
///
/// Each line in the baseline is a debt with an owner:
/// - leads: `api/brief.rs` (who gets the morning card) and `proactive.rs` (the
///   unanswered enquiries). No named read for them: they go with
///   `m.follow_ups`, in the assistant's row, which asks for the same two.
/// - fleet: `api/fleet.rs`. Shop: `home_links.rs`. CRM: `problem.rs`, which knows its payments'
///   table by name to word a refused deletion.
/// - files: `storage.rs`, `api/storage_small.rs`, `end_users.rs`.
/// - packs: `api/studio.rs`. The engine: two lines of `proactive.rs`.
fn l1() -> Found {
    let ids = module_ids();
    let mut prefixes: Vec<String> = ids.iter().map(|id| format!("{id}_")).collect();
    prefixes.extend(["appointment_".to_owned(), "engine_".to_owned()]);
    let tables = owners_tables();
    let mut found = Found::new();
    for file in server_files() {
        let path = rel(&file);
        let others: Vec<&str> = OWNED
            .iter()
            .filter(|(_, owner)| !path.starts_with(&format!("{owner}/")))
            .map(|(table, _)| *table)
            .collect();
        let text = std::fs::read_to_string(&file).unwrap();
        let theirs = |name: &str| {
            prefixes.iter().any(|p| name.starts_with(p.as_str())) || others.contains(&name)
        };
        let mut lines = named_after_a_keyword(&text.to_ascii_lowercase(), &theirs);
        let quoted: Vec<String> = tables
            .iter()
            .map(String::as_str)
            .chain(others.iter().copied())
            .map(|t| format!("\"{t}\""))
            .collect();
        for (i, line) in text.split('\n').enumerate() {
            // Also the start of a quoted name, for one made by `format!`.
            if quoted.iter().any(|q| line.contains(q.as_str()))
                || ids.iter().any(|id| line.contains(&format!("\"{id}_{id}_")))
                || line.contains("\"appointments_")
            {
                lines.push(i + 1);
            }
        }
        lines.sort_unstable();
        lines.dedup();
        for line in lines {
            add(&mut found, path.clone(), line);
        }
    }
    found
}

/// The ways of writing that once passed.
#[test]
fn l1_reads_over_line_ends_small_letters_and_commas() {
    let theirs = |name: &str| name.starts_with("leads_");
    let found = |sql: &str| named_after_a_keyword(&sql.to_ascii_lowercase(), &theirs);
    assert_eq!(found("SELECT id FROM\n    leads_lead"), [2]);
    assert_eq!(found("SELECT id FROM \\\n leads_lead"), [2]);
    assert_eq!(found("select id from leads_lead"), [1]);
    assert_eq!(found("FROM users u, leads_lead AS l"), [1]);
    assert_eq!(found("FROM users WHERE a = 1, leads_lead"), [0; 0]);
    assert_eq!(found("wherefrom leads_lead"), [0; 0]);
}

/// L2: a line in a module's `Cargo.toml` that starts with another module's crate name.
fn l2() -> Found {
    let modules = module_dirs();
    let mut found = Found::new();
    for dir in held_dirs() {
        let manifest = dir.join("Cargo.toml");
        let own = dir.file_name().unwrap().to_string_lossy().into_owned();
        let is_module = dir.starts_with(root().join("crates/modules"));
        for (i, line) in lines_of(&manifest).iter().enumerate() {
            let t = line.trim();
            for other in modules.iter().filter(|o| !is_module || **o != own) {
                let name = format!("karb-module-{other}");
                if t.starts_with(&format!("{name} ")) || t.starts_with(&format!("{name}=")) {
                    add(&mut found, format!("{} -> {name}", rel(&manifest)), i + 1);
                }
            }
        }
    }
    found
}

/// L3: `sqlx::` in a module's source.
fn l3() -> Found {
    let mut found = Found::new();
    for dir in held_dirs() {
        let mut files = Vec::new();
        rust_files(&dir.join("src"), &mut files);
        // A module's `src/sql` holds the reads that may stay SQL; their rules and
        // their number are in `core/tests/debt_guard.rs`.
        files.retain(|file| !file.parent().is_some_and(|dir| dir.ends_with("src/sql")));
        for file in files {
            for (i, line) in lines_of(&file).iter().enumerate() {
                if line.contains("sqlx::") {
                    add(&mut found, rel(&file), i + 1);
                }
            }
        }
    }
    found
}

/// L4: a module id between double quotes, in server source, outside test
/// code (as L5 and L6: a test names a module to set up its site).
fn l4() -> Found {
    let quoted: Vec<String> = module_ids().iter().map(|id| format!("\"{id}\"")).collect();
    let mut found = Found::new();
    for file in server_files() {
        for (i, line) in lines_of(&file).iter().enumerate() {
            if line.trim().starts_with("#[cfg(test)]") {
                break;
            }
            if quoted.iter().any(|q| names_a_module(line, q)) {
                add(&mut found, rel(&file), i + 1);
            }
        }
    }
    found
}

/// L7: a line of a module's source, outside test code, that names another
/// module's table in SQL. A module's tables are `<its id>_…` (ADR 0022).
fn l7() -> Found {
    const KEYWORDS: [&str; 5] = ["FROM", "INTO", "UPDATE", "JOIN", "TABLE"];
    let ids = module_ids();
    let mut found = Found::new();
    for dir in held_dirs() {
        let own_file = dir.join("module.toml");
        let own = module_ids_in(&own_file);
        let others: Vec<&String> = ids.iter().filter(|id| Some(*id) != own.as_ref()).collect();
        let mut files = Vec::new();
        rust_files(&dir.join("src"), &mut files);
        for file in files {
            if file.file_name().is_some_and(|n| n == "tests.rs") {
                continue;
            }
            for (i, line) in lines_of(&file).iter().enumerate() {
                if line.trim().starts_with("#[cfg(test)]") {
                    break;
                }
                let mut hit = others
                    .iter()
                    .any(|id| line.contains(&format!("\"{id}_{id}_")));
                for kw in KEYWORDS {
                    let needle = format!("{kw} ");
                    let mut from = 0;
                    while let Some(at) = line[from..].find(&needle) {
                        let rest = line[from + at + needle.len()..]
                            .trim_start_matches(' ')
                            .trim_start_matches(['"', '`', '\'']);
                        if others.iter().any(|id| rest.starts_with(&format!("{id}_"))) {
                            hit = true;
                        }
                        from += at + 1;
                    }
                }
                if hit {
                    add(&mut found, rel(&file), i + 1);
                }
            }
        }
    }
    found
}

/// The id one `module.toml` declares, if it has one.
fn module_ids_in(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    text.split('\n').find_map(|line| {
        let rest = line.strip_prefix("id")?.trim_start().strip_prefix('=')?;
        let rest = rest.trim_start().strip_prefix('"')?;
        rest.find('"').map(|end| rest[..end].to_owned())
    })
}

/// Whether `quoted` (an id in double quotes) stands in `line` as a module's
/// name. A JSON key (`"content": …`) or an index (`x["licenses"]`) is a word
/// that happens to spell an id, not the module: it is not counted.
fn names_a_module(line: &str, quoted: &str) -> bool {
    line.match_indices(quoted).any(|(at, _)| {
        let after = line[at + quoted.len()..].trim_start();
        let before = line[..at].trim_end();
        let key = after.starts_with(':') && !after.starts_with("::");
        let index = before.ends_with('[') && after.starts_with(']');
        !key && !index
    })
}

/// `UPDATE` followed by a lower-case table name, not part of a longer word.
fn has_update(line: &str) -> bool {
    let mut from = 0;
    while let Some(at) = line[from..].find("UPDATE ") {
        let start = from + at;
        let before_ok = line[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let after_ok = line[start + 7..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_');
        if before_ok && after_ok {
            return true;
        }
        from = start + 1;
    }
    false
}

/// L5: a write in server source, outside bookkeeping files and test code.
fn l5() -> Found {
    let src = root().join("crates/server/src");
    let mut found = Found::new();
    for file in server_files() {
        let inside = file
            .strip_prefix(&src)
            .unwrap_or(
                file.strip_prefix(root().join("crates/packs/src"))
                    .unwrap_or(&file),
            )
            .to_string_lossy()
            .replace('\\', "/");
        if BOOKKEEPING
            .iter()
            .any(|b| inside == *b || inside.starts_with(b))
        {
            continue;
        }
        for (i, line) in lines_of(&file).iter().enumerate() {
            if line.trim().starts_with("#[cfg(test)]") {
                break;
            }
            if line.contains("INSERT INTO ") || line.contains("DELETE FROM ") || has_update(line) {
                add(&mut found, rel(&file), i + 1);
            }
        }
    }
    found
}

/// Every crate's source directory: `crates/*/src` and `crates/modules/*/src`.
fn all_source_files() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for top in std::fs::read_dir(root().join("crates")).unwrap() {
        let top = top.unwrap().path();
        if top.file_name().is_some_and(|n| n == "modules") {
            for m in std::fs::read_dir(&top).unwrap() {
                dirs.push(m.unwrap().path().join("src"));
            }
        } else {
            dirs.push(top.join("src"));
        }
    }
    let mut files = Vec::new();
    for dir in dirs {
        rust_files(&dir, &mut files);
    }
    files
}

/// L6: `pool.begin()` outside test code, a deferred transaction past the write
/// queue (`crates/core/src/db.rs` is where the queue begins its own). The other
/// forms (`begin_with(`, a raw `BEGIN IMMEDIATE`) are `write_rule.rs`'s.
fn l6() -> Found {
    let queue = root().join("crates/core/src/db.rs");
    let mut found = Found::new();
    for file in all_source_files() {
        if file == queue {
            continue;
        }
        for (i, line) in lines_of(&file).iter().enumerate() {
            if line.trim().starts_with("#[cfg(test)]") {
                break;
            }
            if line.contains("pool.begin()") && !line.contains("read_pool") {
                add(&mut found, rel(&file), i + 1);
            }
        }
    }
    found
}

/// L8: the lines of `struct AppState` that declare a field. Comments and
/// attributes are skipped; a field behind a feature is counted.
fn l8() -> Found {
    let file = root().join("crates/server/src/app.rs");
    let mut found = Found::new();
    let mut inside = false;
    for (i, line) in lines_of(&file).iter().enumerate() {
        if line.starts_with("pub struct AppState {") {
            inside = true;
        } else if inside && line.starts_with('}') {
            break;
        } else if let Some(rest) = line.strip_prefix("    ")
            && inside
            && rest.starts_with(|c: char| c.is_ascii_lowercase())
            && rest.contains(':')
        {
            add(&mut found, format!("{} AppState", rel(&file)), i + 1);
        }
    }
    found
}

fn baseline(leak: &str) -> BTreeMap<String, usize> {
    let all: Value = serde_json::from_str(BASELINE).expect("boundary_ratchet.json is valid JSON");
    all[leak]
        .as_object()
        .unwrap_or_else(|| panic!("boundary_ratchet.json has no object for {leak}"))
        .iter()
        .map(|(k, v)| (k.clone(), v.as_u64().expect("a count") as usize))
        .collect()
}

/// Fails when any file has more lines than its baseline (naming the file and
/// the lines), or fewer (asking for the smaller number in the same change).
fn check(leak: &str, what: &str, found: &Found) {
    let base = baseline(leak);
    let mut grew = Vec::new();
    let mut shrank = Vec::new();
    let keys: std::collections::BTreeSet<&String> = base.keys().chain(found.keys()).collect();
    for key in keys {
        let allowed = base.get(key).copied().unwrap_or(0);
        let lines = found.get(key).cloned().unwrap_or_default();
        if lines.len() > allowed {
            let at: Vec<String> = lines.iter().map(|n| format!("{key}:{n}")).collect();
            grew.push(format!(
                "  {key}: {} now, {allowed} allowed. Lines: {}",
                lines.len(),
                at.join(", ")
            ));
        } else if lines.len() < allowed {
            shrank.push(format!(
                "  \"{key}\": {}   (was {allowed}{})",
                lines.len(),
                if lines.is_empty() {
                    "; remove the entry"
                } else {
                    ""
                }
            ));
        }
    }
    let total: usize = found.values().map(Vec::len).sum();
    assert!(
        grew.is_empty(),
        "{leak} ({what}) grew, total now {total}:\n{}\nRemove these lines, or go through the module's own command or the sdk instead. {WHY}",
        grew.join("\n")
    );
    assert!(
        shrank.is_empty(),
        "{leak} ({what}) got smaller, total now {total}. Good: write the smaller numbers into crates/server/tests/boundary_ratchet.json in this same change:\n{}\n{WHY}",
        shrank.join("\n")
    );
}

#[test]
fn l1_server_sql_naming_module_tables() {
    check("L1", "server SQL naming another owner's table", &l1());
}

#[test]
fn l2_module_depends_on_module() {
    check(
        "L2",
        "a module crate depending on another module crate",
        &l2(),
    );
}

#[test]
fn l3_module_source_names_sqlx() {
    check("L3", "`sqlx::` in module source", &l3());
}

#[test]
fn l4_module_id_literals_in_server() {
    check(
        "L4",
        "module ids as string literals in server source",
        &l4(),
    );
}

#[test]
fn l5_writes_beside_the_door() {
    check(
        "L5",
        "writes in server source outside the named bookkeeping",
        &l5(),
    );
}

#[test]
fn l6_deferred_transactions_beside_the_write_queue() {
    check(
        "L6",
        "`pool.begin()`, a deferred transaction past the write queue",
        &l6(),
    );
}

/// Zero, and it stays zero: a module that reads or writes another module's
/// table breaks when that module changes its rows, is switched off or is
/// replaced, and nothing in the owner shows the reader exists. Ask the owner
/// through its own command or function instead.
#[test]
fn l7_module_sql_naming_another_modules_table() {
    check(
        "L7",
        "SQL in module source naming another module's table",
        &l7(),
    );
}

#[test]
fn l8_fields_of_the_servers_state() {
    check("L8", "fields of the server's `AppState`", &l8());
}

#[test]
fn the_walk_finds_what_it_counts() {
    // A silent zero would pass every test above; make sure the walk is real.
    assert!(server_files().len() > 40, "server walk found too few files");
    assert!(
        module_dirs().len() >= 15,
        "module walk found too few crates"
    );
    assert!(module_ids().len() >= 15, "module ids found too few");
    assert!(
        all_source_files().len() > 300,
        "source walk found too few files"
    );
}
