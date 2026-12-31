//! What the owner keeps out of search engines, asked of the seo module.

use karb_core::sdk::{CommandError, Read, Value, json};
use std::collections::HashSet;

async fn asked(read: &mut Read, paths: &str) -> Result<Value, CommandError> {
    let answer = read.ask("seo.hidden", json!({ "paths": paths })).await?;
    // Off or not in this build: nothing is hidden.
    Ok(answer.unwrap_or_default())
}

/// How many addresses are marked in all.
pub(crate) async fn marked(read: &mut Read) -> Result<i64, CommandError> {
    let answer = asked(read, "").await?;
    Ok(answer["marked"]["count"].as_i64().unwrap_or(0))
}

/// Those of `paths` that are hidden.
pub(crate) async fn hidden(
    read: &mut Read,
    paths: &[String],
) -> Result<HashSet<String>, CommandError> {
    let answer = asked(read, &paths.join("\n")).await?;
    let rows = answer["hidden"].as_array().into_iter().flatten();
    let paths = rows.filter_map(|r| r["path"].as_str().map(str::to_owned));
    Ok(paths.collect())
}
