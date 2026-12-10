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
