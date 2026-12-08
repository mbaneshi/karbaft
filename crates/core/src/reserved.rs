//! Reserved table names (H0-16): the one place that says which SQLite table
//! names a migration may not create. A module's tables live under its own
//! `<module>_` prefix (ADR 0022); the kernel keeps `visit_*` and
//! `pageview_*` for analytics (spec ruling 8); SQLite and sqlx own the rest.
//! `tests/reserved_tables.rs` runs every migration through [`check_table`].

/// Prefixes no migration may create a table under, unless the exact table is
/// listed in [`CORE_OWNED`] / [`CORE_OWNED_PREFIXES`].
pub const RESERVED_PREFIXES: &[&str] = &[
    // Analytics, kernel-owned (Bazdid, ruling 8).
    "visit_",
    "pageview_",
    // SQLite internals and the migration ledger.
    "sqlite_",
    "_sqlx",
    // Module-qualified namespaces (ADR 0022): a module's own tables, created
    // by its entity types, never by a kernel migration.
    "faq_",
    "leads_",
];

/// Tables the kernel itself creates under a reserved prefix.
pub const CORE_OWNED: &[&str] = &["pageview_daily", "visit_daily", "visit_session"];

/// Prefix families the kernel itself creates under a reserved prefix.
pub const CORE_OWNED_PREFIXES: &[&str] = &["visit_daily_"];

/// `Err` with a message naming the table, the prefix and the fix when a
/// migration may not create `name`.
pub fn check_table(name: &str) -> Result<(), String> {
    let lower = name.to_ascii_lowercase();
    if CORE_OWNED.contains(&lower.as_str())
        || CORE_OWNED_PREFIXES.iter().any(|p| lower.starts_with(p))
    {
        return Ok(());
    }
    match RESERVED_PREFIXES.iter().find(|p| lower.starts_with(**p)) {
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
        assert!(check_table("Leads_note").is_err());
        assert!(check_table("sqlite_foo").is_err());
        assert!(check_table("_sqlx_x").is_err());
    }
}
