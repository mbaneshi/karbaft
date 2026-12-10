//! Reserved table names (H0-16): the one place that says which SQLite table
//! names a migration may not create. A module's tables live under its own
//! `<module>_` prefix (ADR 0022): those prefixes come from the module list
//! ([`crate::module::table_prefixes`]), never from a list here, so the core
//! names no module. The kernel keeps `visit_*` and `pageview_*` for
//! analytics (spec ruling 8); SQLite and sqlx own the rest.
//! `tests/reserved_tables.rs` runs every migration through [`check_table`];
//! the server's `reserved_module_prefixes` test adds the compiled modules'
//! prefixes through [`check_table_with`].

/// Prefixes no migration may create a table under, unless the exact table is
/// listed in [`CORE_OWNED`] / [`CORE_OWNED_PREFIXES`].
pub const RESERVED_PREFIXES: &[&str] = &[
    // Analytics, kernel-owned (Bazdid, ruling 8).
    "visit_",
    "pageview_",
    // SQLite internals and the migration ledger.
    "sqlite_",
    "_sqlx",
];

/// Tables the kernel itself creates under a reserved prefix.
pub const CORE_OWNED: &[&str] = &["pageview_daily", "visit_daily", "visit_session"];

/// Prefix families the kernel itself creates under a reserved prefix.
pub const CORE_OWNED_PREFIXES: &[&str] = &["visit_daily_"];

/// `Err` with a message naming the table, the prefix and the fix when a
/// migration may not create `name` (kernel prefixes only).
pub fn check_table(name: &str) -> Result<(), String> {
    check_table_with(name, &[])
}

/// Like [`check_table`], also refusing the given module prefixes (`<id>_`,
/// from [`crate::module::table_prefixes`]): a module's namespace belongs to
/// its entity types, never to a kernel migration.
pub fn check_table_with(name: &str, module_prefixes: &[String]) -> Result<(), String> {
    let lower = name.to_ascii_lowercase();
    if CORE_OWNED.contains(&lower.as_str())
        || CORE_OWNED_PREFIXES.iter().any(|p| lower.starts_with(p))
    {
        return Ok(());
    }
    let found = RESERVED_PREFIXES
        .iter()
        .copied()
        .chain(module_prefixes.iter().map(String::as_str))
        .find(|p| lower.starts_with(*p));
    match found {
        Some(p) => Err(format!(
            "table `{name}` uses the reserved prefix `{p}`: rename it, or, if the kernel owns it, \
             add it to CORE_OWNED in crates/core/src/reserved.rs (and say why in the PR)"
        )),
        None => Ok(()),
    }
}

/// The table names a migration's SQL creates (`CREATE [VIRTUAL] TABLE`, or
/// the target of `ALTER TABLE .. RENAME TO`). A scan, not a parser: comments
/// are skipped and quoting is stripped.
pub fn tables_created_by(sql: &str) -> Vec<String> {
    let mut clean = String::with_capacity(sql.len());
    for line in sql.lines() {
        clean.push_str(line.split("--").next().unwrap_or(""));
        clean.push(' ');
    }
    let tokens: Vec<String> = clean
        .replace(['(', ';', ','], " ")
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c| matches!(c, '"' | '`' | '[' | ']' | '\''))
                .to_owned()
        })
        .collect();
    let lower: Vec<String> = tokens.iter().map(|t| t.to_ascii_lowercase()).collect();
    let mut out = Vec::new();
    for i in 0..lower.len() {
        if lower[i] == "table" {
            let mut j = i + 1;
            if lower.get(j).map(String::as_str) == Some("if")
                && lower.get(j + 1).map(String::as_str) == Some("not")
                && lower.get(j + 2).map(String::as_str) == Some("exists")
            {
                j += 3;
            }
            let created = matches!(
                (
                    i.checked_sub(1).map(|k| lower[k].as_str()),
                    i.checked_sub(2).map(|k| lower[k].as_str())
                ),
                (Some("create"), _) | (Some("temp" | "temporary" | "virtual"), Some("create"))
            );
            if created && let Some(n) = tokens.get(j) {
                out.push(n.clone());
            }
        }
        if lower[i] == "rename"
            && lower.get(i + 1).map(String::as_str) == Some("to")
            && let Some(n) = tokens.get(i + 2)
        {
            out.push(n.clone());
        }
    }
    out
}

/// Tokens of an SQL script, lowercased: comments dropped, string literals
/// dropped (`'...'`), quoted identifiers unquoted; `(`, `)`, `,` and `;`
/// separate tokens and are kept as tokens themselves.
fn sql_tokens(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0;
    let flush = |cur: &mut String, out: &mut Vec<String>| {
        if !cur.is_empty() {
            out.push(cur.to_ascii_lowercase());
            cur.clear();
        }
    };
    while i < chars.len() {
        let c = chars[i];
        match c {
            '-' if chars.get(i + 1) == Some(&'-') => {
                flush(&mut cur, &mut out);
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                flush(&mut cur, &mut out);
                i += 2;
                while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                    i += 1;
                }
                i += 1;
            }
            '\'' => {
                flush(&mut cur, &mut out);
                i += 1;
                while i < chars.len() {
                    if chars[i] == '\'' {
                        if chars.get(i + 1) == Some(&'\'') {
                            i += 1;
                        } else {
                            break;
                        }
                    }
                    i += 1;
                }
                out.push("'".to_owned());
            }
            '"' | '`' | '[' => {
                let close = if c == '[' { ']' } else { c };
                i += 1;
                while i < chars.len() && chars[i] != close {
                    cur.push(chars[i]);
                    i += 1;
                }
            }
            '(' | ')' | ',' | ';' => {
                flush(&mut cur, &mut out);
                out.push(c.to_string());
            }
            c if c.is_whitespace() => flush(&mut cur, &mut out),
            c => cur.push(c),
        }
        i += 1;
    }
    flush(&mut cur, &mut out);
    out
}

/// Checks a module's setup DDL (`ModuleBuilder::setup`), which runs at every
/// boot: every object it creates (table, virtual table, index, trigger,
/// view) is named `<module>_...` and created `IF NOT EXISTS`; every index
/// and trigger is on a `<module>_` table; every table it writes, drops or
/// alters (also inside trigger bodies) is the module's own; and no
/// `ATTACH`, `DETACH`, `PRAGMA` or `VACUUM`. A scan, not a parser: what it
/// cannot classify it refuses.
pub fn check_module_ddl(module: &str, sql: &str) -> Result<(), String> {
    let prefix = format!("{module}_");
    let own = |name: &str, what: &str| -> Result<(), String> {
        if name.contains('.') || !name.starts_with(&prefix) || name.len() == prefix.len() {
            Err(format!(
                "module {module} setup: {what} `{name}` must be named `{prefix}...` (no schema prefix)"
            ))
        } else {
            Ok(())
        }
    };
    let t = sql_tokens(sql);
    let at = |i: usize| t.get(i).map(String::as_str).unwrap_or("");
    for i in 0..t.len() {
        match at(i) {
            "attach" | "detach" | "pragma" | "vacuum" => {
                return Err(format!("module {module} setup: `{}` is not allowed", at(i)));
            }
            "create" => {
                let mut j = i + 1;
                while matches!(at(j), "temp" | "temporary" | "unique" | "virtual") {
                    j += 1;
                }
                let kind = at(j).to_owned();
                if !matches!(kind.as_str(), "table" | "index" | "trigger" | "view") {
                    return Err(format!(
                        "module {module} setup: cannot create `{kind}`; only tables, virtual tables, indexes, triggers and views"
                    ));
                }
                j += 1;
                if !(at(j) == "if" && at(j + 1) == "not" && at(j + 2) == "exists") {
                    return Err(format!(
                        "module {module} setup: `CREATE {} {}` must say IF NOT EXISTS (setup runs at every boot)",
                        kind.to_uppercase(),
                        at(j)
                    ));
                }
                j += 3;
                own(at(j), &kind)?;
                if kind == "index" || kind == "trigger" {
                    let on = (j + 1..t.len()).find(|&k| at(k) == "on").ok_or_else(|| {
                        format!("module {module} setup: {kind} `{}` has no ON table", at(j))
                    })?;
                    own(at(on + 1), &format!("the table of {kind} `{}`", at(j)))?;
                }
            }
            "into"
                if matches!(at(i.wrapping_sub(1)), "insert" | "replace")
                    || (i >= 3 && at(i - 3) == "insert" && at(i - 2) == "or") =>
            {
                own(at(i + 1), "written table")?;
            }
            "from" if at(i.wrapping_sub(1)) == "delete" => own(at(i + 1), "written table")?,
            "update" => {
                let mut j = i + 1;
                if at(j) == "or" {
                    j += 2;
                }
                if !matches!(at(j), "on" | "of" | "set") {
                    own(at(j), "written table")?;
                }
            }
            "drop" => {
                let mut j = i + 2;
                if at(j) == "if" && at(j + 1) == "exists" {
                    j += 2;
                }
                own(at(j), "dropped object")?;
            }
            "alter" if at(i + 1) == "table" => own(at(i + 2), "altered table")?,
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanner_finds_creates_and_renames() {
        let sql = "-- CREATE TABLE ignored (x)\nCREATE TABLE IF NOT EXISTS \"a_b\" (id INT);\n\
                   create virtual table fts using fts5(x);\nALTER TABLE a RENAME TO c;\n\
                   CREATE INDEX i ON a (x);";
        assert_eq!(tables_created_by(sql), ["a_b", "fts", "c"]);
    }

    #[test]
    fn module_ddl_is_kept_in_the_module_namespace() {
        let ok = "-- search index
            CREATE VIRTUAL TABLE IF NOT EXISTS kn_fts USING fts5(title, body, content='kn_doc');
            CREATE TABLE IF NOT EXISTS kn_tally (id TEXT PRIMARY KEY, n INTEGER);
            CREATE UNIQUE INDEX IF NOT EXISTS kn_tally_n ON kn_tally (n);
            CREATE TRIGGER IF NOT EXISTS kn_doc_ai AFTER INSERT ON kn_doc BEGIN
              INSERT INTO kn_fts(rowid, title) VALUES (new.rowid, json_extract(new.data, '$.title'));
              INSERT INTO kn_tally (id, n) VALUES ('docs', 1)
                ON CONFLICT(id) DO UPDATE SET n = n + 1;
            END;
            CREATE TRIGGER IF NOT EXISTS kn_doc_au AFTER UPDATE OF data ON kn_doc BEGIN
              INSERT INTO kn_fts(kn_fts, rowid, title) VALUES ('delete', old.rowid, 'x');
              UPDATE kn_tally SET n = n WHERE id = 'docs';
              DELETE FROM kn_tally WHERE id = 'none';
            END;";
        assert_eq!(check_module_ddl("kn", ok), Ok(()));
        for (bad, needle) in [
            ("CREATE TABLE IF NOT EXISTS notes (x)", "notes"),
            ("CREATE TABLE kn_x (x)", "IF NOT EXISTS"),
            (
                "CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(x)",
                "fts",
            ),
            ("CREATE INDEX IF NOT EXISTS kn_i ON users (x)", "users"),
            (
                "CREATE TRIGGER IF NOT EXISTS kn_t AFTER INSERT ON event_log BEGIN SELECT 1; END",
                "event_log",
            ),
            (
                "CREATE TRIGGER IF NOT EXISTS kn_t AFTER INSERT ON kn_a BEGIN DELETE FROM users; END",
                "users",
            ),
            (
                "CREATE TRIGGER IF NOT EXISTS kn_t AFTER INSERT ON kn_a BEGIN UPDATE wallet SET x = 1; END",
                "wallet",
            ),
            ("INSERT OR IGNORE INTO settings VALUES (1)", "settings"),
            ("DROP TABLE IF EXISTS site_page", "site_page"),
            ("ALTER TABLE users ADD COLUMN x", "users"),
            ("PRAGMA foreign_keys = OFF", "pragma"),
            ("CREATE TABLE IF NOT EXISTS main.kn_x (x)", "main.kn_x"),
        ] {
            let e = check_module_ddl("kn", bad).unwrap_err();
            assert!(e.contains(needle), "{bad}: {e}");
        }
    }

    #[test]
    fn reserved_names_are_refused_with_a_message() {
        assert!(check_table("site_page").is_ok());
        assert!(check_table("pageview_daily").is_ok());
        assert!(check_table("visit_daily_paths").is_ok());
        let e = check_table("visit_events").unwrap_err();
        assert!(e.contains("visit_") && e.contains("visit_events"), "{e}");
        assert!(
            check_table("leads_note").is_ok(),
            "the core names no module"
        );
        let modules = ["leads_".to_owned()];
        assert!(check_table_with("Leads_note", &modules).is_err());
        assert!(check_table_with("lead_note", &modules).is_ok());
        assert!(check_table("sqlite_foo").is_err());
        assert!(check_table("_sqlx_x").is_err());
    }
}
