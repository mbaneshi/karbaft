//! `docs/architecture/TABLES.md` names every table of a site: a table with no
//! line is red, and so is a line whose table is gone. It holds with all modules
//! built in, so it runs under `--all-features` alone.
#![cfg(all(
    feature = "aliases",
    feature = "appointments",
    feature = "cad",
    feature = "channels",
    feature = "charges",
    feature = "content",
    feature = "journeys",
    feature = "leads",
    feature = "licenses",
    feature = "mcp",
    feature = "redirects",
    feature = "seo",
    feature = "shop",
    feature = "studio",
    feature = "work"
))]

use karb_core::config::Config;
use karb_server::app::build_app;
use std::collections::BTreeSet;

/// The first cell of each row of the page's table.
fn listed() -> BTreeSet<String> {
    let page = include_str!("../../../docs/architecture/TABLES.md");
    let mut names = BTreeSet::new();
    for line in page.lines() {
        if let Some((name, _)) = line.strip_prefix("| `").and_then(|l| l.split_once('`')) {
            assert!(names.insert(name.to_owned()), "{name} has two lines");
        }
    }
    names
}

/// A table a search index makes for itself goes with the index's line.
fn shadow_of(table: &str, listed: &BTreeSet<String>) -> bool {
    ["_config", "_content", "_data", "_docsize", "_idx"]
        .iter()
        .any(|end| table.strip_suffix(end).is_some_and(|i| listed.contains(i)))
}

#[tokio::test]
async fn every_table_of_a_fresh_site_has_its_line() {
    let dir = tempfile::tempdir().expect("a folder");
    let (_app, state) = build_app(Config::minimal(dir.path()))
        .await
        .expect("a site");
    let tables: BTreeSet<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(&state.pool)
            .await
            .expect("the schema")
            .into_iter()
            .collect();
    let listed = listed();
    let no_line: Vec<&String> = tables
        .difference(&listed)
        .filter(|t| !shadow_of(t, &listed))
        .collect();
    let gone: Vec<&String> = listed.difference(&tables).collect();
    assert!(
        no_line.is_empty() && gone.is_empty(),
        "docs/architecture/TABLES.md: tables with no line {no_line:?}; lines with no table {gone:?}"
    );
}
