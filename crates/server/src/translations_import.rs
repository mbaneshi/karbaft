//! `karb translations import`: loads translations for pages and the site's
//! chrome from one JSON file, through the audited `translation.set` command.
//! The whole file is checked before anything is written; a second run of the
//! same file changes nothing. The pack format is not involved.

use crate::app::AppState;
use anyhow::{Context, bail};
use karb_core::ctx::Ctx;
use karb_core::settings::languages::Languages;
use karb_core::text::Lang;
use karb_core::translation;
use serde::Deserialize;
use serde_json::json;
use sqlx::SqliteConnection;
use std::collections::BTreeMap;

/// One row: `target` is `page:<slug>`, `post:<slug>`, `settings:site` or
/// `settings:chrome`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    target: String,
    lang: Lang,
    /// Left out, the stored value stays (a new translation is a draft).
    #[serde(default)]
    published: Option<bool>,
    fields: BTreeMap<String, String>,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Rows that change something (in a dry run: would change).
    pub changed: usize,
    pub unchanged: usize,
}

async fn resolve(conn: &mut SqliteConnection, target: &str) -> anyhow::Result<(String, String)> {
    match target.split_once(':') {
        Some(("page", slug)) => {
            let id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM site_page WHERE json_extract(data, '$.slug') = ?",
            )
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await?;
            Ok((
                "page".into(),
                id.with_context(|| format!("no page with slug `{slug}`"))?,
            ))
        }
        Some(("post", slug)) => {
            let id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM site_post WHERE json_extract(data, '$.slug') = ?",
            )
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await?;
            Ok((
                "post".into(),
                id.with_context(|| format!("no post with slug `{slug}`"))?,
            ))
        }
        Some(("settings", g @ ("site" | "chrome" | "footer"))) => Ok(("settings".into(), g.into())),
        _ => bail!(
            "unknown target `{target}` (use page:<slug>, post:<slug>, settings:site, settings:chrome or settings:footer)"
        ),
    }
}

pub async fn run(state: &AppState, ctx: &Ctx, file: &str, dry_run: bool) -> anyhow::Result<Report> {
    let rows: Vec<Row> =
        serde_json::from_str(file).context("the file is not a JSON array of translation rows")?;
    let enabled = state.settings.get_typed::<Languages>().await?.enabled;
    let mut conn = state.pool.acquire().await?;
    let (mut problems, mut work, mut report) = (vec![], vec![], Report::default());
    for (i, row) in rows.iter().enumerate() {
        let n = i + 1;
        let mut bad = |m: String| problems.push(format!("row {n}: {m}"));
        let (ty, id) = match resolve(&mut conn, &row.target).await {
            Ok(t) => t,
            Err(e) => {
                bad(e.to_string());
                continue;
            }
        };
        if !enabled.contains(&row.lang) {
            bad(format!(
                "{} is not switched on in the site's languages",
                row.lang.as_str()
            ));
            continue;
        }
        let base = match translation::base_fields(&mut conn, &ty, &id).await {
            Ok(b) => b,
            Err(e) => {
                bad(e.to_string());
                continue;
            }
        };
        if let Some(path) = row
            .fields
            .keys()
            .find(|p| !base.iter().any(|(b, _)| b == *p))
        {
            bad(format!(
                "`{path}` is not translatable text of {}",
                row.target
            ));
            continue;
        }
        let have = translation::get(&mut conn, &ty, &id, row.lang)
            .await?
            .unwrap_or_default();
        let filled = |p: &str| match row.fields.get(p) {
            Some(t) => !t.is_empty(),
            None => have.fields.contains_key(p),
        };
        if row.published.unwrap_or(have.published)
            && let Some((p, _)) = base.iter().find(|(p, _)| !filled(p))
        {
            bad(format!(
                "cannot publish {}: `{p}` has no translation",
                row.target
            ));
            continue;
        }
        let same = row.published.is_none_or(|p| p == have.published)
            && row
                .fields
                .iter()
                .all(|(p, t)| have.fields.get(p).map_or(t.is_empty(), |f| f.text == *t));
        if same {
            report.unchanged += 1;
        } else {
            report.changed += 1;
            work.push((ty, id, row));
        }
    }
    if !problems.is_empty() {
        bail!("nothing was written:\n{}", problems.join("\n"));
    }
    drop(conn);
    if dry_run {
        return Ok(report);
    }
    for (ty, id, row) in work {
        let input = json!({"target_type": ty, "target_id": id, "lang": row.lang,
                           "fields": row.fields, "published": row.published});
        state
            .commands
            .run(ctx, "translation.set", input)
            .await
            .map_err(|e| anyhow::anyhow!("{}: {e}", row.target))?;
    }
    Ok(report)
}
