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
#[path = "support/shared_programs.rs"]
mod programs;

use code_only::code_only as lex;
use programs::shared_programs;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// --- the numbers ---------------------------------------------------------

/// Raw `sqlx::query*` calls in the modules' source, those in a module's
/// `src/sql` apart (`SQL_READS_IN_THE_FOLDERS`). A module reads and writes
/// through its own functions; every raw query is one more place the table's
/// shape is known outside its owner.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 346 / 389 / 387.
/// 230 to 236 by what a "no" closes (the founder, 1 January 2027: the counts of
/// this set may rise, each with its reason): who is closed, which messages wait
/// for them, and which record can't be read. `Find` reads none of these: it
/// fails on a broken record, and a broken record is what they look for.
const MODULE_RAW_QUERIES: usize = 236;
/// The same calls in `crates/engine`. It is the one exception to "no SQL
/// outside the kernel", and only in its folder `src/store/`: what stands
/// there, and what still stands beside it.
const ENGINE_QUERIES_IN_STORE: usize = 55;
const ENGINE_QUERIES_BESIDE_STORE: usize = 30;
/// The same calls in `crates/visits`, whose tables are its own (F, rule 4):
/// all of them in its folder `src/store/`.
const VISITS_QUERIES_IN_STORE: usize = 29;
/// The texts of SQL in the modules' `src/sql` folders: the reads of a module's
/// own tables that stay SQL because `Find` can't say them or makes them slower
/// (the founder, 31 December 2026). What a move to another database would have
/// to translate. It may rise, with its `Raises:` line, when a reader has
/// accepted the new file's reason.
/// `MODULE_RAW_QUERIES`, `MODULE_CONNECTIONS_TAKEN` and
/// `MODULE_SQLITE_ONLY_QUERIES` leave these folders out; before that day there
/// were none, so their older columns stand. A read that moves into a folder
/// makes those fall and this rise: that is no gain by itself.
const SQL_TEXTS_IN_THE_FOLDERS: usize = 15;
/// The lines of those texts that only SQLite understands.
const SQLITE_ONLY_LINES_IN_THE_FOLDERS: usize = 60;
/// Lines in `crates/engine/src/store` whose SQL writes: the engine's own
/// tables, a run's journal and what stands around it (F, 31 December 2026).
/// Each function says `Why here:`; the engine writes nowhere else.
const ENGINE_WRITES_IN_STORE: usize = 40;
/// Lines outside the kernel, tests apart, whose SQL writes (`INSERT`,
/// `REPLACE`, `UPDATE x`, `DELETE FROM`). Every write is to go through the
/// kernel, with its event, its stamp and its right: this number goes to 0.
const SQL_WRITES_OUTSIDE_THE_KERNEL: usize = 83;
/// The same, of the files service (`crates/files`), which left the kernel on
/// 31 December with its four old tables. A shared program may write its own
/// old tables with its own SQL, in one folder, counted (F, 31 December): these
/// stand in `src/store/` only, and are left out of the number above because
/// they were never in it. `docs/architecture/files-writes.md` names each.
const FILES_WRITES_IN_STORE: usize = 17;
/// What the files service brought along when it became a shared program, each a
/// number that only falls (F, 31 December, 21:57): its raw queries, the
/// storage types it names, and the actors it makes for the wallet and the sweep.
const FILES_HOLD: [(&str, usize); 4] = [
    ("queries", 36),
    ("types", 6),
    ("actors", 3),
    ("sqlx:: lines", 43),
];
const FILES_TABLES: [&str; 4] = [
    "storage_object",
    "storage_quota",
    "storage_share",
    "storage_variant",
];
/// Who else asks those tables, lines by file; all of them only read. The
/// kernel's own stays: the sweep of empty accounts must know who has files.
const ASKS_THE_FILES_TABLES: [(&str, usize); 1] = [("crates/core/src/end_user.rs", 2)];
/// The same, of selling plans (`crates/plans`), which left the kernel on
/// 1 January with its three old tables: seven writes that moved with it, in
/// `src/store/` only (F, 1 January 2027). The payment intent is the kernel's
/// and is only read.
const PLANS_WRITES_IN_STORE: usize = 7;
const PLANS_TABLES: [&str; 3] = ["plan", "plan_purchase", "entitlement"];
/// The same, of `crates/site`, which left the kernel on 1 January: the change
/// sets and the translations, each with its one old table and two writes that
/// moved with it, in `src/store/` only. A page, post or piece is only read by
/// SQL there. The kernel's retention still deletes old change sets.
const SITE_WRITES_IN_STORE: usize = 4;
/// The tables `crates/site` writes.
const SITE_TABLES: [&str; 2] = ["changeset", "translation"];
/// The tables it only reads.
const SITE_ONLY_READS: [&str; 7] = [
    "event_log",
    "record_language",
    "settings",
    "site_composition",
    "site_page",
    "site_post",
    "sqlite_master",
];
/// Who else asks that table, lines by file; all of them only read or, in the
/// kernel, delete what is old. The engine's two reads join it with its own
/// runs, and stood before the move.
const ASKS_THE_CHANGESET_TABLE: [(&str, usize); 3] = [
    ("crates/core/src/retention.rs", 1),
    ("crates/engine/src/assistant/turn.rs", 1),
    ("crates/engine/src/store/run.rs", 1),
];
/// Kernel functions that are `pub` only for `crates/site` (F, 1 January 2027):
/// no `sdk` name, so no module reaches them. The list only gets shorter.
const OPENED_FOR_SITE_COUNT: usize = 10;
/// Each: the kernel file, how it is declared there, the words that call it.
/// `crates/site` is the only caller outside the kernel. A function is seen by
/// its name; a method by the names its receivers go by, so this is a reading
/// of text and not of types.
const OPENED_FOR_SITE: [(&str, &str, &str); OPENED_FOR_SITE_COUNT] = [
    ("entity/mod.rs", "pub async fn create_in(", "create_in"),
    ("entity/mod.rs", "pub async fn update_in(", "update_in"),
    (
        "entity/mod.rs",
        "pub async fn piece_versions(",
        "piece_versions",
    ),
    (
        "entity/mod.rs",
        "pub fn refuse_place_keys(",
        "refuse_place_keys",
    ),
    // EntityStore::pool and EntityStore::changed.
    ("entity/mod.rs", "pub fn pool(&self)", "entities.pool("),
    (
        "entity/mod.rs",
        "pub fn changed(&self, def",
        "entities.changed(",
    ),
    // EntityDef::validate.
    ("entity/mod.rs", "pub fn validate(", "def.validate("),
    // The pages' own move: a piece removed, and the commands that change a
    // stored page.
    ("entity/mod.rs", "pub async fn delete_in(", "delete_in"),
    // EntityStore::begin and EntityStore::update.
    ("entity/mod.rs", "pub async fn begin(&self)", "store.begin("),
    ("entity/mod.rs", "pub async fn update(", "store.update("),
];
/// Places in the modules' source, tests and `src/sql` apart, that take the connection
/// (`.conn()`). Each hands the database itself to a module or to a kernel
/// function that wants it, so none of them could stand on another store.
/// 292 to 300 by what a "no" closes: a message asks in the write that queues it,
/// and taking back stands in the write that says no, so each gets that write's
/// connection.
const MODULE_CONNECTIONS_TAKEN: usize = 300;
/// Calls in the modules' source of functions (the kernel's or a module's) that
/// are declared to take a connection or a pool, passing one through included,
/// so that moving `.conn()` into a helper moves nothing out of sight.
/// **Not exact: read it as a trend, not as a total.** Calls are found by
/// name. It can miss: a name also declared without a connection (`new`, `get`,
/// `load`) is left out, so renaming a helper to such a name would hide it; so
/// are a method of a type that keeps a pool, a closure, a call a macro builds,
/// and sqlx's own `execute` and `fetch…`, which the raw query count holds. It
/// can add: another type's method of the same name is counted too.
const MODULE_CALLS_THAT_TAKE_A_CONNECTION: usize = 325;
/// Lines of a module's production code that build an `Actor`, call one of its
/// makers or write one of its fields: who acts comes from the kernel.
const ACTOR_LINES_IN_MODULES: usize = 0;
/// Names `core::sdk` exports (every name in a `pub use`, and each `pub mod`).
/// Each is a promise to every module.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 85 / 93 / 93.
/// Raised to 106 by `SideTable` and `Column`, a side table declared instead
/// of written, and `RecordHook`, a record hook without the connection (F's
/// reading, the founder's yes, 28 December), to 110 by `Address`, `Answer`,
/// `Refuse`, `Request`, `Who` and `link_preview`, with `Flow` and
/// `SourceRead` gone, to 111 by `OwnerStep`, and 110 when `link_preview`
/// became a method of `Request`, to 112 by `Method` and `Takes`, what an
/// address that takes data says of itself, to 113 by `NamedRead`.
/// `Change`, what a record type says of a change of its shape.
/// To 119 by `outbox::withdraw`: a message that waits for somebody who said no is
/// taken back. F, 31 December 12:57: "not in sdk until a module wants it"; F's
/// yes, 1 January 16:40 UTC: the CRM wants it, for what passed its own "no"
/// (`outbox_withdraw.rs` lists who calls it).
const SDK_NAMES: usize = 119;
/// Module crates that depend on another module's crate for `karb-module-crm`.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 2 / 3 / 3.
const MODULES_USING_CRM: usize = 3;
/// Lines outside the kernel that name a language (`Lang::Fa` and so on).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 72 / 78 / 78.
const LANGUAGE_LINES_OUTSIDE_THE_KERNEL: usize = 59;
/// Ways to register something in `ModuleBuilder` (`pub fn` of its `impl`).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 16 / 16 / 16.
const WAYS_TO_REGISTER: usize = 20;
/// Server lines that know a module in any of three ways: SQL that names its
/// table, a typed call (`karb_module_*`), or its id written as a string. One
/// sum, each line once, so a tie that only changes its kind is no progress.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 166 / 160 / 151.
const SERVER_TO_MODULE_LINES: usize = 12;

/// The six numbers that say whether a module stands alone (the table is printed
/// by `the_six_numbers`). Most are read from the source here; the last changes
/// of a module and the trial with a new module are `scripts/module-numbers`.
///
/// Lines in a module's source whose SQL reads (`FROM`, `JOIN`) a table of
/// another module. A table belongs to the module whose id starts its name.
/// A lower bound: while modules make raw calls (`MODULE_RAW_QUERIES`), a table
/// name put together at run time is not seen here. Writes are not counted
/// here: `table_writers.rs` is the one definition of who writes a table.
const READS_OF_ANOTHER_MODULE: usize = 0;
/// Places where a crate names a module's crate as a dependency, except the one
/// crate whose job that is (`modules/all`) and test-only dependencies. Each
/// makes a change in that module build and test the other crate too.
const CRATES_TIED_TO_A_MODULE: usize = 8;
/// Module crates some crate depends on without `optional = true`: no build can
/// leave them out.
const MODULES_NOT_REMOVABLE: usize = 5;

/// Lines in the modules' source, `src/sql` apart, that use SQL only SQLite has (`json_extract`,
/// `strftime`, `INSERT OR`, `PRAGMA`, `rowid`, ...). Each is a line that stops
/// a module from running on another database (the founder's first principle).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 420 / 489 / 495.
/// 321 to 335 by what a "no" closes: whether a stored text is a record at all is
/// asked with `json_valid` and its like, and the two small indexes that keep
/// that question cheap are written in the same words.
const MODULE_SQLITE_ONLY_QUERIES: usize = 335;
/// `SqliteConnection` and `SqlitePool` named in the modules' source (code, not
/// strings): the storage type leaking into a module instead of `Db`/`Read`/`Tx`.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 249 / 302 / 304.
/// 168 to 179 by what a "no" closes: the functions that ask it take the
/// connection of the write they stand in, and name its type.
const MODULE_SQLITE_TYPES: usize = 179;
/// Lines anywhere that list the languages as a closed set: a match arm on one
/// `Lang::X`, or two language codes in one string list. A new language means
/// touching every one.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 40 / 47 / 47.
const CLOSED_LANGUAGE_LINES: usize = 39;
/// The same for currencies: a match arm on one `Currency::X`, or two currency
/// codes in one list.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 6 / 17 / 17.
const CLOSED_CURRENCY_LINES: usize = 17;

/// Lines outside the kernel that make a system actor other than through
/// `Actor::job`. A system actor is what a command for the site's jobs
/// accepts, so the kernel's constructors are the one way to make one.
const SYSTEM_ACTORS_MADE_OUTSIDE_THE_KERNEL: usize = 0;

/// The `sqlx::query*` calls in `crates/server` and in `crates/packs`. Neither has
/// a table of its own, so neither has a reason to hold a query.
/// Counted from 2 January 2027 (step 1 of the foundation); nothing counted them before.
const SERVER_QUERIES: usize = 33;
const PACKS_QUERIES: usize = 28;

/// Lines of code that name the rial: `rial`, `toman` or `IRR` as a word of a name
/// (`price_rial`, `FAKE_RIAL`, `RialAmount`, not `serial`), or «تومان». Comments and
/// tests are out, texts are in. A currency is a row of data, so its name has no
/// place in the code.
const RIAL_LINES: usize = 726;
/// The same words in the dashboard, by file: every `.ts`, `.svelte` and `.json` under
/// `web/dashboard/src` but tests and catalogue samples. Comments count here.
const RIAL_FILES_IN_THE_DASHBOARD: usize = 114;
/// Lines of code that name Tehran (`tehran` in any case, or «تهران»), comments and
/// tests out. A site's zone and its places come from its country's file.
const TEHRAN_LINES: usize = 23;

// --- reading the tree ------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

/// The modules and the shared programs: whose source every count below reads.
/// The files service is counted apart, in numbers of its own
/// ([`FILES_HOLD`]): it was in none of these before it became one.
fn held_dirs() -> Vec<PathBuf> {
    let mut dirs = module_dirs();
    dirs.extend(shared_programs(&root()));
    dirs.retain(|dir| !dir.ends_with("crates/files"));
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

/// Every crate directory outside the kernel: `crates/*` except `core`, `base` and `tree`, and the
/// module and provider crates.
fn crates_outside_the_kernel() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root().join("crates")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "core" || name == "base" || name == "tree" {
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
    crates.push(root().join("crates/base"));
    crates.push(root().join("crates/tree"));
    let mut out = Vec::new();
    for dir in crates {
        out.extend(src_files(&dir));
    }
    out
}

/// Whether a word of a name on `line` is the rial's, or the line says «تومان».
fn names_the_rial(line: &str) -> bool {
    let mut word = String::new();
    let mut words = Vec::new();
    let mut before = ' ';
    for c in line.chars().chain([' ']) {
        // A word ends at anything but a letter, and at a capital after a small one.
        if !c.is_ascii_alphabetic() || (c.is_ascii_uppercase() && before.is_ascii_lowercase()) {
            words.push(std::mem::take(&mut word));
        }
        if c.is_ascii_alphabetic() {
            word.push(c.to_ascii_lowercase());
        }
        before = c;
    }
    line.contains("تومان")
        || words
            .iter()
            .any(|w| ["rial", "rials", "toman", "tomans", "irr"].contains(&w.as_str()))
}

fn names_tehran(line: &str) -> bool {
    line.contains("تهران") || line.to_ascii_lowercase().contains("tehran")
}

/// Lines of every crate's code, texts kept, that `test` says yes to.
fn code_lines(test: impl Fn(&str) -> bool) -> usize {
    all_source_files()
        .iter()
        .map(|f| lines_with(&lex(&read(f), true), &test))
        .sum()
}

fn rial_files_in_the_dashboard() -> usize {
    fn walk(dir: &Path, n: &mut usize) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                walk(&path, n);
            } else if [".ts", ".svelte", ".json"]
                .iter()
                .any(|e| name.ends_with(e))
                && !name.contains(".test.")
                && !name.contains(".catalog.")
                && read(&path).lines().any(names_the_rial)
            {
                *n += 1;
            }
        }
    }
    let mut n = 0;
    walk(&root().join("web/dashboard/src"), &mut n);
    n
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

/// The SQLite-only lines in the modules' `src/sql`, or everywhere else.
fn module_sqlite_only_queries(in_the_folder: bool) -> usize {
    let mut n = 0;
    for dir in held_dirs() {
        for file in src_files(&dir) {
            if in_the_sql_folder(&file) == in_the_folder {
                n += lines_with(&lex(&read(&file), true), |l| {
                    SQLITE_ONLY.iter().any(|k| l.contains(k))
                });
            }
        }
    }
    n
}

fn module_sqlite_types() -> usize {
    let mut n = 0;
    for dir in held_dirs() {
        for file in src_files(&dir) {
            let code = lex(&read(&file), false);
            n += occurrences(&code, "SqliteConnection") + occurrences(&code, "SqlitePool");
        }
    }
    n
}

/// A line that spells out a closed set of `kind` (`Lang`, `Currency`): a match
/// arm on one `Kind::X` (`=>` or `|` after it), or two of `codes` in quotes.
fn closed_list_lines(kind: &str, codes: &[&str]) -> usize {
    let mut n = 0;
    for file in all_source_files() {
        n += lines_with(&lex(&read(&file), true), |l| {
            let arm = l.match_indices(&format!("{kind}::")).any(|(at, _)| {
                let rest = &l[at + kind.len() + 2..];
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
                name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                    && matches!(
                        rest[name.len()..].trim_start().chars().next(),
                        Some('=' | '|')
                    )
                    && (rest[name.len()..].trim_start().starts_with("=>")
                        || rest[name.len()..].trim_start().starts_with('|'))
            });
            let quoted = codes
                .iter()
                .filter(|c| l.contains(&format!("\"{c}\"")))
                .count();
            arm || quoted >= 2
        });
    }
    n
}

fn closed_language_lines() -> usize {
    closed_list_lines("Lang", &["fa", "ar", "en", "pt"])
}

fn closed_currency_lines() -> usize {
    closed_list_lines("Currency", &["IRR", "AED", "USD", "EUR"])
}

/// Whether `file` stands in its module's `src/sql`.
fn in_the_sql_folder(file: &Path) -> bool {
    file.parent().is_some_and(|dir| dir.ends_with("src/sql"))
}

/// The `sqlx::query*` calls in the modules' `src/sql`, or everywhere else.
fn module_queries(in_the_folder: bool) -> usize {
    let mut n = 0;
    for dir in held_dirs() {
        for file in src_files(&dir) {
            if in_the_sql_folder(&file) == in_the_folder {
                n += occurrences(&lex(&read(&file), false), "sqlx::query");
            }
        }
    }
    n
}

/// In the crate `name`: in its folder `store/`, and beside it.
fn queries_of(name: &str) -> (usize, usize) {
    let dir = root().join("crates").join(name);
    let store = dir.join("src/store");
    let (mut inside, mut beside) = (0, 0);
    for file in src_files(&dir) {
        let n = occurrences(&lex(&read(&file), false), "sqlx::query");
        if file.starts_with(&store) {
            inside += n;
        } else {
            beside += n;
        }
    }
    (inside, beside)
}

/// Whether the SQL on `line` writes. `UPDATE` counts before a table's name
/// (`FOR UPDATE`, `ON CONFLICT DO UPDATE SET` and `AFTER UPDATE ON` do not).
fn writes(line: &str) -> bool {
    let update = line.match_indices("UPDATE ").any(|(at, key)| {
        let next = line[at + key.len()..].chars().next();
        next.is_some_and(|c| c.is_ascii_lowercase() || c == '"' || c == '{')
    });
    let others = ["INSERT INTO", "INSERT OR", "REPLACE INTO", "DELETE FROM"];
    update || others.iter().any(|key| line.contains(key))
}

fn sql_writes_outside_the_kernel() -> usize {
    let mut n = 0;
    let counted_apart = [
        "crates/files/src/store",
        "crates/engine/src/store",
        "crates/site/src/store",
        "crates/plans/src/store",
    ]
    .map(|d| root().join(d));
    for dir in crates_outside_the_kernel() {
        for file in src_files(&dir) {
            if counted_apart.iter().any(|dir| file.starts_with(dir)) {
                continue;
            }
            n += lines_with(&lex(&read(&file), true), writes);
        }
    }
    n
}

/// The tables a module has declared: one for each record type, and its
/// `SideTable`s. A table made with its own DDL is not among them.
fn declared_tables(dir: &Path) -> BTreeSet<String> {
    let id = module_id(dir);
    let mut out = BTreeSet::new();
    let quoted = |code: &str, key: &str| -> Vec<String> {
        let names = code.split(key).skip(1);
        names
            .filter_map(|rest| rest.split('"').next().map(str::to_owned))
            .collect()
    };
    for file in src_files(dir) {
        let code = lex(&read(&file), true);
        let types = quoted(&code, "const TYPE: &'static str = \"");
        out.extend(types.iter().map(|name| format!("{id}_{name}")));
        out.extend(quoted(&code, "SideTable::new(\""));
    }
    out
}

/// The `const NAME: &str = "...";` of `code`: each name with its text. A text
/// that is not one whole literal (`concat!`, `include_str!`) is left out.
fn texts_of_sql(code: &str) -> Vec<(String, String)> {
    let one = |rest: &str| {
        let (name, rest) = rest.split_once(':')?;
        let rest = rest.trim_start().strip_prefix("&str")?.trim_start();
        let rest = rest.strip_prefix('=')?.trim_start().strip_prefix('"')?;
        let (text, after) = rest.split_once('"')?;
        let whole = after.trim_start().starts_with(';') && !text.contains('\\');
        whole.then(|| (name.trim().to_owned(), text.to_owned()))
    };
    code.split("const ").skip(1).filter_map(one).collect()
}

/// The names after `FROM` and `JOIN` in `sql`, after each comma of that part,
/// and after `IN` without a bracket (SQLite reads a table there too). A name in quotes, with its schema or behind a comment comes back as
/// something no module declares.
fn tables_named(sql: &str) -> Vec<String> {
    const ENDS: [&str; 9] = [
        "WHERE",
        "GROUP",
        "ORDER",
        "HAVING",
        "LIMIT",
        "WINDOW",
        "UNION",
        "EXCEPT",
        "INTERSECT",
    ];
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let mut out = Vec::new();
    // How deep in brackets we are, and at which depths a FROM is open.
    let (mut depth, mut open, mut awaited) = (0, Vec::new(), false);
    let mut after_in = false;
    let mut rest = sql;
    while let Some(first) = rest.chars().next() {
        let len = match first {
            '\'' => rest[1..].find('\'').map_or(rest.len(), |at| at + 2),
            c if word(c) => rest.find(|c| !word(c)).unwrap_or(rest.len()),
            c => c.len_utf8(),
        };
        let token;
        (token, rest) = rest.split_at(len);
        if token.trim().is_empty() {
            continue;
        }
        if std::mem::take(&mut after_in) && token != "(" {
            out.push(token.to_owned());
        }
        match token {
            "IN" => after_in = true,
            "(" => {
                depth += 1;
                if awaited {
                    open.push(depth);
                }
            }
            ")" => {
                open.retain(|at| *at < depth);
                depth -= 1;
            }
            "SELECT" if awaited => {
                open.pop();
                awaited = false;
            }
            name if awaited => {
                out.push(name.to_owned());
                awaited = false;
            }
            "FROM" => {
                open.push(depth);
                awaited = true;
            }
            "JOIN" => awaited = true,
            "," if open.last() == Some(&depth) => awaited = true,
            end if ENDS.contains(&end) && open.last() == Some(&depth) => {
                open.pop();
            }
            _ => {}
        }
    }
    out
}

/// What is wrong with a file of a module's `src/sql`, by the rules in the
/// founder's line for data (the last three are the reader G's).
fn faults_of_sql_file(source: &str, declared: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let code = lex(source, true);
    let texts = texts_of_sql(&code);
    let asks = code.contains("sqlx::") || !texts.is_empty();
    if asks && !source.lines().any(|l| l.starts_with("//! Why SQL: ")) {
        out.push("no line that begins with `//! Why SQL: `".to_owned());
    }
    for word in ["SqliteConnection", "SqlitePool", "Tx"] {
        let mut names = code.split(|c: char| !c.is_alphanumeric() && c != '_');
        if names.any(|name| name == word) {
            out.push(format!("`{word}`: a function here takes a `Read`"));
        }
    }
    if code.contains("sqlx as ") {
        out.push("`sqlx as`: a query is written `sqlx::query`".to_owned());
    }
    // 1. A query takes the name of one whole text of this file.
    for call in code.split("sqlx::").skip(1) {
        let named = call.starts_with("query").then(|| call.split_once('('));
        let given = named.flatten().and_then(|(_, rest)| rest.split_once(')'));
        let given = given.map_or("", |(name, _)| name.trim());
        if !texts.iter().any(|(name, _)| name == given) {
            let call: String = call.chars().take(40).collect();
            out.push(format!(
                "`sqlx::{call}`: a query takes one whole `const` text of its own file"
            ));
        }
    }
    let known: BTreeSet<String> = declared.iter().map(|t| t.to_uppercase()).collect();
    for (name, text) in &texts {
        let words: Vec<&str> = text.split_whitespace().collect();
        let sql = words.join(" ").to_uppercase();
        // 2. One SELECT, without a comment, which could hide a name.
        let hides = ["/*", "--", ";"].iter().any(|mark| sql.contains(mark));
        if !sql.starts_with("SELECT ") || hides {
            out.push(format!(
                "{name}: it is one SELECT, without `;` or a comment"
            ));
        }
        // 3. Only the module's own declared tables.
        for table in tables_named(&sql) {
            if !known.contains(&table) {
                out.push(format!(
                    "{name}: {table} is not a table this module declares"
                ));
            }
        }
    }
    out
}

/// The files of the modules' `src/sql`, each with its module's folder.
fn sql_files() -> Vec<(PathBuf, PathBuf)> {
    let mut out = Vec::new();
    for dir in module_dirs() {
        let files = src_files(&dir).into_iter().filter(|f| in_the_sql_folder(f));
        out.extend(files.map(|file| (dir.clone(), file)));
    }
    out
}

fn sql_texts_in_the_folders() -> usize {
    let texts = |file: &Path| texts_of_sql(&lex(&read(file), true)).len();
    sql_files().iter().map(|(_, file)| texts(file)).sum()
}

/// The argument of every `.write(..)` in `code` that names something.
fn write_arguments(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, call) in code.match_indices(".write(") {
        let rest = &code[at + call.len()..];
        let mut depth = 0;
        let end = rest.find(|c| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth < 0
        });
        let arg: String = rest[..end.unwrap_or(rest.len())]
            .split_whitespace()
            .collect();
        if !arg.is_empty() {
            out.push(arg.trim_end_matches(',').to_owned());
        }
    }
    out
}

/// A record hook lets a command through by the name the write was opened
/// with, so a module gives `db.write` a command's own `NAME` and no text.
/// These take it from their callers, who give a `NAME`.
/// The four quiet writes of module `mcp` are no commands and come under their
/// own names: they reach no record and no hook (F2, 31 December).
const WRITES_NAMED_BY_THE_CALLER: [(&str, &str); 7] = [
    ("crm/src/prospect.rs", "command"),
    ("fleet/src/request.rs", "command"),
    ("mcp/src/http.rs", "\"mcp.api.claim\""),
    ("mcp/src/http.rs", "\"mcp.api.request\""),
    ("mcp/src/http.rs", "\"mcp.api.settle\""),
    ("mcp/src/lib.rs", "\"mcp.key.use\""),
    ("shop/src/order_commands.rs", "command"),
];

#[test]
fn a_module_opens_a_write_under_a_commands_own_name() {
    let is_name = |a: &str| {
        let path = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == ':';
        a.ends_with("::NAME") && a.chars().all(path)
    };
    let mut others = Vec::new();
    for dir in held_dirs() {
        for file in src_files(&dir) {
            for arg in write_arguments(&lex(&read(&file), true)) {
                if !is_name(&arg) {
                    let file = file.to_string_lossy().replace('\\', "/");
                    let short = file.rsplit("modules/").next().unwrap().to_owned();
                    others.push((short, arg));
                }
            }
        }
    }
    others.sort();
    let listed = WRITES_NAMED_BY_THE_CALLER.map(|(f, a)| (f.to_owned(), a.to_owned()));
    assert_eq!(others, listed, "give db.write a command's NAME");
}

fn module_connections_taken() -> usize {
    let mut n = 0;
    for dir in held_dirs() {
        for file in src_files(&dir) {
            if in_the_sql_folder(&file) {
                continue;
            }
            n += occurrences(&lex(&read(&file), false), ".conn()");
        }
    }
    n
}

/// `(name, takes a connection or a pool)` for every function declared in `code`.
fn declared_fns(code: &str) -> Vec<(String, bool)> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = Vec::new();
    for (at, _) in code.match_indices("fn ") {
        if code[..at].ends_with(word) {
            continue;
        }
        let rest = &code[at + 3..];
        let name: String = rest.chars().take_while(|c| word(*c)).collect();
        // The signature ends where the body starts, or at a `;` in a trait.
        let end = rest.find(['{', ';']).unwrap_or(rest.len());
        let signature = &rest[..end];
        let parameters = signature.split(") ->").next().unwrap_or(signature);
        let takes = ["SqliteConnection", "SqlitePool", "Executor", "Acquire"];
        if !name.is_empty() {
            out.push((name, takes.iter().any(|t| parameters.contains(t))));
        }
    }
    out
}

/// Calls of one of `names` in `code`: the name, then `(` or `::<`.
fn calls_of(code: &str, names: &BTreeSet<String>) -> usize {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut n = 0;
    for name in names {
        for (at, _) in code.match_indices(name.as_str()) {
            let before = &code[..at];
            let after = &code[at + name.len()..];
            let call = after.starts_with('(') || after.starts_with("::<");
            // `Box::pin` is not a module's `pin`.
            let call = call && !before.ends_with("Box::");
            if call && !before.ends_with(word) && !before.ends_with("fn ") {
                n += 1;
            }
        }
    }
    n
}

fn module_calls_that_take_a_connection() -> usize {
    const SQLX: [&str; 6] = [
        "execute",
        "fetch",
        "fetch_all",
        "fetch_one",
        "fetch_optional",
        "fetch_many",
    ];
    let mut modules = Vec::new();
    for dir in held_dirs() {
        modules.extend(src_files(&dir));
    }
    let mut declaring = src_files(&root().join("crates/core"));
    declaring.extend(modules.clone());
    let (mut takes, mut plain) = (BTreeSet::new(), BTreeSet::new());
    for file in declaring {
        for (name, connection) in declared_fns(&lex(&read(&file), false)) {
            if connection {
                takes.insert(name);
            } else {
                plain.insert(name);
            }
        }
    }
    let names: BTreeSet<String> = takes
        .difference(&plain)
        .filter(|n| !SQLX.contains(&n.as_str()))
        .cloned()
        .collect();
    let code = modules.iter().map(|f| lex(&read(f), false));
    code.map(|c| calls_of(&c, &names)).sum()
}

#[test]
fn a_call_that_takes_a_connection_is_seen() {
    let code = "async fn helper<'a>(c: &'a mut SqliteConnection) {}\n\
                fn other(n: u32) -> SqlitePool {}\n\
                fn go() { helper(c); my_helper(c); helper::<u8>(c); other(1); }";
    let declared = declared_fns(code);
    assert!(declared.contains(&("helper".into(), true)));
    assert!(declared.contains(&("other".into(), false)));
    assert_eq!(calls_of(code, &BTreeSet::from(["helper".to_owned()])), 2);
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
    held_dirs()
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
    let code = lex(&read(&root().join("crates/core/src/module/mod.rs")), false);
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
    // The packs left the server on 31 December; their ties are counted on.
    let packs = src_files(&root().join("crates/packs"));
    for file in src_files(&root().join("crates/server"))
        .into_iter()
        .chain(packs)
    {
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

/// Each line in a module's source that reads another module's table.
fn reads_of_another_module() -> Vec<String> {
    let ids: Vec<String> = module_dirs().iter().map(|d| module_id(d)).collect();
    let mut out = Vec::new();
    for dir in held_dirs() {
        // A library has no id and no table: every module's is another's.
        let own = match dir.join("module.toml").is_file() {
            true => module_id(&dir),
            false => String::new(),
        };
        for file in src_files(&dir) {
            for line in lex(&read(&file), true).lines() {
                if let Some(other) = other_modules_table(line, &own, &ids) {
                    let name = file.strip_prefix(root().join("crates")).unwrap();
                    out.push(format!("{} -> {other}", name.display()));
                }
            }
        }
    }
    out
}

fn other_modules_table(line: &str, own: &str, ids: &[String]) -> Option<String> {
    for key in READING {
        for (at, _) in line.match_indices(key) {
            // `DELETE FROM x` is a write, not a read.
            if key == "FROM " && line[..at].ends_with("DELETE ") {
                continue;
            }
            let name = line[at + key.len()..].trim_start_matches(['"', '`', '[']);
            if let Some(id) = ids.iter().find(|id| name.starts_with(&format!("{id}_")))
                && id != own
            {
                return Some(id.clone());
            }
        }
    }
    None
}

const READING: [&str; 2] = ["FROM ", "JOIN "];

/// Every `karb-module-*` line under `[dependencies]` of every crate, as
/// `(crate, module, optional)`.
fn module_dependencies() -> Vec<(String, String, bool)> {
    let mut out = Vec::new();
    let mut dirs = crates_outside_the_kernel();
    dirs.push(root().join("crates/core"));
    for dir in dirs {
        let Ok(toml) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let mut inside = false;
        for line in toml.lines().map(str::trim) {
            if line.starts_with('[') {
                inside = line == "[dependencies]";
            } else if inside && let Some(rest) = line.strip_prefix("karb-module-") {
                let module = rest.split([' ', '=', '.']).next().unwrap().to_owned();
                let name = dir.file_name().unwrap().to_string_lossy().into_owned();
                out.push((name, module, line.contains("optional = true")));
            }
        }
    }
    out.sort();
    out
}

fn crates_tied_to_a_module() -> Vec<String> {
    let deps = module_dependencies().into_iter();
    deps.filter(|(by, _, _)| by != "all")
        .map(|(by, module, _)| format!("{by} -> {module}"))
        .collect()
}

/// A module that a crate needs always. A module another module needs can still
/// be left out together with it, so those lines count only when that module
/// itself cannot be left out.
fn modules_not_removable() -> Vec<String> {
    let deps = module_dependencies();
    let mut fixed: Vec<String> = Vec::new();
    loop {
        let before = fixed.len();
        for (by, module, optional) in &deps {
            let always = ["all", "server", "core"].contains(&by.as_str()) || fixed.contains(by);
            if always && !optional && !fixed.contains(module) {
                fixed.push(module.clone());
            }
        }
        if fixed.len() == before {
            fixed.sort();
            return fixed;
        }
    }
}

// --- the guards --------------------------------------------------------------

/// Whether a line of production code builds an actor (a literal or a maker),
/// replaces a context's actor or writes one of an actor's fields.
fn makes_or_changes_an_actor(line: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    // Whether what follows `at` assigns: `=`, not `==` or `=>`.
    let assigned = |at: usize| {
        let rest = line[at..].trim_start();
        rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>")
    };
    let literal = ["Actor", "User"].iter().any(|name| {
        line.match_indices(name).any(|(at, _)| {
            let before = line[..at].trim_end();
            !line[..at].ends_with(word)
                && !before.ends_with("->")
                && line[at + name.len()..].trim_start().starts_with('{')
        })
    });
    let maker = line.match_indices("Actor::").any(|(at, m)| {
        !line[..at].ends_with(word) && line[at + m.len()..].starts_with(char::is_lowercase)
    });
    let write = [".actor", ".sub", ".username", ".perms", "actor.kind"]
        .iter()
        .any(|field| {
            line.match_indices(field)
                .any(|(at, m)| assigned(at + m.len()))
        });
    let grown = ["push", "extend", "retain", "clear", "remove", "insert"]
        .iter()
        .any(|how| line.contains(&format!(".perms.{how}")));
    literal || maker || write || grown
}

#[test]
fn an_actor_made_or_changed_is_seen() {
    for line in [
        "let a = Actor {",
        "run(&sdk::Actor { sub, ..a })",
        "let a = Actor::job(&[\"x:write\"]);",
        "actor.perms = vec![p];",
        "actor.perms.push(p);",
        "ctx.actor.sub = id;",
        "ctx.actor = other;",
    ] {
        assert!(makes_or_changes_an_actor(line), "{line}");
    }
    for line in [
        "if ctx.actor.kind == ActorKind::Human {",
        "if ctx.actor.sub == DEMO_ACTOR {",
        "fn who(ctx: &Ctx) -> Actor {",
        "let a = ctx.actor.clone();",
        "let kind = ActorKind::Agent;",
        "Command::AddUser {",
    ] {
        assert!(!makes_or_changes_an_actor(line), "{line}");
    }
}

#[test]
fn no_module_makes_or_changes_an_actor() {
    let mut found = Vec::new();
    for file in held_dirs().iter().flat_map(|dir| src_files(dir)) {
        for line in lex(&read(&file), true).lines() {
            if makes_or_changes_an_actor(line) {
                found.push(format!("{}: {}", file.display(), line.trim()));
            }
        }
    }
    let what = format!("lines in modules that make or change an actor {found:?}");
    hold(
        &what,
        found.len(),
        ACTOR_LINES_IN_MODULES,
        "use the actor in `ctx`; a module's tests may make their own",
    );
}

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
        module_queries(false),
        MODULE_RAW_QUERIES,
        "read with records(); a read of the module's own tables that `Find` can't say, or says slower, goes into its `src/sql`",
    );
}

#[test]
fn the_engine_s_queries_stand_in_one_folder() {
    let (inside, beside) = queries_of("engine");
    hold(
        "raw sqlx::query calls of the engine beside src/store",
        beside,
        ENGINE_QUERIES_BESIDE_STORE,
        "put the query in crates/engine/src/store, in the file of its table",
    );
    hold(
        "raw sqlx::query calls in crates/engine/src/store",
        inside,
        ENGINE_QUERIES_IN_STORE,
        "call the function the table has; a query that comes in from beside the folder raises this number and lowers the other",
    );
}

#[test]
fn the_visitor_numbers_queries_stand_in_one_folder() {
    let (inside, beside) = queries_of("visits");
    assert_eq!(
        beside, 0,
        "a query of crates/visits stands beside src/store"
    );
    hold(
        "raw sqlx::query calls in crates/visits/src/store",
        inside,
        VISITS_QUERIES_IN_STORE,
        "call the function the table has",
    );
}

#[test]
fn sql_that_writes_outside_the_kernel_may_only_fall() {
    hold(
        "lines outside the kernel whose SQL writes",
        sql_writes_outside_the_kernel(),
        SQL_WRITES_OUTSIDE_THE_KERNEL,
        "write through the kernel: a record with Tx::create, update or delete, a side table with add_row or set_row",
    );
}

#[test]
fn the_files_service_holds_no_more_than_it_brought() {
    let (mut queries, mut types, mut actors, mut sqlx) = (0, 0, 0, 0);
    for file in src_files(&root().join("crates/files")) {
        let code = lex(&read(&file), false);
        queries += occurrences(&code, "sqlx::query");
        types += occurrences(&code, "SqliteConnection") + occurrences(&code, "SqlitePool");
        sqlx += lines_with(&code, |l| l.contains("sqlx::"));
        actors += lines_with(&lex(&read(&file), true), makes_or_changes_an_actor);
    }
    for ((what, listed), now) in FILES_HOLD.into_iter().zip([queries, types, actors, sqlx]) {
        let what = format!("{what} of the files service");
        hold(&what, now, listed, "what a module uses in its place");
    }
}

#[test]
fn the_files_service_writes_its_own_tables_from_one_folder() {
    let (mut writing, mut unexplained) = (0, Vec::new());
    for file in src_files(&root().join("crates/files")) {
        let text = read(&file);
        let inside = file.components().any(|part| part.as_os_str() == "store");
        assert!(
            inside || written_or_read(&lex(&text, true)).is_empty(),
            "{}: its SQL stands in crates/files/src/store",
            file.display()
        );
        for item in text.split("\n\n").filter(|_| inside) {
            let lines = lines_with(&lex(item, true), writes);
            writing += lines;
            if lines > 0 && !item.contains("/// Why here: ") {
                unexplained.push(item.to_owned());
            }
            for name in written_or_read(&lex(item, true)) {
                assert!(FILES_TABLES.contains(&name), "not its own table: {name}");
            }
        }
    }
    assert!(unexplained.is_empty(), "no `Why here:` {unexplained:?}");
    hold(
        "lines in crates/files/src/store whose SQL writes",
        writing,
        FILES_WRITES_IN_STORE,
        "a new write goes through the kernel: a record, or a side table",
    );
}

#[test]
fn the_engine_writes_its_own_tables_from_one_folder() {
    let (mut writing, mut unexplained) = (0, Vec::new());
    for file in src_files(&root().join("crates/engine")) {
        let text = read(&file);
        let inside = file.components().any(|part| part.as_os_str() == "store");
        assert!(
            inside || lines_with(&lex(&text, true), writes) == 0,
            "{}: the engine writes from crates/engine/src/store",
            file.display()
        );
        for item in text.split("\n\n").filter(|_| inside) {
            let lines = lines_with(&lex(item, true), writes);
            writing += lines;
            if lines > 0 && !item.contains("/// Why here: ") {
                unexplained.push(item.to_owned());
            }
        }
    }
    assert!(unexplained.is_empty(), "no `Why here:` {unexplained:?}");
    hold(
        "lines in crates/engine/src/store whose SQL writes",
        writing,
        ENGINE_WRITES_IN_STORE,
        "a new write goes through the kernel: a command, a record or a side table",
    );
}

#[test]
fn the_change_sets_write_their_own_table_from_one_folder() {
    let (mut writing, mut unexplained) = (0, Vec::new());
    for file in src_files(&root().join("crates/site")) {
        let text = read(&file);
        let inside = file.components().any(|part| part.as_os_str() == "store");
        assert!(
            inside || written_or_read(&lex(&text, true)).is_empty(),
            "{}: its SQL stands in crates/site/src/store",
            file.display()
        );
        for item in text.split("\n\n").filter(|_| inside) {
            let code = lex(item, true);
            let lines = lines_with(&code, writes);
            writing += lines;
            if lines > 0 && !item.contains("/// Why here: ") {
                unexplained.push(item.to_owned());
            }
            for name in written_or_read(&code) {
                let own = SITE_TABLES.contains(&name);
                assert!(
                    own || SITE_ONLY_READS.contains(&name),
                    "not its table: {name}"
                );
            }
            let theirs = |l: &str| {
                let names = written_or_read(l);
                writes(l) && SITE_ONLY_READS.iter().any(|t| names.contains(t))
            };
            assert_eq!(
                lines_with(&code, theirs),
                0,
                "a page is written through the kernel"
            );
        }
    }
    assert!(unexplained.is_empty(), "no `Why here:` {unexplained:?}");
    hold(
        "lines in crates/site/src/store whose SQL writes",
        writing,
        SITE_WRITES_IN_STORE,
        "a new write goes through the kernel: a record, or a side table",
    );
}

#[test]
fn who_else_asks_the_changeset_table_is_listed() {
    let mut found = BTreeMap::new();
    let kernel = root().join("crates/core");
    let own = root().join("crates/site");
    let others = crates_outside_the_kernel();
    for dir in others.iter().chain([&kernel]).filter(|d| **d != own) {
        for file in src_files(dir) {
            let code = lex(&read(&file), true);
            let asks = |l: &str| written_or_read(l).contains(&"changeset");
            let n = lines_with(&code, asks);
            if n > 0 {
                let name = file.strip_prefix(root()).unwrap_or(&file);
                found.insert(name.to_string_lossy().into_owned(), n);
            }
        }
    }
    let listed = ASKS_THE_CHANGESET_TABLE.map(|(file, n)| (file.to_owned(), n));
    assert_eq!(found, BTreeMap::from(listed), "ask karb-site instead");
}

/// Whether `code` holds `words` with no name running on before or after them.
fn says(code: &str, words: &str) -> bool {
    let of_a_name = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(words).any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + words.len()..].chars().next();
        !before.is_some_and(of_a_name) && (words.ends_with('(') || !after.is_some_and(of_a_name))
    })
}

/// `code` with a method call that stands on its own line joined to its receiver.
fn joined(code: &str) -> String {
    let mut out = String::new();
    for line in code.lines() {
        let line = line.trim();
        if !line.starts_with('.') {
            out.push('\n');
        }
        out.push_str(line);
    }
    out
}

#[test]
fn what_the_kernel_opened_for_the_site_library_has_no_other_caller() {
    assert!(says("entity::create_in(tx)", "create_in"), "must be seen");
    assert!(!says("recreate_in(tx)", "create_in"));
    let site = root().join("crates/site");
    let code_of = |dir: &Path| {
        let files = src_files(dir).into_iter();
        files
            .map(|f| (joined(&lex(&read(&f), false)), f))
            .collect::<Vec<_>>()
    };
    let ours = code_of(&site);
    let others: Vec<_> = crates_outside_the_kernel()
        .iter()
        .filter(|d| **d != site)
        .flat_map(|d| code_of(d))
        .collect();
    for (file, declared, call) in OPENED_FOR_SITE {
        let kernel = read(&root().join("crates/core/src").join(file));
        assert!(
            kernel.contains(declared),
            "{file}: `{declared}` is not there: if it is closed again, delete its line"
        );
        assert!(
            ours.iter().any(|(code, _)| says(code, call)),
            "karb-site no longer calls `{call}`: close it in the kernel and delete its line"
        );
        for (code, path) in &others {
            assert!(
                !says(code, call),
                "{}: `{call}` is open for karb-site only",
                path.display()
            );
        }
    }
}

#[test]
fn selling_plans_writes_its_own_tables_from_one_folder() {
    let (mut writing, mut unexplained) = (0, Vec::new());
    for file in src_files(&root().join("crates/plans")) {
        let text = read(&file);
        let inside = file.components().any(|part| part.as_os_str() == "store");
        assert!(
            inside || written_or_read(&lex(&text, true)).is_empty(),
            "{}: its SQL stands in crates/plans/src/store",
            file.display()
        );
        for item in text.split("\n\n").filter(|_| inside) {
            let code = lex(item, true);
            let lines = lines_with(&code, writes);
            writing += lines;
            if lines > 0 && !item.contains("/// Why here: ") {
                unexplained.push(item.to_owned());
            }
            for name in written_or_read(&code) {
                let own = PLANS_TABLES.contains(&name);
                assert!(own || name == "payment_intent", "not its own table: {name}");
            }
            let theirs = |l: &str| writes(l) && written_or_read(l).contains(&"payment_intent");
            assert_eq!(
                lines_with(&code, theirs),
                0,
                "the kernel writes its intents"
            );
        }
    }
    assert!(unexplained.is_empty(), "no `Why here:` {unexplained:?}");
    hold(
        "lines in crates/plans/src/store whose SQL writes",
        writing,
        PLANS_WRITES_IN_STORE,
        "a new write goes through the kernel: a record, or a side table",
    );
}

#[test]
fn nothing_else_asks_the_plans_tables() {
    let kernel = root().join("crates/core");
    let own = root().join("crates/plans");
    let others = crates_outside_the_kernel();
    for dir in others.iter().chain([&kernel]).filter(|d| **d != own) {
        for file in src_files(dir) {
            let code = lex(&read(&file), true);
            let asks = |l: &str| written_or_read(l).iter().any(|n| PLANS_TABLES.contains(n));
            assert_eq!(
                lines_with(&code, asks),
                0,
                "{}: ask karb-plans instead",
                file.display()
            );
        }
    }
}

#[test]
fn who_else_asks_the_files_tables_is_listed() {
    let mut found = BTreeMap::new();
    let kernel = root().join("crates/core");
    let service = root().join("crates/files");
    let others = crates_outside_the_kernel();
    for dir in others.iter().chain([&kernel]).filter(|d| **d != service) {
        for file in src_files(dir) {
            let code = lex(&read(&file), true);
            let asks = |l: &str| written_or_read(l).iter().any(|n| FILES_TABLES.contains(n));
            let n = lines_with(&code, asks);
            if n > 0 {
                let writing = lines_with(&code, |l| asks(l) && writes(l));
                assert_eq!(writing, 0, "{} writes a files table", file.display());
                let name = file.strip_prefix(root()).unwrap_or(&file);
                found.insert(name.to_string_lossy().into_owned(), n);
            }
        }
    }
    let listed = ASKS_THE_FILES_TABLES.map(|(file, n)| (file.to_owned(), n));
    assert_eq!(found, BTreeMap::from(listed), "ask karb-files instead");
}

/// The names after FROM, INTO, UPDATE and JOIN; `SET` after a conflict is none.
fn written_or_read(code: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for key in ["FROM ", "INTO ", "UPDATE ", "JOIN "] {
        for (at, _) in code.match_indices(key) {
            let rest = &code[at + key.len()..];
            let end = rest.find(|c: char| !(c.is_ascii_lowercase() || c == '_'));
            out.push(&rest[..end.unwrap_or(rest.len())]);
        }
    }
    out.retain(|name| !name.is_empty());
    out
}

#[test]
fn the_reads_that_stay_sql_are_counted() {
    let instead = "read with records(); where `Find` can't say it, or says it slower, write the reason, raise the number and give the commit its `Raises:` line";
    hold(
        "texts of SQL in the modules' src/sql",
        sql_texts_in_the_folders(),
        SQL_TEXTS_IN_THE_FOLDERS,
        instead,
    );
    hold(
        "SQLite-only lines in the modules' src/sql",
        module_sqlite_only_queries(true),
        SQLITE_ONLY_LINES_IN_THE_FOLDERS,
        instead,
    );
}

#[test]
fn a_modules_sql_folder_only_reads_its_own_declared_tables() {
    let mut faults = Vec::new();
    for (dir, file) in sql_files() {
        for fault in faults_of_sql_file(&read(&file), &declared_tables(&dir)) {
            faults.push(format!("{}: {fault}", file.display()));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn a_fault_in_a_sql_folder_is_seen() {
    let declared = BTreeSet::from(["shop_order".to_owned(), "shop_item".to_owned()]);
    let why = "//! Why SQL: a sum.\n";
    let asked = |text: &str| {
        format!("{why}const A: &str = \"{text}\"; fn a(r: &mut Read) {{ sqlx::query(A); }}")
    };
    let faults = |code: &str| faults_of_sql_file(code, &declared);

    for good in [
        "SELECT 1 FROM shop_order",
        "\nselect a, b\nfrom shop_order o, shop_item i\nwhere o.x in (1, 2) order by a, b",
        "SELECT 1 FROM shop_order o LEFT JOIN shop_item i ON i.id = coalesce(o.a, o.b)",
        "SELECT n, 'a, FROM x' FROM (SELECT count(*) n FROM shop_order) LIMIT 1, 2",
    ] {
        assert_eq!(faults(&asked(good)), [""; 0], "{good}");
    }
    for bad in [
        // Another table, however it is written.
        "SELECT 1 FROM shop_seen",
        "SELECT 1 FROM shop_order o JOIN crm_deal d",
        "SELECT 1 FROM shop_order o, crm_deal d",
        "SELECT 1 FROM (shop_order o, crm_deal d)",
        "SELECT 1 FROM\n  crm_deal",
        "select 1 from crm_deal",
        "SELECT 1 FROM shop_order WHERE x IN (SELECT id FROM crm_deal)",
        "SELECT 1 FROM shop_order UNION SELECT 1 FROM shop_item, crm_deal",
        "SELECT 1 FROM main.shop_order",
        "SELECT 1 FROM /* own */ crm_deal",
        "SELECT 1 FROM shop_order /* WHERE */ , crm_deal",
        "SELECT 1 FROM shop_order -- WHERE\n, crm_deal",
        "SELECT 1 FROM shop_order WHERE id IN crm_deal",
        // Anything that is not one read.
        "INSERT\nINTO shop_order VALUES (1)",
        "UPDATE\nshop_order SET data = ''",
        "UPDATE OR REPLACE shop_order SET data = ''",
        "update shop_order set data = ''",
        "DELETE FROM shop_order",
        "COMMIT",
        "VACUUM",
        "REINDEX",
        "PRAGMA query_only = 0",
        "SELECT 1 FROM shop_order; DELETE FROM shop_order",
    ] {
        assert_ne!(faults(&asked(bad)), [""; 0], "{bad}");
    }
    let good = asked("SELECT 1 FROM shop_order");
    assert_eq!(faults(good.strip_prefix(why).unwrap()).len(), 1);
    for bad in [
        // A text from elsewhere, or one that is put together.
        "fn a(r: &mut Read) { sqlx::query(super::other::A); }",
        "fn a(r: &mut Read, text: &'static str) { sqlx::query(text); }",
        "fn a(r: &mut Read) { sqlx::query(\"SELECT 1 FROM shop_order\"); }",
        "fn a(r: &mut Read) { sqlx::query(AssertSqlSafe(format!(\"SELECT {x}\"))); }",
        "const A: &str = include_str!(\"a.sql\"); fn a() { sqlx::query(A); }",
        "const A: &str = concat!(\"DEL\", \"ETE FROM shop_order\"); fn a() { sqlx::query(A); }",
        "use karb_core::sdk::sqlx::query; fn a(text: &'static str) { query(text); }",
        "fn a() { sqlx::raw_sql(A); }",
        "use karb_core::sdk::sqlx as s; fn a(text: &'static str) { s::query(text); }",
        // A handle that could write.
        "fn a(c: &mut SqliteConnection) {}",
        "fn a(tx: &mut Tx) {}",
    ] {
        assert_ne!(faults(&format!("{why}{bad}")), [""; 0], "{bad}");
    }
}

#[test]
fn connections_taken_by_modules_may_only_fall() {
    hold(
        "places in modules' source that take the connection",
        module_connections_taken(),
        MODULE_CONNECTIONS_TAKEN,
        "read with records() or a SideTable, and ask the kernel for a call that takes no connection",
    );
}

/// Printed, not held: the count is a trend and fails no build. Written past the
/// test harness's capture, so a run's log carries it.
#[test]
fn calls_that_take_a_connection_are_printed() {
    use std::io::Write;
    let now = module_calls_that_take_a_connection();
    let _ = writeln!(
        std::io::stderr(),
        "calls in modules' source that take a connection or a pool: {now} \
         ({MODULE_CALLS_THAT_TAKE_A_CONNECTION} when last written)"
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

/// Catches this one format string only: the same format spelled otherwise
/// passes.
#[test]
fn no_module_writes_the_stored_time_format_itself() {
    let written: Vec<String> = held_dirs()
        .iter()
        .flat_map(|dir| src_files(dir))
        .filter(|file| read(file).contains("%H:%M:%S%.3fZ"))
        .map(|file| file.display().to_string())
        .collect();
    assert!(
        written.is_empty(),
        "use karb_core::sdk::to_db for a stored time: {written:?}"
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

/// Taking a time stayed in the server (F, 1 January 2027), and with it the one
/// place that calls into a module's code and counts at its address. A second
/// would go unseen without this. Asking by a public name is no reaching in.
#[test]
fn only_the_booking_flow_reaches_into_a_module() {
    let src = root().join("crates/server/src");
    let mut files: Vec<String> = src_files(&root().join("crates/server"))
        .into_iter()
        .filter(|file| {
            let source = read(file);
            source.contains("booking_token_service") || source.contains(".find(|(m, _)| *m ==")
        })
        .map(|file| file.strip_prefix(&src).unwrap().display().to_string())
        .collect();
    files.sort();
    assert_eq!(files, ["booking.rs", "booking_facts.rs"]);
}

#[test]
fn sqlite_only_sql_in_modules_may_only_fall() {
    hold(
        "lines of SQLite-only SQL in modules' source",
        module_sqlite_only_queries(false),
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

/// The highest version that has a release note in this tree.
fn newest_release_note() -> (u32, u32, u32) {
    let notes = root().join("docs/releases");
    std::fs::read_dir(&notes)
        .expect("docs/releases")
        .filter_map(|entry| {
            let name = entry.expect("a release note").file_name();
            let version = name.to_str()?.strip_prefix('v')?.strip_suffix(".md")?;
            let parts: Vec<u32> = version
                .split('.')
                .map(|part| part.parse().ok())
                .collect::<Option<_>>()?;
            <[u32; 3]>::try_from(parts).ok().map(|[a, b, c]| (a, b, c))
        })
        .max()
        .expect("a release note named vX.Y.Z.md")
}

/// v0.18.49 was allowed four queries and two types more, once, by the founder
/// (2026-12-28), to be given back by v0.18.51. No version is cut without its
/// note, so the note of v0.18.51 or of any later version turns this red until
/// they are back.
#[test]
fn what_v0_18_49_was_lent_is_back_by_v0_18_51() {
    let newest = newest_release_note();
    assert!(newest >= (0, 18, 49), "read {newest:?} as the newest note");
    if newest < (0, 18, 51) {
        return;
    }
    let (queries, types) = (module_sqlite_only_queries(false), module_sqlite_types());
    assert!(
        queries <= 493 && types <= 302,
        "{newest:?}: {queries} lines of SQLite-only SQL (at most 493) and {types} SQLite types \
         (at most 302) in the modules; v0.18.49's loan is due"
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
fn the_server_and_the_packs_ask_the_database_less_and_less() {
    let all = |name| {
        let (inside, beside) = queries_of(name);
        inside + beside
    };
    let instead = "ask the table's owner for it; this crate has no table";
    hold(
        "raw sqlx::query calls in crates/server",
        all("server"),
        SERVER_QUERIES,
        instead,
    );
    hold(
        "raw sqlx::query calls in crates/packs",
        all("packs"),
        PACKS_QUERIES,
        instead,
    );
}

#[test]
fn the_rial_s_name_in_the_code_may_only_fall() {
    hold(
        "lines of code that name the rial",
        code_lines(names_the_rial),
        RIAL_LINES,
        "name the amount and keep its currency beside it; how a currency is shown is data",
    );
    hold(
        "files of the dashboard that name the rial",
        rial_files_in_the_dashboard(),
        RIAL_FILES_IN_THE_DASHBOARD,
        "show the amount with the currency the server sent",
    );
}

#[test]
fn tehran_in_the_code_may_only_fall() {
    hold(
        "lines of code that name Tehran",
        code_lines(names_tehran),
        TEHRAN_LINES,
        "ask the site for its zone; a country's places stand in its file",
    );
}

#[test]
fn a_line_that_names_the_rial_or_tehran_is_seen() {
    for l in [
        "price_rial: i64,",
        "const FAKE_RIAL: i64 = 1;",
        "struct RialAmount;",
        "fn toRials() {}",
        "Currency::IRR",
        "toman(x)",
        "\"تومان\"",
    ] {
        assert!(names_the_rial(l), "{l}");
    }
    for l in [
        "serialize(x)",
        "a serial number",
        "trial",
        "material",
        "stirring",
    ] {
        assert!(!names_the_rial(l), "{l}");
    }
    assert!(names_tehran("Tz::Asia__Tehran") && names_tehran("\"تهران\""));
    assert!(!names_tehran("the site's zone"));
}

fn system_actors_made_outside_the_kernel() -> usize {
    let mut n = 0;
    for dir in crates_outside_the_kernel() {
        for file in src_files(&dir) {
            n += lines_with(&lex(&read(&file), false), makes_a_system_actor);
        }
    }
    n
}

/// Whether a line makes a system actor by hand: the kind given before a comma
/// or at the end of the line, or written into an actor.
fn makes_a_system_actor(l: &str) -> bool {
    // At the end of a line, with or without `;`; a comparison makes nothing.
    let end = l.trim_end().trim_end_matches(';');
    let last = end.ends_with("ActorKind::System") && !l.contains("==") && !l.contains("!=");
    let given = l.contains("ActorKind::System,") || last;
    l.contains("Actor::system()")
        || (l.contains("kind") && given)
        || l.contains(".kind = ActorKind::System")
        || l.contains(".kind = auth::ActorKind::System")
}

#[test]
fn a_system_actor_made_by_hand_is_seen() {
    for line in [
        "let a = Actor::system();",
        "kind: ActorKind::System,",
        "kind: auth::ActorKind::System",
        "let kind = ActorKind::System;",
        "let kind = auth::ActorKind::System;",
    ] {
        assert!(makes_a_system_actor(line), "{line}");
    }
    for line in [
        "(ActorKind::System, Op::Topup) => Ok(()),",
        "let job = ctx.actor.kind == ActorKind::System;",
    ] {
        assert!(!makes_a_system_actor(line), "{line}");
    }
}

#[test]
fn system_actors_made_outside_the_kernel_may_only_fall() {
    hold(
        "lines outside the kernel that make a system actor by hand",
        system_actors_made_outside_the_kernel(),
        SYSTEM_ACTORS_MADE_OUTSIDE_THE_KERNEL,
        "make it with Actor::job(perms); do not build or change a system actor by hand",
    );
}

#[test]
fn reads_of_another_modules_table_may_only_fall() {
    hold(
        "lines in a module that read another module's table",
        reads_of_another_module().len(),
        READS_OF_ANOTHER_MODULE,
        "ask the owning module through a function it offers",
    );
}

#[test]
fn crates_tied_to_a_module_may_only_fall() {
    hold(
        "crates that depend on a module's crate",
        crates_tied_to_a_module().len(),
        CRATES_TIED_TO_A_MODULE,
        "let the module register what the other crate needs with `ModuleBuilder`",
    );
}

#[test]
fn modules_that_cannot_be_left_out_may_only_fall() {
    hold(
        "modules no build can leave out",
        modules_not_removable().len(),
        MODULES_NOT_REMOVABLE,
        "make the dependency `optional` behind a feature of the module's name",
    );
}

#[test]
fn the_six_numbers() {
    // Not a guard: what `scripts/module-numbers` prints, with the lines behind it.
    let show = |name: &str, lines: Vec<String>| {
        println!("SIX {name}={}", lines.len());
        lines.iter().for_each(|l| println!("  {l}"));
    };
    println!(
        "SIX server_lines_naming_a_module={}",
        server_to_module_lines()
    );
    show("reads_of_another_module", reads_of_another_module());
    show("crates_tied_to_a_module", crates_tied_to_a_module());
    println!("SIX raw_queries_in_modules={}", module_queries(false));
    show("modules_not_removable", modules_not_removable());
}

#[test]
fn a_read_of_another_modules_table_is_seen_and_its_own_is_not() {
    let ids = ["crm".to_owned(), "shop".to_owned()];
    let see = |line: &str| other_modules_table(line, "shop", &ids);
    assert_eq!(see("SELECT 1 FROM crm_offer"), Some("crm".into()));
    assert_eq!(see("JOIN \"crm_offer\" o"), Some("crm".into()));
    assert_eq!(see("SELECT 1 FROM shop_order"), None);
    assert_eq!(see("DELETE FROM crm_offer"), None);
    assert_eq!(see("SELECT 1 FROM settings"), None);
}

#[test]
fn print_the_counts() {
    // Not a guard: `cargo test --test debt_guard print_the_counts -- --nocapture`
    // shows today's numbers when a baseline has to be set.
    println!(
        "SQLITE_ONLY={} SQLITE_TYPES={} CLOSED_LANG={} CLOSED_CUR={} MODULE_RAW_QUERIES={} SDK_NAMES={} MODULES_USING_CRM={} LANGUAGE_LINES={} WAYS_TO_REGISTER={} SERVER_TO_MODULE_LINES={}",
        module_sqlite_only_queries(false),
        module_sqlite_types(),
        closed_language_lines(),
        closed_currency_lines(),
        module_queries(false),
        sdk_names(),
        modules_using_crm(),
        language_lines_outside_the_kernel(),
        ways_to_register(),
        server_to_module_lines(),
    );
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

/// The bodies of the `impl Entity for` blocks in a source text.
fn entity_impls(code: &str) -> impl Iterator<Item = &str> {
    code.split("Entity for ")
        .skip(1)
        .map(|body| body.split("\n}\n").next().unwrap_or(body))
}

fn writes_both_creation_hooks(code: &str) -> bool {
    entity_impls(code).any(|body| body.contains("fn on_created(") && body.contains("fn created("))
}

fn writes_both_update_hooks(code: &str) -> bool {
    entity_impls(code).any(|body| body.contains("fn on_updated(") && body.contains("fn updated("))
}

/// The record types of a source text that write both deletion hooks.
fn both_deletion_hooks(code: &str) -> Vec<String> {
    entity_impls(code)
        .filter(|body| body.contains("fn on_deleted(") && body.contains("fn deleted("))
        .map(|body| body.split([' ', '{']).next().unwrap_or(body).to_owned())
        .collect()
}

/// The one type with both, until the CRM's offers are records: its offers need
/// the connection, the history of its stages goes through the kernel. F said yes
/// to it, and the founder that this test names it (1 January 2027). The list is
/// what the source says: a second type is red, and so is this one once it has
/// one hook again.
const BOTH_DELETION_HOOKS: [&str; 1] = ["crates/modules/crm/src/lib.rs Opportunity"];

#[test]
fn no_record_type_writes_both_deletion_hooks() {
    let wrong = "impl Entity for X {\n    async fn on_deleted() {}\n    async fn deleted() {}\n}\n";
    assert_eq!(both_deletion_hooks(wrong), ["X"], "the test must see this");
    let mut both = Vec::new();
    for file in all_sources() {
        let at = file
            .strip_prefix(root())
            .unwrap_or(&file)
            .display()
            .to_string();
        both.extend(
            both_deletion_hooks(&read(&file))
                .iter()
                .map(|t| format!("{at} {t}")),
        );
    }
    assert_eq!(both, BOTH_DELETION_HOOKS, "one hook per type");
}

fn declares_a_customer(code: &str) -> bool {
    entity_impls(code).any(|body| body.contains("const CUSTOMER"))
}

/// No record type of a module or of the server declares `CUSTOMER` yet: the
/// first one is a step of its own, which changes this test.
#[test]
fn no_real_record_type_declares_a_customer() {
    let one = "impl Entity for X {\n    const CUSTOMER: Option<Customer> = None;\n}\n";
    assert!(declares_a_customer(one), "the test must see this");
    let found: Vec<PathBuf> = crates_outside_the_kernel()
        .iter()
        .flat_map(|dir| src_files(dir))
        .filter(|file| declares_a_customer(&read(file)))
        .collect();
    assert!(found.is_empty(), "the first CUSTOMER type: {found:?}");
}

/// Every Rust source a record type may be written in.
fn all_sources() -> Vec<PathBuf> {
    let mut dirs = crates_outside_the_kernel();
    dirs.push(root().join("crates/core"));
    dirs.iter().flat_map(|dir| src_files(dir)).collect()
}

/// A type has `on_created` or `created`, never both: a running program has no
/// mark of which default a type replaced, so the source is read instead.
#[test]
fn no_record_type_writes_both_creation_hooks() {
    let wrong = "impl Entity for X {\n    async fn on_created() {}\n    async fn created() {}\n}\n";
    assert!(writes_both_creation_hooks(wrong), "the test must see this");
    let both: Vec<PathBuf> = all_sources()
        .into_iter()
        .filter(|file| writes_both_creation_hooks(&read(file)))
        .collect();
    assert!(both.is_empty(), "one hook per type: {both:?}");
}

#[test]
fn no_record_type_writes_both_update_hooks() {
    let wrong = "impl Entity for X {\n    async fn on_updated() {}\n    async fn updated() {}\n}\n";
    assert!(writes_both_update_hooks(wrong), "the test must see this");
    let both: Vec<PathBuf> = all_sources()
        .into_iter()
        .filter(|file| writes_both_update_hooks(&read(file)))
        .collect();
    assert!(both.is_empty(), "one hook per type: {both:?}");
}

/// Record types that still write `on_updated`; `updated` replaces it. This
/// number may only fall.
const OLD_UPDATE_HOOKS: usize = 8;

#[test]
fn types_on_the_old_update_hook_may_only_fall() {
    let found = all_sources()
        .iter()
        .map(|file| {
            entity_impls(&read(file))
                .filter(|body| body.contains("fn on_updated("))
                .count()
        })
        .sum::<usize>();
    assert_eq!(
        found, OLD_UPDATE_HOOKS,
        "types on `on_updated`: {found}, {OLD_UPDATE_HOOKS} listed. A new type writes \
         `updated`; when one moves, lower the number"
    );
}

/// Record types that still write `on_created`, which takes the connection.
/// It is on its way out for `created`: this number may only fall.
const OLD_CREATION_HOOKS: usize = 9;

#[test]
fn types_on_the_old_creation_hook_may_only_fall() {
    let found = all_sources()
        .iter()
        .map(|file| {
            entity_impls(&read(file))
                .filter(|body| body.contains("fn on_created("))
                .count()
        })
        .sum::<usize>();
    assert_eq!(
        found, OLD_CREATION_HOOKS,
        "types on `on_created`: {found}, {OLD_CREATION_HOOKS} listed. A new type writes \
         `created`; when one moves, lower the number"
    );
}

/// Every field a module gives another one by a named read, and who asks. A
/// new line is a decision of its owner: the field may be somebody's name or
/// number, and every asker may show it to its own readers.
const NAMED_READS: &str = "
appointments asks site.block
appointments.addressee to: mobile at
appointments.block days: date label free
appointments.block providers: id name title
appointments.block questions: label required
appointments.block services: id name
appointments.block slots: token label
appointments.block view: s p d fixed no_sms empty_note service price any with day any_provider question zone change_provider change_day earlier later
appointments.closures closures: id version from until scope calendar kind note
appointments.day bookings: id provider start_label end_label service service_id status name mobile tracking_code movable reminded reminder_stage reminder_why reminder_reason
appointments.day day: date_label provider_label
appointments.day moves: booking status
appointments.day providers: id name
appointments.hours providers: id name dated_rules
appointments.hours ranges: provider weekday start end
appointments.hours week: same extra_openings inactive_with_hours
appointments.seeded hours: any as_seeded providers
appointments.slots free: provider_label any_provider nothing_free
appointments.slots providers: id name title
appointments.slots services: id name duration_min
appointments.slots slots: start label
appointments.to_approve bookings: id start_at mobile body
appointments.unconfirmed day: bookings
appointments.upcoming ahead: waiting
appointments.upcoming bookings: id date day_label start_label service provider name status tracking_code updated_at
appointments.written_hours ranges: weekday start end
channels asks crm.contact
charges.expenses expenses: id category title amount_rial spent_on reverses reversed
charges.expenses sum: total_rial
charges.leases leases: id unit_label tenant_name rent_rial until ends_soon
charges.leases_ending leases: lease unit_label tenant_name until
charges.month month: month posted expected_rial received_rial owed_rial
charges.month owing: lease unit unit_label tenant_name has_phone owed_rial reminded_at
charges.unit_account account: balance_rial
charges.unit_account lines: id kind lease month amount_rial title paid_on tracking reverses reversed
charges.units units: id label
crm.addressee to: mobile at
crm.ask_again answer: why
crm.contact contact: contact_name
crm.offers_unanswered waiting: subject person input summary until
crm.sales_activity activity: demos_presented contacts replies reply_rate
crm.sales_activity days: day calls messages replies demos
crm.sales_activity weeks: week calls messages replies demos
crm.sales_numbers conversion: from to entered moved
crm.sales_numbers legacy: stage count
crm.sales_numbers lost_reasons: reason count
crm.sales_numbers numbers: since qualified conversations demos_prepared proposals negotiations paying unverified collected_rial goal lost open with_demo won won_value_rial
crm.sales_numbers sources: source deals paying
crm.sales_numbers stages: stage count
crm.sales_numbers weeks: week won
journeys asks licenses.catalogue
journeys asks licenses.finder
journeys asks licenses.one
kernel.members members: id created_at last_seen_at sessions
kernel.members page: total next
kernel.wallet ai_models: model prompt_per_1k_rial completion_per_1k_rial
kernel.wallet holds: id at amount_rial capability expires_at
kernel.wallet totals: capability spent_rial quantity uses
kernel.wallet units: capability unit rial_per_unit
kernel.wallet wallet: mode balance_rial held_rial available_rial prices_source ai_hold_rial min_charge_rial ai_markup_percent
kernel.wallet_features features: capability unit rial_per_unit
kernel.wallet_ledger entries: id at kind amount_rial capability provider unit quantity reference hold_id actor note ref
kernel.wallet_ledger page: next
leads.addressee to: mobile at
leads.new_since requests: id drafted unreadable
leads.one request: is_new
leads.unanswered waiting: subject person input summary until
licenses.catalogue catalogue: filled
licenses.finder licenses: id title issuer sector_name
licenses.finder page: q sector filtered total page pages prev_href next_href
licenses.finder sectors: slug name count
licenses.one items: kind seq label description amount
licenses.one licence: id title sector issuer source_url retrieved_at
mcp.keys keys: id label created_at expires_at last_used_at reach types unpublished api
pages.frame chrome: json
pages.frame phone: fold_menu action_bar bar_phone bar_book_href bar_call_label bar_book_label
pages.frame site: name tagline show_tagline logo_file favicon_file primary_color
pages.look header: stay
pages.look theme: json
public asks kernel.sitemap
public asks pages.frame
public asks pages.look
public asks seo.head
public asks seo.hidden
public asks site.addresses
public asks site.feed
public asks site.menu
public asks site.post_dates
seo.head address: path
seo.head page: title description image noindex canonical jsonld kind
seo.head site: name defaults logo phone address profiles seal_image seal_link
seo.head tags: name content
seo.hidden hidden: path
seo.hidden marked: count
shop.unpublished products: slug unpublished
studio asks kernel.packs
studio asks pages.look
work asks appointments.unconfirmed
work asks leads.new_since
work asks leads.one
";

/// The given fields that may be about a person, with who gets each.
/// - A booking: the patient's name beside the service, to whoever may read the
///   bookings (`booking:read`). Their mobile only on the board of one day, from
///   which the staff call them.
/// - Who works there (`providers`), as the site's own pages name them; and the
///   names of services.
/// - The month of a building says who owes, and the ending leases whose they
///   are, to whoever may read its ledger: the tenant's name, and whether there
///   is a number to remind, never the number.
/// - `crm.contact`: whom a conversation is with, asked by `channels`.
/// - `seo.head`: the business's own telephone and address, which the owner
///   wrote to be shown to search engines on every page. Its `tags` have the
///   name and content of a page's meta tag. No person.
/// - `licenses.finder`: the name of a sector of trades. No person.
/// - `appointments.closures`: whose day is closed, by the calendar's name, and
///   a note that is free text: a screen's only, to whoever may read the
///   overrides (`availability_override:read`). No module asks it (F,
///   2026-12-31).
/// - `kernel.wallet_ledger`: the free note of a money entry, to whoever may
///   read the wallet. `kernel.members` gives no name and no number.
const PERSONAL_FIELDS_GIVEN: [&str; 27] = [
    // `*.addressee`: whom a follow-up card would message, shown to the person
    // who approves it; the program alone asks, one row by its id.
    // The client's mobile, to the same program, kept as a hash.
    // The visitor's mobile, to the same program, kept as a hash.
    // public: on every page (the number only while the bar is on).
    // public: on every page.
    "appointments.addressee to: mobile at",
    "appointments.block providers: id name title",
    "appointments.block services: id name",
    "appointments.block view: s p d fixed no_sms empty_note service price any with day any_provider question zone change_provider change_day earlier later",
    "appointments.closures closures: id version from until scope calendar kind note",
    "appointments.day bookings: id provider start_label end_label service service_id status name mobile tracking_code movable reminded reminder_stage reminder_why reminder_reason",
    "appointments.day providers: id name",
    "appointments.hours providers: id name dated_rules",
    "appointments.slots providers: id name title",
    "appointments.slots services: id name duration_min",
    "appointments.to_approve bookings: id start_at mobile body",
    "appointments.upcoming bookings: id date day_label start_label service provider name status tracking_code updated_at",
    "charges.leases leases: id unit_label tenant_name rent_rial until ends_soon",
    "charges.leases_ending leases: lease unit_label tenant_name until",
    "charges.month owing: lease unit unit_label tenant_name has_phone owed_rial reminded_at",
    "crm.addressee to: mobile at",
    "crm.contact contact: contact_name",
    "crm.offers_unanswered waiting: subject person input summary until",
    "kernel.wallet_ledger entries: id at kind amount_rial capability provider unit quantity reference hold_id actor note ref",
    "leads.addressee to: mobile at",
    "leads.unanswered waiting: subject person input summary until",
    "licenses.finder licenses: id title issuer sector_name",
    "licenses.finder sectors: slug name count",
    "pages.frame phone: fold_menu action_bar bar_phone bar_book_href bar_call_label bar_book_label",
    "pages.frame site: name tagline show_tagline logo_file favicon_file primary_color",
    "seo.head site: name defaults logo phone address profiles seal_image seal_link",
    "seo.head tags: name content",
];

const PERSONAL: [&str; 14] = [
    "name",
    "tenant",
    "phone",
    "mobile",
    "email",
    "contact",
    "address",
    "message",
    "note",
    "national_id",
    "bale_id",
    "card",
    "customer",
    "person",
];

fn quoted(s: &str) -> Vec<String> {
    s.split('"').skip(1).step_by(2).map(str::to_owned).collect()
}

/// The fields of `struct {name}`, which stands in the file of its read. Each is
/// given under its own name and always: a field that is renamed, laid flat (its
/// own fields would leave unseen), skipped or named `r#..` is refused.
fn fields_of(code: &str, name: &str) -> Vec<String> {
    let start = format!("struct {name} {{");
    let (before, body) = code
        .split_once(&start)
        .unwrap_or_else(|| panic!("struct {name} is not in the file of its read"));
    let body = body.split("\n}").next().unwrap();
    let above = before.rsplit("\n\n").next().unwrap();
    for word in ["rename", "flatten", "skip", "r#"] {
        let found = above.contains(word) || body.contains(word);
        assert!(
            !found,
            "struct {name}: `{word}` hides a field from NAMED_READS"
        );
    }
    let named = |l: &str| {
        let l = l.trim().trim_start_matches("pub ");
        let field = l.split_once(':')?.0;
        let word = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        (!field.is_empty() && field.chars().all(word)).then(|| field.to_owned())
    };
    body.lines().filter_map(named).collect()
}

#[test]
fn a_shown_struct_hides_no_field_from_the_list() {
    let of = |above: &str, field: &str| {
        let code = format!("fn a() {{}}\n\n{above}\nstruct There {{\n{field}\n    b: u8,\n}}\n");
        std::panic::catch_unwind(move || fields_of(&code, "There")).ok()
    };
    let derive = "#[derive(Serialize)]";
    let two = Some(vec!["a".to_owned(), "b".to_owned()]);
    assert_eq!(of(derive, "    pub a: String,"), two);
    for field in [
        "    #[serde(rename = \"phone\")]\n    a: String,",
        "    #[serde(flatten)]\n    a: Person,",
        "    #[serde(skip_serializing_if = \"Option::is_none\")]\n    a: Option<u8>,",
        "    r#type: String,",
    ] {
        assert_eq!(of(derive, field), None, "{field}");
    }
    let all = "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]";
    assert_eq!(of(all, "    a: String,"), None);
}

/// The reads declared in `code`, as lines of [`NAMED_READS`].
fn reads_in(code: &str, fields: &dyn Fn(&str) -> Vec<String>, out: &mut Vec<String>) {
    for one in code.split("NamedRead::new(").skip(1) {
        let name = &quoted(one)[0];
        let one = one.split(".load(").next().unwrap();
        let one = one.split(".screen(").next().unwrap();
        let parts = one.split(".value(").flat_map(|p| p.split(".rows(")).skip(1);
        for part in parts {
            let gives = part
                .split(".gives(")
                .nth(1)
                .and_then(|g| g.split(')').next());
            let typed = part.split(".of::<").nth(1);
            let gives = match typed.and_then(|t| t.split('>').next()) {
                Some(of) => fields(of),
                None => quoted(gives.unwrap_or_default()),
            };
            let key = &quoted(part)[0];
            out.push(format!("{name} {key}: {}", gives.join(" ")));
        }
    }
}

/// The named reads and `asks` lines of every module and of the kernel, as
/// [`NAMED_READS`].
fn named_reads() -> Vec<String> {
    let mut out = Vec::new();
    for dir in held_dirs() {
        if !dir.join("module.toml").is_file() {
            continue;
        }
        let manifest = read(&dir.join("module.toml"));
        for name in manifest
            .split("\nasks = [")
            .skip(1)
            .flat_map(|a| quoted(a.split(']').next().unwrap()))
        {
            out.push(format!("{} asks {name}", module_id(&dir)));
        }
        for file in src_files(&dir) {
            let code = lex(&read(&file), true);
            reads_in(&code, &|of| fields_of(&code, of), &mut out);
        }
    }
    // The kernel's own, whose types may stand in other files of it.
    let core = root().join("crates/core");
    let files: Vec<String> = src_files(&core)
        .iter()
        .map(|f| lex(&read(f), true))
        .collect();
    let code = lex(&read(&core.join("src/kernel_reads.rs")), true);
    let of = |name: &str| {
        let at = format!("struct {name} {{");
        let mut found = files.iter().filter(|f| f.contains(&at));
        let file = found.next().unwrap_or_else(|| panic!("no struct {name}"));
        assert!(found.next().is_none(), "two structs {name}");
        // A field served under another name is listed under both: the list
        // hides neither. Anything else that hides a field is still refused.
        let start = file.find(&at).expect("found above");
        let body = file[start..].split("\n}").next().unwrap();
        let other = "#[serde(rename = \"";
        let served = body.lines().filter_map(|l| {
            let name = l.trim().strip_prefix(other)?;
            name.strip_suffix("\")]")
        });
        let served: Vec<String> = served.map(str::to_owned).collect();
        let renaming = |l: &str| {
            let l = l.trim();
            l.starts_with(other) || l.starts_with("#[sqlx(rename = \"")
        };
        let plain: Vec<&str> = file.lines().filter(|l| !renaming(l)).collect();
        let mut fields = fields_of(&plain.join("\n"), name);
        fields.extend(served);
        fields
    };
    reads_in(&code, &of, &mut out);
    out.sort();
    out
}

#[test]
fn every_named_read_is_listed_with_its_fields_and_askers() {
    let found = named_reads();
    let listed: Vec<&str> = NAMED_READS.trim().lines().collect();
    assert_eq!(
        found, listed,
        "what one module gives another has changed: write it in NAMED_READS"
    );
    let personal: Vec<&String> = found
        .iter()
        .filter(|l| !l.contains(" asks ") && l.split([' ', '_']).any(|w| PERSONAL.contains(&w)))
        .collect();
    assert_eq!(
        personal, PERSONAL_FIELDS_GIVEN,
        "a field about a person leaves its module"
    );
}

/// Every side table whose writes need no event, as `table: why`. A new line
/// means somebody has seen it: a write there leaves no trace in the log, so
/// no record's table and no money's table may stand here.
const UNLOGGED_TABLES: &str = "
fleet_host_report: what a poller saw, every minute
fleet_site_day: usage counted from each report
mcp_api_idempotency: The proposal itself has its own event.
mcp_api_request: The proposal itself has its own event.
mcp_key_used: The last use: once an hour a key; what the key does has its own events.
";

#[test]
fn every_unlogged_table_is_listed_with_its_reason() {
    let mut found = Vec::new();
    // The method itself is declared there; everywhere else a call is a table.
    let own = |f: &PathBuf| f.ends_with("core/src/side_declaration.rs");
    for file in all_source_files().iter().filter(|f| !own(f)) {
        let code = lex(&read(file), true);
        for (at, _) in code.match_indices("unlogged(") {
            // A name that only ends in it is another function.
            if code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let table = code[..at].rsplit("SideTable::new(").next().unwrap();
            let table = table.split(')').next().unwrap().trim_matches('"');
            let why = quoted(&code[at..]).first().cloned().unwrap_or_default();
            found.push(format!("{table}: {why}"));
        }
    }
    found.sort();
    let listed: Vec<&str> = UNLOGGED_TABLES.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(found, listed, "write the table in UNLOGGED_TABLES");
}
