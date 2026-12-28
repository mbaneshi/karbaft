//! Numbers that grow when nothing holds them, each held here so it may only
//! fall (the founder, 2026-12-28: a repair must stop the debt from coming back
//! by itself). They are read from the source with a lexer, not with grep:
//! comments, test code (`#[cfg(test)]`, `tests/` folders, `tests.rs`) and, where
//! it matters, the inside of strings are left out.
//!
//! A number that rises fails with one sentence on what to do instead. A number
//! that falls fails too, asking for the new one: lower it here. There is no
//! list of exceptions. A raise needs its reason in the same commit, one line in
//! the commit message: `Raises: NAME old -> new: why` (`scripts/boundary-rises`
//! lists every rise since a release with that line, and says `NO REASON` where
//! there is none).
//!
//! Counted on the tree it runs on, not on a release.
//!
//! When a count's definition changes, the old trees are recounted by the new
//! definition and the three columns are rewritten beside the constant: a number
//! that fell because the way of counting changed is not a gain (the first
//! version of the circle count undercounted and looked like one).

#[path = "support/code_only.rs"]
mod code_only;

use code_only::code_only as lex;
use std::path::{Path, PathBuf};

// --- the numbers ---------------------------------------------------------

/// Raw `sqlx::query*` calls in the modules' source. A module reads and writes
/// through its own functions; every raw query is one more place the table's
/// shape is known outside its owner.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 346 / 389 / 387.
const MODULE_RAW_QUERIES: usize = 390;
/// Names `core::sdk` exports (every name in a `pub use`, and each `pub mod`).
/// Each is a promise to every module.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 85 / 93 / 93.
const SDK_NAMES: usize = 98;
/// Module crates that depend on another module's crate for `karb-module-crm`.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 2 / 3 / 3.
const MODULES_USING_CRM: usize = 3;
/// Lines outside the kernel that name a language (`Lang::Fa` and so on).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 72 / 78 / 78.
const LANGUAGE_LINES_OUTSIDE_THE_KERNEL: usize = 77;
/// Ways to register something in `ModuleBuilder` (`pub fn` of its `impl`).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 16 / 16 / 16.
const WAYS_TO_REGISTER: usize = 17;
/// Server lines that know a module in any of three ways: SQL that names its
/// table, a typed call (`karb_module_*`), or its id written as a string. One
/// sum, each line once, so a tie that only changes its kind is no progress.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 166 / 160 / 151.
const SERVER_TO_MODULE_LINES: usize = 136;

/// Lines in the modules' source that use SQL only SQLite has (`json_extract`,
/// `strftime`, `INSERT OR`, `PRAGMA`, `rowid`, ...). Each is a line that stops
/// a module from running on another database (the founder's first principle).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 420 / 489 / 495.
const MODULE_SQLITE_ONLY_QUERIES: usize = 499;
/// `SqliteConnection` and `SqlitePool` named in the modules' source (code, not
/// strings): the storage type leaking into a module instead of `Db`/`Read`/`Tx`.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 249 / 302 / 304.
const MODULE_SQLITE_TYPES: usize = 306;
/// Lines anywhere that list the languages as a closed set: a match arm on one
/// `Lang::X`, or two language codes in one string list. Not counted: the
/// entries of a word table a module hands to `ModuleBuilder::wording` (a
/// `const` of the word-table type whose name a `.wording(..)` call registers).
/// A translation is data, not a closed list. Such an entry still names every
/// language on its lines, so a new language does touch them.
/// By this definition: v0.18.35 / dev c7f3845da / train 9ca369a13 = 40 / 47 / 47.
/// The definition changed at 44: by the one before it, dev 89dff2d8 counts 47
/// and this tree 90; by this one, 47 and 44.
const CLOSED_LANGUAGE_LINES: usize = 44;
/// The same for currencies: a match arm on one `Currency::X`, or two currency
/// codes in one list.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 6 / 17 / 17.
const CLOSED_CURRENCY_LINES: usize = 17;

// --- reading the tree ------------------------------------------------------

/// The tree counted: this one, or `DEBT_GUARD_TREE` (an exported old tree, to
/// recount it by today's definitions; `print_the_counts` prints the numbers).
fn root() -> PathBuf {
    std::env::var_os("DEBT_GUARD_TREE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

/// Every `.rs` file under `dir` that is production code: not in a `tests` or
/// `target` folder, not `tests.rs`.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" && name != "target" {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

fn src_files(crate_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    rust_files(&crate_dir.join("src"), &mut out);
    out.sort();
    out
}

fn module_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root().join("crates/modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").exists())
        .collect();
    dirs.sort();
    dirs
}

fn module_id(dir: &Path) -> String {
    let toml = std::fs::read_to_string(dir.join("module.toml")).unwrap();
    let line = toml
        .lines()
        .find(|l| l.trim_start().starts_with("id"))
        .unwrap();
    line.split('"').nth(1).unwrap().to_owned()
}

/// Every crate directory outside the kernel: `crates/*` except `core`, and the
/// module and provider crates.
fn crates_outside_the_kernel() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root().join("crates")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "core" {
            continue;
        }
        if name == "modules" || name == "providers" {
            for sub in std::fs::read_dir(&path).unwrap() {
                out.push(sub.unwrap().path());
            }
        } else {
            out.push(path);
        }
    }
    out.sort();
    out
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

fn lines_with(code: &str, test: impl Fn(&str) -> bool) -> usize {
    code.lines().filter(|l| test(l)).count()
}

// --- the counts ------------------------------------------------------------

/// Every crate's production source, the kernel's too.
fn all_source_files() -> Vec<PathBuf> {
    let mut crates = crates_outside_the_kernel();
    crates.push(root().join("crates/core"));
    let mut out = Vec::new();
    for dir in crates {
        out.extend(src_files(&dir));
    }
    out
}

const SQLITE_ONLY: [&str; 12] = [
    "json_extract(",
    "json_each(",
    "json_set(",
    "strftime(",
    "datetime(",
    "julianday(",
    "INSERT OR ",
    "REPLACE INTO",
    "PRAGMA",
    "rowid",
    "GLOB ",
    "AUTOINCREMENT",
];

fn module_sqlite_only_queries() -> usize {
    let mut n = 0;
    for dir in module_dirs() {
        for file in src_files(&dir) {
            n += lines_with(&lex(&read(&file), true), |l| {
                SQLITE_ONLY.iter().any(|k| l.contains(k))
            });
        }
    }
    n
}

fn module_sqlite_types() -> usize {
    let mut n = 0;
    for dir in module_dirs() {
        for file in src_files(&dir) {
            let code = lex(&read(&file), false);
            n += occurrences(&code, "SqliteConnection") + occurrences(&code, "SqlitePool");
        }
    }
    n
}

/// A line that spells out a closed set of `kind` (`Lang`, `Currency`): a match
/// arm on one `Kind::X` (`=>` or `|` after it), or two of `codes` in quotes.
fn is_closed_list(l: &str, kind: &str, codes: &[&str]) -> bool {
    is_closed_arm(l, kind) || {
        let quoted = codes
            .iter()
            .filter(|c| l.contains(&format!("\"{c}\"")))
            .count();
        quoted >= 2
    }
}

/// A match arm on one `Kind::X` (`=>` or `|` after it).
fn is_closed_arm(l: &str, kind: &str) -> bool {
    l.match_indices(&format!("{kind}::")).any(|(at, _)| {
        let rest = &l[at + kind.len() + 2..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
        name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && matches!(
                rest[name.len()..].trim_start().chars().next(),
                Some('=' | '|')
            )
            && (rest[name.len()..].trim_start().starts_with("=>")
                || rest[name.len()..].trim_start().starts_with('|'))
    })
}

fn closed_list_lines(kind: &str, codes: &[&str]) -> usize {
    let mut n = 0;
    for file in all_source_files() {
        n += lines_with(&lex(&read(&file), true), |l| is_closed_list(l, kind, codes));
    }
    n
}

/// The names `.wording(..)` registers in `code` (the last segment of the path).
fn registered_word_tables(code: &str) -> Vec<String> {
    code.match_indices(".wording(")
        .filter_map(|(at, m)| {
            let arg = code[at + m.len()..].split(')').next()?;
            let name = arg.trim().rsplit("::").next()?.trim();
            (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_'))
                .then(|| name.to_owned())
        })
        .collect()
}

/// The lines of the `const`s in `bare` (code with strings blanked) that are
/// registered word tables: the name is in `tables` and the type is a word
/// table's (`&[(&str, &[(&str, &str)])]`, or `Entries`). From the declaration
/// to the `]` that closes its value.
fn word_table_lines(bare: &str, tables: &[String]) -> std::collections::BTreeSet<usize> {
    let mut out = std::collections::BTreeSet::new();
    let lines: Vec<&str> = bare.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let Some(at) = line.find("const ") else {
            continue;
        };
        let decl = &line[at + 6..];
        let Some((name, rest)) = decl.split_once(':') else {
            continue;
        };
        let Some((ty, _)) = rest.split_once('=') else {
            continue;
        };
        let ty: String = ty.chars().filter(|c| !c.is_whitespace()).collect();
        let ty = ty.replace("'static", "");
        let word_table = [
            "&[(&str,&[(&str,&str)])]",
            "Entries",
            "wording::Entries",
            "crate::wording::Entries",
            "karb_core::wording::Entries",
        ]
        .contains(&ty.as_str());
        if !word_table || !tables.iter().any(|t| t == name.trim()) {
            continue;
        }
        let mut depth = 0i32;
        let mut opened = false;
        for (j, l) in lines.iter().enumerate().skip(i) {
            let from = if j == i {
                line.find('=').unwrap_or(0)
            } else {
                0
            };
            for c in l[from..].chars() {
                match c {
                    '[' => {
                        depth += 1;
                        opened = true;
                    }
                    ']' => depth -= 1,
                    _ => {}
                }
            }
            out.insert(j);
            if opened && depth == 0 {
                break;
            }
        }
    }
    out
}

/// Closed language lists in one file, leaving out the language codes of its
/// registered word tables (a `Lang::X` arm inside one still counts).
fn closed_language_lines_in(src: &str, tables: &[String]) -> usize {
    let (kept, bare) = (lex(src, true), lex(src, false));
    let skip = word_table_lines(&bare, tables);
    kept.lines()
        .enumerate()
        .filter(|(i, l)| {
            if skip.contains(i) {
                is_closed_arm(l, "Lang")
            } else {
                is_closed_list(l, "Lang", &["fa", "ar", "en", "pt"])
            }
        })
        .count()
}

/// The crate a source file belongs to: the path before its `src` folder.
fn crate_of(file: &Path) -> PathBuf {
    let mut dir = file.to_path_buf();
    while dir.file_name().is_some_and(|n| n != "src") && dir.pop() {}
    dir.pop();
    dir
}

fn closed_language_lines() -> usize {
    let files = all_source_files();
    // A table is registered in its own crate: the same name elsewhere is not it.
    let mut tables: std::collections::BTreeMap<PathBuf, Vec<String>> = Default::default();
    for f in &files {
        tables
            .entry(crate_of(f))
            .or_default()
            .extend(registered_word_tables(&lex(&read(f), false)));
    }
    files
        .iter()
        .map(|f| {
            let names = tables.get(&crate_of(f)).map(Vec::as_slice).unwrap_or(&[]);
            closed_language_lines_in(&read(f), names)
        })
        .sum()
}

fn closed_currency_lines() -> usize {
    closed_list_lines("Currency", &["IRR", "AED", "USD", "EUR"])
}

fn module_raw_queries() -> usize {
    let mut n = 0;
    for dir in module_dirs() {
        for file in src_files(&dir) {
            n += occurrences(&lex(&read(&file), false), "sqlx::query");
        }
    }
    n
}

/// `a::b::{c, d as e}` -> `[c, e]`; a glob counts as one name.
fn use_names(tree: &str) -> usize {
    let tree = tree.trim();
    if let Some(open) = tree.find('{') {
        let close = tree.rfind('}').unwrap();
        let inner = &tree[open + 1..close];
        let (mut depth, mut start, mut n) = (0, 0, 0);
        for (i, ch) in inner.char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    n += use_names(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        n + use_names(&inner[start..])
    } else if tree.is_empty() || tree.ends_with("self") {
        0
    } else {
        1
    }
}

fn sdk_names() -> usize {
    let code = lex(&read(&root().join("crates/core/src/sdk.rs")), false);
    let mut n = 0;
    let mut rest = code.as_str();
    while let Some(at) = rest.find("pub use ") {
        let after = &rest[at + "pub use ".len()..];
        let end = after.find(';').unwrap();
        n += use_names(&after[..end]);
        rest = &after[end..];
    }
    n + occurrences(&code, "pub mod ")
}

fn modules_using_crm() -> usize {
    module_dirs()
        .iter()
        .filter(|dir| {
            let toml = read(&dir.join("Cargo.toml"));
            let deps = toml.split("[dev-dependencies]").next().unwrap();
            deps.lines()
                .any(|l| l.trim_start().starts_with("karb-module-crm"))
        })
        .count()
}

fn language_lines_outside_the_kernel() -> usize {
    let mut n = 0;
    for dir in crates_outside_the_kernel() {
        for file in src_files(&dir) {
            n += lines_with(&lex(&read(&file), false), |l| {
                l.match_indices("Lang::").any(|(at, _)| {
                    l[at + 6..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase())
                })
            });
        }
    }
    n
}

/// The `pub fn`s directly in `impl ModuleBuilder { ... }`.
fn ways_to_register() -> usize {
    let code = lex(&read(&root().join("crates/core/src/module.rs")), false);
    let at = code
        .find("impl ModuleBuilder {")
        .expect("impl ModuleBuilder");
    let body = &code[at + "impl ModuleBuilder {".len()..];
    let (mut depth, mut n) = (1, 0);
    for (i, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth == 1 && body[i..].starts_with("pub fn ") => n += 1,
            _ => {}
        }
    }
    n
}

fn server_to_module_lines() -> usize {
    let ids: Vec<String> = module_dirs().iter().map(|d| module_id(d)).collect();
    let mut n = 0;
    for file in src_files(&root().join("crates/server")) {
        let source = lex(&read(&file), true);
        n += lines_with(&source, |l| {
            l.contains("karb_module_")
                || names_a_module_table(l, &ids)
                || writes_a_module_id(l, &ids)
        });
    }
    n
}

/// A string on the line that is exactly a module's id (`"shop"`).
fn writes_a_module_id(line: &str, ids: &[String]) -> bool {
    ids.iter().any(|id| line.contains(&format!("\"{id}\"")))
}

/// SQL on the line names `<module id>_...` after FROM, INTO, UPDATE, JOIN or TABLE.
fn names_a_module_table(line: &str, ids: &[String]) -> bool {
    for key in ["FROM ", "INTO ", "UPDATE ", "JOIN ", "TABLE "] {
        for (at, _) in line.match_indices(key) {
            let name = line[at + key.len()..].trim_start_matches(['"', '`', '[']);
            if ids.iter().any(|id| name.starts_with(&format!("{id}_"))) {
                return true;
            }
        }
    }
    false
}

// --- the guards --------------------------------------------------------------

fn hold(what: &str, now: usize, listed: usize, instead: &str) {
    assert!(
        now <= listed,
        "{what}: {now}, {listed} listed. It may only fall. Instead: {instead}"
    );
    assert!(
        now >= listed,
        "{what}: {now}, {listed} listed. It fell: lower the number in crates/core/tests/debt_guard.rs"
    );
}

#[test]
fn raw_queries_in_modules_may_only_fall() {
    hold(
        "raw sqlx::query calls in modules' source",
        module_raw_queries(),
        MODULE_RAW_QUERIES,
        "put the query in the owning module's one function for that table and call it",
    );
}

#[test]
fn the_sdk_may_only_shrink() {
    hold(
        "names core::sdk exports",
        sdk_names(),
        SDK_NAMES,
        "keep the type in the module that needs it; the sdk is a promise to every module (FD-69)",
    );
}

#[test]
fn modules_using_crm_may_only_fall() {
    hold(
        "module crates that depend on karb-module-crm",
        modules_using_crm(),
        MODULES_USING_CRM,
        "ask crm through its stored records or a kernel door, not through its code",
    );
}

#[test]
fn languages_named_outside_the_kernel_may_only_fall() {
    hold(
        "lines outside the kernel that name a language",
        language_lines_outside_the_kernel(),
        LANGUAGE_LINES_OUTSIDE_THE_KERNEL,
        "ask the kernel for the site's language or the words for it; do not match on Lang here",
    );
}

#[test]
fn the_ways_to_register_may_only_fall() {
    hold(
        "ways to register in ModuleBuilder",
        ways_to_register(),
        WAYS_TO_REGISTER,
        "declare it through a way that exists; a new way is a decision for the kernel's owner",
    );
}

#[test]
fn the_server_names_modules_no_more_than_before() {
    hold(
        "server lines that name a module crate or a module's table",
        server_to_module_lines(),
        SERVER_TO_MODULE_LINES,
        "ask the module through a door it registers, so the server names no module",
    );
}

#[test]
fn sqlite_only_sql_in_modules_may_only_fall() {
    hold(
        "lines of SQLite-only SQL in modules' source",
        module_sqlite_only_queries(),
        MODULE_SQLITE_ONLY_QUERIES,
        "use plain SQL a second database would run, or ask the owning kernel function",
    );
}

#[test]
fn sqlite_types_in_modules_may_only_fall() {
    hold(
        "SqliteConnection and SqlitePool named in modules' source",
        module_sqlite_types(),
        MODULE_SQLITE_TYPES,
        "take the module's Db, Read or Tx from core::sdk; do not name the storage type",
    );
}

#[test]
fn closed_language_lists_may_only_fall() {
    hold(
        "lines that list the languages as a closed set",
        closed_language_lines(),
        CLOSED_LANGUAGE_LINES,
        "ask the kernel for the site's languages (the `languages` setting), do not spell them out",
    );
}

#[test]
fn closed_currency_lists_may_only_fall() {
    hold(
        "lines that list the currencies as a closed set",
        closed_currency_lines(),
        CLOSED_CURRENCY_LINES,
        "ask the kernel for the site's currency (the `site` setting), do not spell the set out",
    );
}

#[test]
fn print_the_counts() {
    // Not a guard: `cargo test --test debt_guard print_the_counts -- --nocapture`
    // shows today's numbers when a baseline has to be set.
    println!(
        "SQLITE_ONLY={} SQLITE_TYPES={} CLOSED_LANG={} CLOSED_CUR={} MODULE_RAW_QUERIES={} SDK_NAMES={} MODULES_USING_CRM={} LANGUAGE_LINES={} WAYS_TO_REGISTER={} SERVER_TO_MODULE_LINES={}",
        module_sqlite_only_queries(),
        module_sqlite_types(),
        closed_language_lines(),
        closed_currency_lines(),
        module_raw_queries(),
        sdk_names(),
        modules_using_crm(),
        language_lines_outside_the_kernel(),
        ways_to_register(),
        server_to_module_lines(),
    );
}

/// A registered word table is not a closed list; a closed list beside it, a
/// table of the same type that nothing registers, and a `Lang::X` arm inside a
/// registered table still are.
#[test]
fn a_word_table_is_left_out_and_a_closed_list_beside_it_is_counted() {
    let src = r#"
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    ("x.hello", &[("fa", "سلام"), ("en", "Hello")]),
    ("x.bye", &[("fa", "خدا[حافظ"), ("en", "Bye]")]),
    ("x.arm", &[(match LANG { Lang::Fa => "fa", _ => "en" }, "x")]),
];
const UNREGISTERED: &[(&str, &[(&str, &str)])] = &[("x.no", &[("fa", "نه"), ("en", "No")])];
fn register(m: &mut ModuleBuilder) {
    m.wording(crate::words::WORDS);
}
fn closed() -> [&'static str; 2] {
    ["fa", "en"]
}
"#;
    let tables = registered_word_tables(&lex(src, false));
    assert_eq!(tables, ["WORDS"]);
    // The unregistered table, the closed list, and the arm inside WORDS.
    assert_eq!(closed_language_lines_in(src, &tables), 3);
}

#[test]
fn the_reader_keeps_a_reference_after_every_kind_of_string() {
    let src = r##"
fn f() {
    let a = "one \
             continued";
    crate::after_continued::x();
    let b = "http://example.org/a";
    crate::after_slashes::x();
    let c = '"';
    crate::after_quote_char::x();
    let d = r#"raw "quoted" // not a comment"#;
    crate::after_raw::x();
    /* a /* nested */ comment crate::in_comment::x(); */
    crate::after_block::x();
    let e: &'static str = "lifetime";
    crate::after_lifetime::x();
}
#[cfg(test)]
fn only_in_tests() { crate::in_test_fn::x(); }
crate::after_test_fn::x();
// crate::in_line_comment::x();
let s = "crate::in_string::x()";
#[cfg(test)]
mod tests { fn t() { crate::in_test_mod::x(); } }
crate::last::x();
"##;
    let code = lex(src, false);
    for kept in [
        "after_continued",
        "after_slashes",
        "after_quote_char",
        "after_raw",
        "after_block",
        "after_lifetime",
        "after_test_fn",
        "last",
    ] {
        assert!(
            code.contains(&format!("crate::{kept}::x")),
            "{kept} lost:\n{code}"
        );
    }
    for gone in [
        "in_comment",
        "in_test_fn",
        "in_line_comment",
        "in_string",
        "in_test_mod",
    ] {
        assert!(!code.contains(gone), "{gone} still there:\n{code}");
    }
    assert_eq!(
        code.matches('\n').count(),
        src.matches('\n').count(),
        "lines kept"
    );
}
