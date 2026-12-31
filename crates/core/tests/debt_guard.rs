//! Rules of the source that are either ZERO or a CLOSED LIST of names. They are
//! read with a lexer, not with grep: comments, test code (`#[cfg(test)]`,
//! `tests/` folders, `tests.rs`) and, where it matters, the inside of strings
//! are left out.
//!
//! A closed list fails on a name that is not on it, and on a name that is on it
//! and gone. A new name is a decision for the kernel's owner.
//!
//! No number that only goes up and down is held here: `scripts/count-now`
//! prints them for any commit (`print_the_counts` below).

#[path = "support/code_only.rs"]
mod code_only;
#[path = "support/shared_programs.rs"]
mod programs;

use code_only::code_only as lex;
use programs::shared_programs;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// --- the zeros and the closed lists ------------------------------------------

/// Lines of a module's production code that build an `Actor`, call one of its
/// makers or write one of its fields: who acts comes from the kernel.
const ACTOR_LINES_IN_MODULES: usize = 0;
/// Lines in a module's source whose SQL reads (`FROM`, `JOIN`) a table of
/// another module. A table belongs to the module whose id starts its name.
/// A lower bound: a table name put together at run time is not seen here.
/// Writes are not counted here: `table_writers.rs` is the one definition of
/// who writes a table.
const READS_OF_ANOTHER_MODULE: usize = 0;
/// Lines outside the kernel that make a system actor other than through
/// `Actor::job`. A system actor is what a command for the site's jobs
/// accepts, so the kernel's constructors are the one way to make one.
const SYSTEM_ACTORS_MADE_OUTSIDE_THE_KERNEL: usize = 0;
/// Names `core::sdk` exports. Each is a promise to every module.
const SDK_NAMES: &[&str] = &[
    "Accepts",
    "Actor",
    "ActorKind",
    "Address",
    "AgentRefused",
    "Answer",
    "AppMount",
    "Audit",
    "Autonomy",
    "Bind",
    "BlockAct",
    "BlockData",
    "BlockDef",
    "BlockRead",
    "Call",
    "Caller",
    "Catalogue",
    "Column",
    "Command",
    "CommandError",
    "Country",
    "Ctx",
    "Currency",
    "Customer",
    "Db",
    "Entity",
    "FieldErrors",
    "Find",
    "InboxItem",
    "InboxSource",
    "JobDecl",
    "KeyHolder",
    "Lane",
    "Lang",
    "Layout",
    "Method",
    "Missing",
    "Module",
    "ModuleBlock",
    "ModuleBuilder",
    "Money",
    "NamedRead",
    "Offered",
    "Once",
    "OwnerStep",
    "PHONE",
    "PageError",
    "PageFuture",
    "PageInput",
    "Progress",
    "Provenance",
    "PublicPage",
    "PublicRule",
    "Read",
    "Readiness",
    "RecordHook",
    "Records",
    "Refuse",
    "Request",
    "Secret",
    "SettingsGroup",
    "SideTable",
    "Site",
    "SitemapEntry",
    "SitemapFuture",
    "Slot",
    "SourceDecl",
    "SourceQuery",
    "SqliteConnection",
    "Stage",
    "Submitted",
    "SubscriptionDecl",
    "Takes",
    "Tx",
    "Value",
    "Variant",
    "WaitingCount",
    "WaitingCounts",
    "Waits",
    "Who",
    "Why",
    "anyhow",
    "async_trait",
    "at",
    "base_lang_in",
    "bind_errors",
    "binding_of",
    "cancel_key",
    "country_in",
    "currency_in",
    "display_money",
    "enqueue",
    "install",
    "jalali",
    "json",
    "local_mobile",
    "mobile_in",
    "mod catalogue",
    "mod notify",
    "mod outbox",
    "mod source",
    "normalize_ir_mobile",
    "not_gone_out",
    "owner",
    "owner_via",
    "parse_major",
    "portuguese",
    "progress",
    "read",
    "source",
    "sqlx",
    "testkit",
    "to_db",
    "toman",
    "toman_number",
    "zone_in",
];
/// Ways to register something in `ModuleBuilder`. Closed by the founder.
const WAYS_TO_REGISTER: &[&str] = &[
    "address",
    "app_mount",
    "block",
    "command",
    "command_with",
    "entity",
    "job",
    "limit",
    "named_read",
    "on",
    "readiness",
    "sends_once",
    "settings",
    "setup",
    "sitemap",
    "source",
    "store_commands",
    "templates",
    "waiting",
    "wording",
];
/// Crates that name a module's crate as a dependency, except the one whose job
/// that is (`modules/all`) and test-only dependencies.
const CRATES_TIED_TO_A_MODULE: &[&str] = &[
    "appointments -> crm",
    "channels -> crm",
    "leads -> crm",
    "server -> appointments",
    "server -> channels",
    "server -> crm",
    "server -> fleet",
    "server -> shop",
    "server -> studio",
];
/// Module crates no build can leave out.
const MODULES_NOT_REMOVABLE: &[&str] = &["blocks", "crm", "faq", "fleet", "knowledge"];
/// The engine's SQL belongs in `crates/engine/src/store`. These files had some
/// beside it on the day the rule became a list; no other file may.
const ENGINE_SQL_BESIDE_STORE: &[&str] = &[
    "src/approval.rs",
    "src/assistant/progress.rs",
    "src/assistant/replay.rs",
    "src/assistant/turn.rs",
    "src/budget.rs",
    "src/config.rs",
    "src/control.rs",
    "src/credit.rs",
    "src/journal.rs",
    "src/park.rs",
    "src/retention.rs",
    "src/run.rs",
    "src/schema.rs",
    "src/workflow.rs",
];
const FILES_TABLES: [&str; 4] = [
    "storage_object",
    "storage_quota",
    "storage_share",
    "storage_variant",
];
/// Who else asks those tables; all of them only read. The kernel's own stays:
/// the sweep of empty accounts must know who has files. The server's three
/// become functions of `karb-files` with its addresses.
const ASKS_THE_FILES_TABLES: [&str; 4] = [
    "crates/core/src/end_user.rs",
    "crates/server/src/api/storage.rs",
    "crates/server/src/end_users.rs",
    "crates/server/src/storage.rs",
];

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
fn held_dirs() -> Vec<PathBuf> {
    let mut dirs = module_dirs();
    dirs.extend(shared_programs(&root()));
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
    let counted_apart = root().join("crates/files/src/store");
    for dir in crates_outside_the_kernel() {
        for file in src_files(&dir) {
            if file.starts_with(&counted_apart) {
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

fn sdk_names() -> Vec<String> {
    let code = lex(&read(&root().join("crates/core/src/sdk.rs")), false);
    let mut names = Vec::new();
    for keyword in ["pub use ", "pub mod "] {
        for (at, _) in code.match_indices(keyword) {
            let after = &code[at + keyword.len()..];
            let end = after.find([';', '{']).unwrap_or(after.len());
            if keyword == "pub mod " {
                names.push(format!("mod {}", after[..end].trim()));
                continue;
            }
            let tree = &after[..after.find(';').unwrap()];
            let inner = tree.split_once('{').map_or(tree, |(_, rest)| rest);
            for part in inner.split([',', '{', '}']) {
                let part = part.trim();
                let part = part.rsplit(" as ").next().unwrap();
                let name = part.rsplit("::").next().unwrap().trim();
                if !name.is_empty() {
                    names.push(name.to_owned());
                }
            }
        }
    }
    names.sort();
    names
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

fn ways_to_register() -> Vec<String> {
    let code = lex(&read(&root().join("crates/core/src/module/mod.rs")), false);
    let at = code
        .find("impl ModuleBuilder {")
        .expect("impl ModuleBuilder");
    let body = &code[at + "impl ModuleBuilder {".len()..];
    let (mut depth, mut names) = (1, Vec::new());
    for (i, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth == 1 && body[i..].starts_with("pub fn ") => {
                let rest = &body[i + "pub fn ".len()..];
                let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'));
                names.push(rest[..end.unwrap_or(rest.len())].to_owned());
            }
            _ => {}
        }
    }
    names.sort();
    names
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

/// A closed list: every name found is listed and every listed name is found.
fn closed(what: &str, found: &[String], listed: &[&str], instead: &str) {
    let found: BTreeSet<&str> = found.iter().map(String::as_str).collect();
    let listed: BTreeSet<&str> = listed.iter().copied().collect();
    let new: Vec<&&str> = found.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "{what}: {new:?} is not on the closed list in crates/core/tests/debt_guard.rs. Instead: {instead}"
    );
    let gone: Vec<&&str> = listed.difference(&found).collect();
    assert!(
        gone.is_empty(),
        "{what}: {gone:?} is gone: take it off the list in crates/core/tests/debt_guard.rs"
    );
}

fn hold(what: &str, now: usize, listed: usize, instead: &str) {
    assert!(
        now <= listed,
        "{what}: {now}, {listed} allowed. Instead: {instead}"
    );
}

#[test]
fn the_engine_s_queries_stand_in_one_folder() {
    closed(
        "files of the engine with SQL beside src/store",
        &engine_files_with_sql_beside_store(),
        ENGINE_SQL_BESIDE_STORE,
        "put the query in crates/engine/src/store, in the file of its table",
    );
}

fn engine_files_with_sql_beside_store() -> Vec<String> {
    let dir = root().join("crates/engine");
    let store = dir.join("src/store");
    src_files(&dir)
        .into_iter()
        .filter(|f| !f.starts_with(&store) && lex(&read(f), false).contains("sqlx::query"))
        .map(|f| f.strip_prefix(&dir).unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_visitor_numbers_queries_stand_in_one_folder() {
    let (_, beside) = queries_of("visits");
    assert_eq!(
        beside, 0,
        "a query of crates/visits stands beside src/store"
    );
}

#[test]
fn the_files_service_writes_its_own_tables_from_one_folder() {
    let mut unexplained = Vec::new();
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
            if lines > 0 && !item.contains("/// Why here: ") {
                unexplained.push(item.to_owned());
            }
            for name in written_or_read(&lex(item, true)) {
                assert!(FILES_TABLES.contains(&name), "not its own table: {name}");
            }
        }
    }
    assert!(unexplained.is_empty(), "no `Why here:` {unexplained:?}");
}

#[test]
fn who_else_asks_the_files_tables_is_listed() {
    let mut found = Vec::new();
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
                found.push(name.to_string_lossy().into_owned());
            }
        }
    }
    closed(
        "who else asks the files tables",
        &found,
        &ASKS_THE_FILES_TABLES,
        "ask karb-files instead",
    );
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
fn the_sdk_is_a_closed_list() {
    closed(
        "names core::sdk exports",
        &sdk_names(),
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
fn the_ways_to_register_are_a_closed_list() {
    closed(
        "ways to register in ModuleBuilder",
        &ways_to_register(),
        WAYS_TO_REGISTER,
        "declare it through a way that exists; a new way is a decision for the kernel's owner",
    );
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
fn crates_tied_to_a_module_are_a_closed_list() {
    closed(
        "crates that depend on a module's crate",
        &crates_tied_to_a_module(),
        CRATES_TIED_TO_A_MODULE,
        "let the module register what the other crate needs with `ModuleBuilder`",
    );
}

#[test]
fn modules_that_cannot_be_left_out_are_a_closed_list() {
    closed(
        "modules no build can leave out",
        &modules_not_removable(),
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

// --- printed, not held -------------------------------------------------------
//
// Each of these failed a build until 31 December 2026. They stay as tests, so a
// run's log carries the number and the merge gate's count of tests holds.

/// Written past the test harness's capture: a green test's output is not shown.
fn say(what: &str, n: usize) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{what}: {n}");
}

macro_rules! printed {
    ($($name:ident: $what:literal = $n:expr;)*) => {$(
        #[test]
        fn $name() {
            say($what, $n);
        }
    )*};
}

printed! {
    raw_queries_in_modules_are_printed: "`sqlx::query` in modules' source" = module_queries(false);
    sql_writes_outside_the_kernel_are_printed: "SQL writes outside the kernel" = sql_writes_outside_the_kernel();
    sql_in_modules_folders_is_printed: "SQL texts in modules' `src/sql`" = sql_texts_in_the_folders();
    connections_taken_by_modules_are_printed: "connections taken in modules' source" = module_connections_taken();
    calls_that_take_a_connection_are_printed: "calls that take a connection" = module_calls_that_take_a_connection();
    modules_using_crm_are_printed: "modules that use crm" = modules_using_crm();
    languages_named_outside_the_kernel_are_printed: "language lines outside the kernel" = language_lines_outside_the_kernel();
    server_lines_naming_a_module_are_printed: "server lines that know a module" = server_to_module_lines();
    sqlite_only_sql_in_modules_is_printed: "SQLite-only lines in modules" = module_sqlite_only_queries(false);
    sqlite_types_in_modules_are_printed: "SQLite types in modules" = module_sqlite_types();
    closed_language_lists_are_printed: "closed language lines" = closed_language_lines();
    closed_currency_lists_are_printed: "closed currency lines" = closed_currency_lines();
    writes_of_the_files_store_are_printed: "writing lines in crates/files/src/store" = files_store_writes();
}

fn files_store_writes() -> usize {
    let mut n = 0;
    for file in src_files(&root().join("crates/files")) {
        if file.components().any(|part| part.as_os_str() == "store") {
            for item in read(&file).split("\n\n") {
                n += lines_with(&lex(item, true), writes);
            }
        }
    }
    n
}

#[test]
fn print_the_counts() {
    // Not a guard: what `scripts/count-now` reads.
    let (store, beside) = queries_of("engine");
    let (visits, _) = queries_of("visits");
    for (name, n) in [
        ("module_raw_queries", module_queries(false)),
        ("sql_texts_in_modules_folders", sql_texts_in_the_folders()),
        (
            "sqlite_only_lines_in_folders",
            module_sqlite_only_queries(true),
        ),
        ("engine_queries_in_store", store),
        ("engine_queries_beside_store", beside),
        ("visits_queries_in_store", visits),
        ("sql_writes_outside_kernel", sql_writes_outside_the_kernel()),
        ("module_connections_taken", module_connections_taken()),
        (
            "module_calls_that_take_a_connection",
            module_calls_that_take_a_connection(),
        ),
        ("sdk_names", sdk_names().len()),
        ("modules_using_crm", modules_using_crm()),
        (
            "language_lines_outside_kernel",
            language_lines_outside_the_kernel(),
        ),
        ("ways_to_register", ways_to_register().len()),
        ("server_lines_naming_a_module", server_to_module_lines()),
        ("crates_tied_to_a_module", crates_tied_to_a_module().len()),
        ("modules_not_removable", modules_not_removable().len()),
        (
            "module_sqlite_only_lines",
            module_sqlite_only_queries(false),
        ),
        ("module_sqlite_types", module_sqlite_types()),
        ("closed_language_lines", closed_language_lines()),
        ("closed_currency_lines", closed_currency_lines()),
        (
            "types_on_old_update_hook",
            types_that_write("fn on_updated(").len(),
        ),
        (
            "types_on_old_creation_hook",
            types_that_write("fn on_created(").len(),
        ),
        ("files_store_writes", files_store_writes()),
    ] {
        println!("COUNT {name}={n}");
    }
}

/// `<crate>/<Type>` of the record types that write `hook`.
fn types_that_write(hook: &str) -> Vec<String> {
    let root = root();
    let mut names = Vec::new();
    for file in all_sources() {
        let rel = file.strip_prefix(root.join("crates")).unwrap();
        let krate: Vec<_> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .take_while(|c| c != "src" && c != "tests")
            .collect();
        for body in entity_impls(&read(&file)).filter(|body| body.contains(hook)) {
            let name: String = body
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            names.push(format!("{}/{name}", krate.join("/")));
        }
    }
    names.sort();
    names
}

/// The old hooks hand a type the connection itself. A new type writes
/// `created` / `updated`; these lists only lose names.
const WRITES_ON_CREATED: &[&str] = &[
    "core/Composition",
    "modules/channels/Message",
    "modules/channels/Thread",
    "modules/charges/Lease",
    "modules/crm/Contact",
    "modules/crm/OfferReply",
    "modules/crm/Opportunity",
    "modules/crm/OutreachDraft",
    "modules/crm/OutreachSettings",
    "modules/fleet/Demo",
    "modules/knowledge/Source",
    "modules/shop/Order",
    "modules/shop/PaymentClaim",
    "modules/shop/Request",
];
const WRITES_ON_UPDATED: &[&str] = &[
    "core/Composition",
    "modules/channels/Message",
    "modules/channels/Thread",
    "modules/charges/Lease",
    "modules/charges/Unit",
    "modules/crm/Business",
    "modules/crm/Contact",
    "modules/crm/Opportunity",
    "modules/crm/OutreachDraft",
    "modules/crm/OutreachSettings",
    "modules/fleet/Demo",
    "modules/fleet/SiteRequest",
    "modules/knowledge/Source",
];

#[test]
fn the_old_creation_hook_has_a_closed_list() {
    closed(
        "record types that write on_created",
        &types_that_write("fn on_created("),
        WRITES_ON_CREATED,
        "write `created`: what it is handed cannot reach another module's table",
    );
}

#[test]
fn the_old_update_hook_has_a_closed_list() {
    closed(
        "record types that write on_updated",
        &types_that_write("fn on_updated("),
        WRITES_ON_UPDATED,
        "write `updated`: what it is handed cannot reach another module's table",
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

fn writes_both_deletion_hooks(code: &str) -> bool {
    entity_impls(code).any(|body| body.contains("fn on_deleted(") && body.contains("fn deleted("))
}

#[test]
fn no_record_type_writes_both_deletion_hooks() {
    let wrong = "impl Entity for X {\n    async fn on_deleted() {}\n    async fn deleted() {}\n}\n";
    assert!(writes_both_deletion_hooks(wrong), "the test must see this");
    let both: Vec<PathBuf> = all_sources()
        .into_iter()
        .filter(|file| writes_both_deletion_hooks(&read(file)))
        .collect();
    assert!(both.is_empty(), "one hook per type: {both:?}");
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

/// Every field a module gives another one by a named read, and who asks. A
/// new line is a decision of its owner: the field may be somebody's name or
/// number, and every asker may show it to its own readers.
const NAMED_READS: &str = "
appointments.day bookings: id provider start_label end_label service service_id status name mobile tracking_code movable reminded reminder_stage reminder_why reminder_reason
appointments.day day: date_label provider_label
appointments.day moves: booking status
appointments.day providers: id name
appointments.hours providers: id name dated_rules
appointments.hours ranges: provider weekday start end
appointments.hours week: same extra_openings inactive_with_hours
appointments.slots free: provider_label any_provider nothing_free
appointments.slots providers: id name title
appointments.slots services: id name duration_min
appointments.slots slots: start label
appointments.unconfirmed day: bookings
appointments.upcoming ahead: waiting
appointments.upcoming bookings: id date day_label start_label service provider name status tracking_code
channels asks crm.contact
charges.expenses expenses: id category title amount_rial spent_on reverses reversed
charges.expenses sum: total_rial
charges.leases_ending leases: lease unit_label tenant_name until
charges.month month: month posted expected_rial received_rial owed_rial
charges.month owing: lease unit unit_label tenant_name has_phone owed_rial reminded_at
charges.unit_account account: balance_rial
charges.unit_account lines: id kind lease month amount_rial title paid_on tracking reverses reversed
crm.contact contact: contact_name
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
leads.new_since requests: id drafted
leads.one request: is_new
licenses.catalogue catalogue: filled
licenses.finder licenses: id title issuer sector_name
licenses.finder page: q sector filtered total page pages prev_href next_href
licenses.finder sectors: slug name count
licenses.one items: kind seq label description amount
licenses.one licence: id title sector issuer source_url retrieved_at
pages.look header: stay
pages.look theme: json
public asks kernel.sitemap
public asks pages.look
public asks seo.head
public asks seo.hidden
public asks site.addresses
public asks site.feed
public asks site.post_dates
seo.head address: path
seo.head page: title description image noindex canonical jsonld kind
seo.head site: name defaults logo phone address profiles seal_image seal_link
seo.head tags: name content
seo.hidden hidden: path
seo.hidden marked: count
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
const PERSONAL_FIELDS_GIVEN: [&str; 13] = [
    "appointments.day bookings: id provider start_label end_label service service_id status name mobile tracking_code movable reminded reminder_stage reminder_why reminder_reason",
    "appointments.day providers: id name",
    "appointments.hours providers: id name dated_rules",
    "appointments.slots providers: id name title",
    "appointments.slots services: id name duration_min",
    "appointments.upcoming bookings: id date day_label start_label service provider name status tracking_code",
    "charges.leases_ending leases: lease unit_label tenant_name until",
    "charges.month owing: lease unit unit_label tenant_name has_phone owed_rial reminded_at",
    "crm.contact contact: contact_name",
    "licenses.finder licenses: id title issuer sector_name",
    "licenses.finder sectors: slug name count",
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

/// The named reads and `asks` lines of every module, as [`NAMED_READS`].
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
            for one in code.split("NamedRead::new(").skip(1) {
                let name = &quoted(one)[0];
                let one = one.split(".load(").next().unwrap();
                let parts = one.split(".value(").flat_map(|p| p.split(".rows(")).skip(1);
                for part in parts {
                    let gives = part
                        .split(".gives(")
                        .nth(1)
                        .and_then(|g| g.split(')').next());
                    let typed = part.split(".of::<").nth(1);
                    let gives = match typed.and_then(|t| t.split('>').next()) {
                        Some(of) => fields_of(&code, of),
                        None => quoted(gives.unwrap_or_default()),
                    };
                    let key = &quoted(part)[0];
                    out.push(format!("{name} {key}: {}", gives.join(" ")));
                }
            }
        }
    }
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
