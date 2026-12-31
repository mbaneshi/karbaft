//! Who writes which table. Read from the source of every crate: a write is an
//! `INSERT INTO`, `REPLACE INTO`, `UPDATE x` or `DELETE FROM x` outside test
//! code. The writer of a line is its unit: a core module (`core:auth`), another
//! crate's name (`engine`, `server`), or a module crate (`modules/crm`).
//!
//! The rule: a table has one writing unit. The tables below have more than
//! one, each with its reason; nothing else may. A new second writer of any
//! table fails here, so moving code to another crate cannot hide a write. The
//! list may only get shorter: when a table is down to its owner, delete its
//! line (the test says so).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// (table, every unit allowed to write it, why). The first unit is the owner.
const SHARED: &[(&str, &[&str], &str)] = &[
    (
        "agent_message",
        &["engine", "core:retention"],
        "retention deletes expired rows",
    ),
    (
        "ai_invocation",
        &["core:capability", "core:retention"],
        "retention deletes expired rows",
    ),
    (
        "bot_turn",
        &["engine", "core:retention"],
        "retention deletes expired rows",
    ),
    (
        "changeset",
        &["core:changeset", "core:retention"],
        "retention deletes decided rows",
    ),
    (
        "chat_link_code",
        &["core:bot_link", "core:staff"],
        "switching a colleague off ends their chat codes in the same transaction",
    ),
    (
        "job_once",
        &["core:jobs", "core:retention"],
        "retention deletes finished rows",
    ),
    (
        "outbox",
        &["core:outbox", "core:retention", "engine"],
        "retention deletes sent rows; engine/src/store/brief.rs takes back the owner's brief \
         of an earlier day (a waiting one deleted, a failed one loses its text): the outbox is the \
         kernel's and one user is not enough for a core function",
    ),
    (
        "proposal",
        &["core:proposal", "engine"],
        "the engine's retention pass deletes its own old proposals",
    ),
    (
        "sessions",
        &["core:auth", "core:staff"],
        "switching a colleague off ends their sessions in the same transaction",
    ),
    (
        "setup_link",
        &["core:auth", "core:staff"],
        "staff issues and ends a colleague's sign-in link in its transaction",
    ),
    (
        "user_code",
        &["core:phone_signin", "core:staff", "core:user_code"],
        "switching a colleague off ends their sign-in codes in the same transaction",
    ),
    (
        "user_roles",
        &["core:auth", "core:staff"],
        "staff gives and changes a colleague's role",
    ),
    (
        "users",
        &["core:auth", "core:phone_signin", "core:staff"],
        "staff adds and switches colleagues; phone sign-in creates the user a new number belongs to",
    ),
    (
        "visit_session",
        &["core:retention", "visits"],
        "the visit recorder (crates/visits) writes; retention deletes old rows",
    ),
];

/// Writes whose table is filled in at run time (`INSERT INTO {}`): the test
/// cannot see which table they hit, so they are counted per file. A new one
/// fails until it is named here with a reason; the count may only fall.
const HIDDEN: &[(&str, usize, &str)] = &[
    (
        "core/src/entity/mod.rs",
        5,
        "the entity store: every entity type has its own table, named by the type",
    ),
    (
        "core/src/side_rows.rs",
        1,
        "a record's side rows go with it: only tables a module declared at boot",
    ),
    (
        "core/src/side_table.rs",
        5,
        "a declared side table: the name is checked against the module's own declarations (add, add many, set, drop)",
    ),
    (
        "daftar/src/put.rs",
        1,
        "the operator's emergency edit: command line, owner only, backup first",
    ),
];

/// The money book: its tables are written in one file, so many times. A line
/// there is only added or taken back, never changed but to blank a name. The
/// number only falls.
const BOOK: (&str, [&str; 3], usize) = (
    "modules/charges/src/book.rs",
    ["charges_line", "charges_expense", "charges_run"],
    8,
);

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

/// Every crate's `src` directory under `crates/` and `crates/modules/`.
fn source_files() -> Vec<PathBuf> {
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

/// `core:auth` for `crates/core/src/auth.rs` and `crates/core/src/auth/x.rs`,
/// `modules/crm` for a module crate, the crate's folder name for the rest.
/// `None` for test support that is not production code.
fn unit(path: &Path) -> Option<String> {
    let rel = path
        .canonicalize()
        .unwrap()
        .strip_prefix(root().canonicalize().unwrap().join("crates"))
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let parts: Vec<&str> = rel.split('/').collect();
    let file = parts.last().unwrap();
    if *file == "tests.rs" || *file == "testkit.rs" {
        return None;
    }
    Some(match parts[0] {
        "core" => format!("core:{}", parts[2].trim_end_matches(".rs")),
        "modules" => format!("modules/{}", parts[1]),
        other => other.to_owned(),
    })
}

/// What follows a write keyword: a table name, a name filled in at run time
/// (`{`), or neither.
enum Table {
    Named(String),
    Hidden,
}

fn table_after(line: &str, at: usize) -> Option<Table> {
    let rest = line[at..].trim_start_matches(['"', '`', '[']);
    if rest.starts_with('{') {
        return Some(Table::Hidden);
    }
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(Table::Named(name))
}

/// The tables a source line writes.
fn writes(line: &str) -> Vec<Table> {
    let mut out = Vec::new();
    for (key, needs) in [("INTO ", true), ("DELETE FROM ", false), ("UPDATE ", false)] {
        let mut from = 0;
        while let Some(at) = line[from..].find(key) {
            let start = from + at;
            from = start + 1;
            let before_ok = line[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
            let verb =
                !needs || line[..start].contains("INSERT") || line[..start].contains("REPLACE");
            if before_ok
                && verb
                && let Some(t) = table_after(line, start + key.len())
            {
                out.push(t);
            }
        }
    }
    out
}

/// True when the `#[cfg(test)]` at `lines[i]` opens a test module: the next
/// item after its attributes is a `mod`. A lone `#[cfg(test)]` on a function
/// or a constant is one item, and the code after it is still production code.
fn opens_test_module(lines: &[&str], i: usize) -> bool {
    lines[i + 1..]
        .iter()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with("#[") && !l.starts_with("//"))
        .is_some_and(|l| l.starts_with("mod ") || l.starts_with("pub mod "))
}

/// Tables written, by unit; and run-time-named writes, by file.
fn found() -> (BTreeMap<String, BTreeSet<String>>, BTreeMap<String, usize>) {
    let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut hidden: BTreeMap<String, usize> = BTreeMap::new();
    for file in source_files() {
        let Some(unit) = unit(&file) else { continue };
        let rel = file
            .canonicalize()
            .unwrap()
            .strip_prefix(root().canonicalize().unwrap().join("crates"))
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.trim().starts_with("#[cfg(test)]") && opens_test_module(&lines, i) {
                break;
            }
            if line.trim().starts_with("//") {
                continue;
            }
            for t in writes(line) {
                match t {
                    Table::Named(t) => {
                        map.entry(t).or_default().insert(unit.clone());
                    }
                    Table::Hidden => *hidden.entry(rel.clone()).or_default() += 1,
                }
            }
        }
    }
    (map, hidden)
}

#[test]
fn a_table_has_one_writer_unless_it_is_listed() {
    let (found, _) = found();
    let mut problems = Vec::new();
    for (table, units) in &found {
        let listed = SHARED.iter().find(|(t, _, _)| t == table);
        match listed {
            None if units.len() > 1 => problems.push(format!(
                "`{table}` is written by {units:?}; one unit may write a table. Move the write \
                 to the owner, or (with a reason) add the table to SHARED"
            )),
            Some((_, allowed, _)) => {
                let extra: Vec<_> = units
                    .iter()
                    .filter(|u| !allowed.contains(&u.as_str()))
                    .collect();
                if !extra.is_empty() {
                    problems.push(format!(
                        "`{table}` gained writers {extra:?}; allowed {allowed:?}"
                    ));
                }
            }
            None => {}
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn tables_written_by_two_modules() {
    // Not a guard (the one above is): the number `scripts/module-numbers` shows.
    let (found, _) = found();
    let two = found.iter().filter(|(_, units)| {
        let modules = units.iter().filter(|u| u.starts_with("modules/"));
        modules.count() > 1
    });
    println!("SIX tables_written_by_two_modules={}", two.count());
}

#[test]
fn the_shared_list_only_gets_shorter() {
    let (found, _) = found();
    let mut stale = Vec::new();
    for (table, allowed, _) in SHARED {
        match found.get(*table) {
            Some(units) if units.len() > 1 => {
                let gone: Vec<_> = allowed.iter().filter(|a| !units.contains(**a)).collect();
                if !gone.is_empty() {
                    stale.push(format!(
                        "`{table}` no longer written by {gone:?}: remove them from SHARED"
                    ));
                }
            }
            _ => stale.push(format!(
                "`{table}` has one writer now: delete its line from SHARED"
            )),
        }
    }
    assert!(stale.is_empty(), "\n{}", stale.join("\n"));
}

#[test]
fn a_write_that_hides_its_table_is_listed() {
    let (_, hidden) = found();
    let mut problems = Vec::new();
    for (file, n) in &hidden {
        let listed = HIDDEN
            .iter()
            .find(|(f, _, _)| f == file)
            .map_or(0, |(_, n, _)| *n);
        if *n > listed {
            problems.push(format!(
                "{file}: {n} writes name their table at run time, {listed} listed: this write \
                 hides its table. Name the table in the SQL, or list it in HIDDEN with a reason"
            ));
        }
    }
    for (file, listed, _) in HIDDEN {
        let n = hidden.get(*file).copied().unwrap_or(0);
        if n < *listed {
            problems.push(format!(
                "{file}: {n} hidden writes, {listed} listed: lower HIDDEN"
            ));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_money_book_is_written_in_one_file() {
    let (file, tables, allowed) = BOOK;
    let mut here = 0;
    for path in source_files() {
        let path = path.canonicalize().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        // The tables' own definitions name them: `BEFORE UPDATE ON`, no write.
        for line in text.lines().filter(|l| !l.trim().starts_with("//")) {
            for t in writes(line) {
                let Table::Named(t) = t else { continue };
                if !tables.contains(&t.as_str()) {
                    continue;
                }
                assert!(
                    path.ends_with(file),
                    "`{t}` is written in {path:?}, not {file}"
                );
                here += 1;
            }
        }
    }
    assert_eq!(here, allowed, "writes of the money book; only falls");
}
