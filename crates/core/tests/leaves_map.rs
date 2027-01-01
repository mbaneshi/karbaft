//! `docs/architecture/LEAVES.md`: what leaves the server and the kernel.
//!
//! Every file of `crates/server/src` and `crates/core/src` stands in exactly
//! one row of that page, and the first two numbers of a row may only fall:
//! - lines: lines still at the old place (tests inside the file included);
//! - doors: distinct names the row uses that a module may not use, that is
//!   kernel names outside `core::sdk` and names of server files in another row.
//!
//! - calls: names of the row that files outside it use, each once per file.
//!   Written down, not limited: a page is no reason to refuse a call.
//!
//! A rise needs its reason in the same commit, one line for each number:
//! `Raises: leaves:<row>:<lines|doors> old -> new: why` (`scripts/boundary-rises`).
//! A fall passes; write it down with the first command below. The rows that
//! stay have no limit: only their lines are counted.
//!
//! Doors are found by reading `use` lines and paths outside test code. A name
//! reached through a method or a macro is not seen: the number is a lower bound.
//!
//!   UPDATE_LEAVES=1 scripts/boundary-check             write today's numbers
//!   LEAVES_ROW=Booking cargo test -p karb-core --test leaves_map -- --nocapture

#[path = "support/code_only.rs"]
mod code_only;

use code_only::code_only as lex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const PAGE: &str = "docs/architecture/LEAVES.md";
/// The crates whose every file has a row: the server, the kernel, and every
/// crate that took lines from either since the count began.
const CRATES: [&str; 26] = [
    "languages",
    "server",
    "assistant",
    "core",
    "base",
    "tree",
    "look",
    "markdown",
    "theme",
    "words",
    "views",
    "media",
    "files",
    "packs",
    "pages",
    "brand",
    "sheet",
    "site",
    "public",
    "visits",
    "notices",
    "fleet-net",
    "engine",
    "providers/disk",
    "providers/fleet_http",
    "plans",
];

/// A crate older than the count, of which only what came from the server or the
/// kernel is counted: its own code never stood in a row. Every other crate in
/// `CRATES` is counted whole.
const PARTS: [(&str, &[&str]); 1] = [(
    "engine",
    &[
        "agent/",
        "owner_alerts.rs",
        "chat.rs",
        "brief.rs",
        "brief_today.rs",
        "store/brief.rs",
        "desk.rs",
        "proactive.rs",
        "store/proactive.rs",
    ],
)];

/// The crates that took no line from the server or the kernel since the count
/// began. A crate that does moves up into `CRATES` and gets a row. The modules
/// (`crates/modules/`) are not listed: a module is where a row goes.
/// By their paths: the bare name of one is a folder that no code may read
/// (`scripts/test-ci-legs.sh`).
const NO_ROW: [&str; 17] = [
    "crates/agent",
    "crates/contract",
    "crates/countries",
    "crates/daftar",
    "crates/docs",
    "crates/fleet-proto",
    "crates/hub",
    "crates/providers/bale",
    "crates/providers/ifthenpay",
    "crates/providers/kavenegar",
    "crates/providers/mellipayamak",
    "crates/providers/openai_compat",
    "crates/providers/s3",
    "crates/providers/smsgate",
    "crates/providers/stripe",
    "crates/providers/zarinpal",
    "crates/providers/zibal",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn src(krate: &str) -> PathBuf {
    root().join("crates").join(krate).join("src")
}

/// `server/api/keyed.rs`: the name a file has on the page.
fn all_files() -> BTreeSet<String> {
    fn walk(dir: &Path, head: &str, out: &mut BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{head}/{}", path.file_name().unwrap().to_string_lossy());
            if path.is_dir() {
                walk(&path, &name, out);
            } else {
                out.insert(name);
            }
        }
    }
    let mut out = BTreeSet::new();
    for krate in CRATES {
        walk(&src(krate), krate, &mut out);
    }
    out.retain(|file| {
        PARTS.iter().all(|(krate, parts)| {
            file.strip_prefix(krate)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_none_or(|rest| parts.iter().any(|part| rest.starts_with(part)))
        })
    });
    out
}

/// The crate of `CRATES` a file is in, and its path under `src`.
fn split(file: &str) -> (&'static str, &str) {
    CRATES
        .into_iter()
        .find_map(|k| Some((k, file.strip_prefix(k)?.strip_prefix('/')?)))
        .unwrap_or_else(|| panic!("{file}: in no crate of the list"))
}

fn text_of(file: &str) -> String {
    let (krate, rest) = split(file);
    std::fs::read_to_string(src(krate).join(rest)).unwrap()
}

// --- the page --------------------------------------------------------------

struct Row {
    name: String,
    /// `None` for a row that stays: it has no limit.
    limit: Option<(usize, usize)>,
    places: Vec<String>,
}

fn stays(name: &str) -> bool {
    name.starts_with("Stays")
}

fn number(cell: &str) -> usize {
    let digits: String = cell.chars().filter(char::is_ascii_digit).collect();
    digits
        .parse()
        .unwrap_or_else(|_| panic!("{PAGE}: no number in {cell:?}"))
}

/// The table's rows with the files listed for each. A row without a list, or
/// a list without a row, is an error.
fn read_page(page: &str) -> Result<Vec<Row>, String> {
    let mut lists = BTreeMap::new();
    let files = page.split_once("\n## Files\n").ok_or("no \"## Files\"")?.1;
    for line in files.lines() {
        if let Some((name, rest)) = line.strip_prefix("- **").and_then(|l| l.split_once("**")) {
            let places: Vec<String> = rest
                .split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect();
            if lists.insert(name.to_owned(), places).is_some() {
                return Err(format!("{name}: two lists of files"));
            }
        }
    }
    let mut rows = Vec::new();
    for line in page
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Row "))
    {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() != 7 {
            return Err(format!("not a row: {line}"));
        }
        let name = cells[1].to_owned();
        let places = lists
            .remove(&name)
            .ok_or(format!("{name}: no list of files"))?;
        let limit = (!stays(&name)).then(|| (number(cells[3]), number(cells[4])));
        rows.push(Row {
            name,
            limit,
            places,
        });
    }
    match lists.keys().next() {
        Some(name) => Err(format!("{name}: a list of files and no row")),
        None => Ok(rows),
    }
}

/// File -> row name, and every way the page and the tree disagree.
fn owners(rows: &[Row], files: &BTreeSet<String>) -> (BTreeMap<String, String>, Vec<String>) {
    let (mut owner, mut wrong) = (BTreeMap::new(), Vec::new());
    for row in rows {
        for place in &row.places {
            let hits: Vec<&String> = files
                .iter()
                .filter(|f| *f == place || (place.ends_with('/') && f.starts_with(place.as_str())))
                .collect();
            if hits.is_empty() {
                wrong.push(format!("{place} ({}) is not in the tree", row.name));
            }
            for file in hits {
                if let Some(first) = owner.insert(file.clone(), row.name.clone()) {
                    wrong.push(format!("{file} stands twice: {first}, {}", row.name));
                }
            }
        }
    }
    wrong.extend(
        files
            .iter()
            .filter(|f| !owner.contains_key(*f))
            .map(|f| format!("{f} stands in no row")),
    );
    (owner, wrong)
}

// --- the doors -------------------------------------------------------------

type Names = Vec<String>;

/// `a::{b, c::{d as e}}` as whole paths; `self` is the module itself.
fn expand(tree: &str, head: &[String], out: &mut Vec<Names>) {
    let parts = |s: &str| -> Names {
        s.split("::")
            .map(|p| p.split_whitespace().next().unwrap_or("").to_owned())
            .filter(|p| !p.is_empty() && p != "self")
            .collect()
    };
    let mut head = head.to_vec();
    let Some(open) = tree.find('{') else {
        head.extend(parts(tree));
        out.push(head);
        return;
    };
    head.extend(parts(&tree[..open]));
    let inner = &tree[open + 1..tree.rfind('}').unwrap_or(tree.len())];
    let (mut depth, mut start) = (0, 0);
    for (i, c) in inner.char_indices().chain([(inner.len(), ',')]) {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                if !inner[start..i].trim().is_empty() {
                    expand(&inner[start..i], &head, out);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where `word` stands as a whole word that does not follow `::`.
fn starts_of(code: &str, word: &str) -> Vec<usize> {
    code.match_indices(word)
        .map(|(at, _)| at)
        .filter(|&at| {
            !code[..at].ends_with(|c| is_word(c) || c == ':')
                && !code[at + word.len()..].starts_with(is_word)
        })
        .collect()
}

/// The path that starts at `at`: `crate::public::load_page`.
fn path_at(code: &str, at: usize) -> Names {
    let mut names = Vec::new();
    let mut rest = &code[at..];
    loop {
        let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        if end == 0 {
            return names;
        }
        names.push(rest[..end].to_owned());
        match rest[end..].strip_prefix("::") {
            Some(next) => rest = next,
            None => return names,
        }
    }
}

/// `code` in two: the trees of its `use` lines, and the rest.
fn split_uses(code: &str) -> (Vec<String>, String) {
    let (mut trees, mut rest, mut from) = (Vec::new(), String::new(), 0);
    for at in starts_of(code, "use") {
        if at < from || !code[at + 3..].starts_with(char::is_whitespace) {
            continue;
        }
        let Some(end) = code[at..].find(';') else {
            break;
        };
        trees.push(code[at + 3..at + end].to_owned());
        rest.push_str(&code[from..at]);
        from = at + end + 1;
    }
    rest.push_str(&code[from..]);
    (trees, rest)
}

/// Module path -> file, for one crate.
fn modules(krate: &str, files: &BTreeSet<String>) -> BTreeMap<Names, String> {
    files
        .iter()
        .filter_map(|f| {
            let path = f
                .strip_prefix(krate)?
                .strip_prefix('/')?
                .strip_suffix(".rs")?;
            let mut names: Names = path.split('/').map(str::to_owned).collect();
            if names.last().is_some_and(|n| n == "mod") {
                names.pop();
            }
            Some((names, f.clone()))
        })
        .collect()
}

/// A name and the file it stands in; an empty name is the file as a whole.
type Door = (String, String);

struct Tree {
    modules: BTreeMap<&'static str, BTreeMap<Names, String>>,
}

impl Tree {
    fn resolve(&self, krate: &str, path: &[String]) -> Option<Door> {
        (1..=path.len()).rev().find_map(|n| {
            let file = self.modules[krate].get(&path[..n])?;
            Some((file.clone(), path.get(n).cloned().unwrap_or_default()))
        })
    }

    /// Everything `file` names in the two crates.
    fn uses(&self, file: &str) -> BTreeSet<Door> {
        let mut found = BTreeSet::new();
        let (krate, _) = split(file);
        let Some((here, _)) = self.modules[krate].iter().find(|(_, f)| *f == file) else {
            return found;
        };
        let code = lex(&text_of(file), false);
        let (trees, rest) = split_uses(&code);
        let mut paths = Vec::new();
        for tree in &trees {
            expand(tree, &[], &mut paths);
        }
        for word in ["crate", "super", "karb_core", "karb_server"] {
            paths.extend(
                starts_of(&rest, word)
                    .into_iter()
                    .map(|at| path_at(&rest, at)),
            );
        }
        for path in paths {
            let Some((first, tail)) = path.split_first() else {
                continue;
            };
            let (target, full) = match first.as_str() {
                "crate" => (krate, tail.to_vec()),
                "super" => (
                    krate,
                    [&here[..here.len().saturating_sub(1)], tail].concat(),
                ),
                "karb_core" => ("core", tail.to_vec()),
                "karb_server" => ("server", tail.to_vec()),
                _ => continue,
            };
            match self.resolve(target, &full) {
                // `use karb_core::settings;` and then `settings::load`.
                Some((module, name)) if name.is_empty() => {
                    for at in starts_of(&rest, &full[full.len() - 1]) {
                        if let Some(item) = path_at(&rest, at).get(1) {
                            found.insert((module.clone(), item.clone()));
                        }
                    }
                }
                Some(door) => {
                    found.insert(door);
                }
                None => {}
            }
        }
        found
    }

    /// What `core::sdk` hands to a module.
    fn open(&self) -> BTreeSet<Door> {
        let code = lex(&text_of("core/sdk.rs"), false);
        let mut paths = Vec::new();
        for tree in split_uses(&code).0 {
            expand(&tree, &[], &mut paths);
        }
        paths
            .iter()
            .filter(|p| p.first().is_some_and(|f| f == "crate"))
            .filter_map(|p| self.resolve("core", &p[1..]))
            .collect()
    }
}

/// A door is open when `core::sdk` hands it on, by name or with its file, or
/// when it is said in `core/sdk.rs` itself.
fn is_open(open: &BTreeSet<Door>, door: &Door) -> bool {
    door.0 == "core/sdk.rs"
        || open.contains(door)
        || open.contains(&(door.0.clone(), String::new()))
}

// --- the count -------------------------------------------------------------

struct Count {
    name: String,
    lines: usize,
    doors: BTreeSet<Door>,
    /// The file outside the row, and the name of the row it uses.
    calls: BTreeSet<(String, Door)>,
}

fn count(rows: &[Row], owner: &BTreeMap<String, String>, files: &BTreeSet<String>) -> Vec<Count> {
    let tree = Tree {
        modules: CRATES.into_iter().map(|k| (k, modules(k, files))).collect(),
    };
    let open = tree.open();
    let uses: BTreeMap<&String, BTreeSet<Door>> = files.iter().map(|f| (f, tree.uses(f))).collect();
    rows.iter()
        .map(|row| {
            let mine = || {
                owner
                    .iter()
                    .filter(|(_, r)| **r == row.name)
                    .map(|(f, _)| f)
            };
            let doors = if stays(&row.name) {
                BTreeSet::new()
            } else {
                mine()
                    .flat_map(|f| uses[f].iter().cloned())
                    .filter(|door| owner[&door.0] != row.name)
                    .filter(|door| !is_open(&open, door))
                    .collect()
            };
            let calls = if stays(&row.name) {
                BTreeSet::new()
            } else {
                uses.iter()
                    .filter(|(f, _)| owner[**f] != row.name)
                    .flat_map(|(f, doors)| doors.iter().map(|d| ((*f).clone(), d.clone())))
                    .filter(|(_, door)| owner[&door.0] == row.name)
                    .collect()
            };
            Count {
                name: row.name.clone(),
                lines: mine().map(|f| text_of(f).lines().count()).sum(),
                doors,
                calls,
            }
        })
        .collect()
}

/// `Wallet's shop front` -> `wallets-shop-front`; `scripts/boundary-rises`
/// makes the same name.
fn slug(name: &str) -> String {
    name.to_lowercase().replace('\'', "").replace(' ', "-")
}

fn rises(rows: &[Row], counts: &[Count]) -> Vec<String> {
    let mut out = Vec::new();
    for (row, now) in rows.iter().zip(counts) {
        let Some((lines, doors)) = row.limit else {
            continue;
        };
        for (what, limit, value) in [
            ("lines", lines, now.lines),
            ("doors", doors, now.doors.len()),
        ] {
            if value > limit {
                out.push(format!(
                    "leaves:{}:{what} {limit} -> {value}",
                    slug(&row.name)
                ));
            }
        }
    }
    out
}

/// 1727 -> `1,727`.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn written(page: &str, counts: &[Count]) -> String {
    let mut out = String::new();
    for line in page.lines() {
        let cells: Vec<&str> = line.split('|').collect();
        match counts
            .iter()
            .find(|c| cells.len() == 7 && cells[1].trim() == c.name)
        {
            Some(c) => {
                let (doors, calls) = if stays(&c.name) {
                    ("–".to_owned(), "–".to_owned())
                } else {
                    (c.doors.len().to_string(), c.calls.len().to_string())
                };
                let lines = grouped(c.lines);
                out += &format!(
                    "|{}|{}| {lines} | {doors} | {calls} |\n",
                    cells[1], cells[2]
                );
            }
            None => out += &format!("{line}\n"),
        }
    }
    out
}

#[test]
fn every_file_has_one_place_and_no_row_grows() {
    let path = root().join(PAGE);
    let page = std::fs::read_to_string(&path).unwrap();
    let rows = read_page(&page).unwrap_or_else(|e| panic!("{PAGE}: {e}"));
    let files = all_files();
    let (owner, wrong) = owners(&rows, &files);
    assert!(
        wrong.is_empty(),
        "{PAGE} must name every file of the server and the kernel once, under \"Files\":\n{}",
        wrong.join("\n")
    );
    let counts = count(&rows, &owner, &files);
    if let Ok(name) = std::env::var("LEAVES_ROW") {
        let row = counts.iter().find(|c| c.name == name).expect("no such row");
        for (file, item) in &row.doors {
            println!("door  {file}: {item}");
        }
        for (from, (file, item)) in &row.calls {
            println!("call  {from} -> {file}: {item}");
        }
    }
    if std::env::var_os("UPDATE_LEAVES").is_some() {
        std::fs::write(&path, written(&page, &counts)).unwrap();
        return;
    }
    let rose = rises(&rows, &counts);
    assert!(
        rose.is_empty(),
        "code that is to leave the server or the kernel grew. Put the new part where its row says it goes, \
         behind a door that core::sdk opens. If it must stand here, run `UPDATE_LEAVES=1 scripts/boundary-check` \
         and give the reason in the commit message, one line for each number:\n{}",
        rose.iter()
            .map(|r| format!("Raises: {r}: why"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// --- every crate -----------------------------------------------------------

/// Every folder under `crates/` with a `Cargo.toml`, the modules aside.
fn crates_of_ours() -> BTreeSet<String> {
    fn inside(dir: &str) -> Vec<String> {
        std::fs::read_dir(root().join(dir))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
    let top = inside("crates").into_iter();
    let providers = inside("crates/providers")
        .into_iter()
        .map(|name| format!("providers/{name}"));
    top.chain(providers)
        .filter(|name| {
            root()
                .join("crates")
                .join(name)
                .join("Cargo.toml")
                .is_file()
        })
        .collect()
}

/// Lines that move into a crate the count does not know drop out of it.
#[test]
fn every_crate_is_counted_or_named_as_outside() {
    let outside = NO_ROW.map(|k| k.strip_prefix("crates/").expect("a path under crates/"));
    let known: BTreeSet<String> = CRATES
        .iter()
        .chain(&outside)
        .map(|k| (*k).to_owned())
        .collect();
    assert_eq!(
        known.len(),
        CRATES.len() + NO_ROW.len(),
        "a crate is in both lists"
    );
    assert_eq!(
        crates_of_ours(),
        known,
        "every crate under crates/ (left: the tree, right: the lists) is in CRATES, with a row in {PAGE}, \
         if it took lines from the server or the kernel, and in NO_ROW if it took none"
    );
}

// --- the counter itself ----------------------------------------------------

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

const SMALL: &str = "| Row | To | Lines | Doors | Calls |\n|---|---|---|---|---|\n| A | x | 1,000 | 2 | 0 |\n| Stays: b | y | 5 | – | – |\n\n## Files\n\n- **A** `server/a.rs`, `server/d/`\n- **Stays: b** `core/b.rs`\n";

#[test]
fn what_sdk_hands_on_is_no_door() {
    let door = |file: &str, name: &str| (file.to_owned(), name.to_owned());
    let open = BTreeSet::from([door("core/a.rs", "One"), door("core/b.rs", "")]);
    for shut in [door("core/a.rs", "Two"), door("core/c.rs", "One")] {
        assert!(!is_open(&open, &shut), "{shut:?}");
    }
    for said in [
        door("core/a.rs", "One"),
        door("core/b.rs", "Any"),
        door("core/sdk.rs", "Three"),
    ] {
        assert!(is_open(&open, &said), "{said:?}");
    }
}

#[test]
fn a_file_in_no_row_in_two_or_gone_is_named() {
    let rows = read_page(SMALL).unwrap();
    let wrong = |files: &[&str]| owners(&rows, &set(files)).1;
    assert!(wrong(&["server/a.rs", "server/d/e.rs", "core/b.rs"]).is_empty());
    assert_eq!(
        wrong(&["server/a.rs", "server/d/e.rs", "core/b.rs", "core/new.rs"]),
        ["core/new.rs stands in no row"]
    );
    assert_eq!(
        wrong(&["server/a.rs", "core/b.rs"]),
        ["server/d/ (A) is not in the tree"]
    );
    let twice = read_page(&SMALL.replace("`core/b.rs`", "`core/b.rs`, `server/a.rs`")).unwrap();
    assert_eq!(
        owners(&twice, &set(&["server/a.rs", "server/d/e.rs", "core/b.rs"])).1,
        ["server/a.rs stands twice: A, Stays: b"]
    );
    assert!(read_page(&SMALL.replace("- **A**", "- **C**")).is_err());
}

#[test]
fn a_rise_is_named_a_fall_and_a_row_that_stays_are_not() {
    let rows = read_page(SMALL).unwrap();
    let door = |n: &str| ("core/b.rs".to_owned(), n.to_owned());
    let counts = |lines, doors: &[&str]| {
        [("A", lines, doors), ("Stays: b", 900, &[][..])].map(|(name, lines, doors)| Count {
            name: name.to_owned(),
            lines,
            doors: doors.iter().map(|d| door(d)).collect(),
            calls: BTreeSet::new(),
        })
    };
    assert!(rises(&rows, &counts(1000, &["p", "q"])).is_empty());
    assert!(rises(&rows, &counts(10, &[])).is_empty());
    assert_eq!(
        rises(&rows, &counts(1001, &["p", "q", "r"])),
        ["leaves:a:lines 1000 -> 1001", "leaves:a:doors 2 -> 3"]
    );
    assert!(written(SMALL, &counts(1001, &["p"])).contains("| A | x | 1,001 | 1 | 0 |"));
}

#[test]
fn paths_are_read_from_use_lines_and_from_the_code() {
    let (trees, rest) =
        split_uses("use crate::{a::{self, B as C}, d};\nfn f() { crate::x::y(); reuse::z(); }");
    let mut paths = Vec::new();
    expand(&trees[0], &[], &mut paths);
    let joined: Vec<String> = paths.iter().map(|p| p.join("::")).collect();
    assert_eq!(joined, ["crate::a", "crate::a::B", "crate::d"]);
    let at = starts_of(&rest, "crate");
    assert_eq!(at.len(), 1);
    assert_eq!(path_at(&rest, at[0]).join("::"), "crate::x::y");
}
