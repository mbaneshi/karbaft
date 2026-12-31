//! The marker of a sample site and the switch that closes visitors' forms,
//! as the command line sets them. What stands in front of visitors is the
//! server's (`sample_site.rs` there).

use crate::Host;
use anyhow::Context;
use chrono::{DateTime, Utc};
use karb_core::{auth::Actor, ctx::Ctx, settings::SettingsGroup};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// The marker's name, directly in the data folder and nowhere else.
pub const FILE: &str = "sample-site";

pub use karb_words::{LINE_AR, LINE_EN, LINE_FA, LINE_PT};

/// What the header `karb_fleet_net::INTAKE_HEADER` says: this public sample
/// keeps nothing a visitor sends.
pub const INTAKE_DISCARDED: &str = "discarded";

/// «نمونهٔ عمومی»: the switch that closes visitors' forms.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicSample {
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "فرم‌های بازدیدکننده بسته است",
        "x-widget" = "boolean",
        "x-hint" = "فقط برای نمونهٔ عمومی که غریبه‌ها می‌بینند: هیچ درخواستی ثبت یا فرستاده نمی‌شود. برای سایت نمایشی یک مشتری خاموش بماند."
    ))]
    pub forms_closed: bool,
}

impl SettingsGroup for PublicSample {
    const GROUP: &'static str = "public_sample";
    const LABEL: &'static str = "نمونهٔ عمومی";
    const AUDIT_VALUES: &'static [&'static str] = &["forms_closed"];
}

/// `--public-sample` of `karb pack apply`, and the line it prints.
pub async fn apply_switch(host: &impl Host, dry_run: bool) -> anyhow::Result<&'static str> {
    Ok(if dry_run || close_forms(host).await? {
        "+ setting public_sample on"
    } else {
        "= setting public_sample on"
    })
}

/// Switches it on for the operator (`karb pack apply --public-sample`);
/// false when it already was.
pub async fn close_forms(host: &impl Host) -> anyhow::Result<bool> {
    let state = &host.site();
    let group = PublicSample::GROUP;
    let (value, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow::anyhow!("reading {group} settings: {e}"))?;
    if value["forms_closed"] == true {
        return Ok(false);
    }
    let mut actor = Actor::job(&[]);
    actor.perms = vec!["settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("cli:public-sample".to_owned()),
    };
    let input = json!({"group": group, "value": {"forms_closed": true}, "version": version});
    state
        .commands
        .run(&ctx, "settings.update", input)
        .await
        .map_err(|e| anyhow::anyhow!("switching {group} on: {e:?}"))?;
    Ok(true)
}

/// Only a missing file means no: in doubt the site is a sample. Its content
/// is never read.
pub fn is_sample(data_dir: &Path) -> bool {
    !matches!(
        std::fs::symlink_metadata(data_dir.join(FILE)),
        Err(e) if e.kind() == ErrorKind::NotFound
    )
}

/// Writes the marker, one line for the operator. One already there is kept.
pub fn mark(data_dir: &Path, pack_id: &str, now: DateTime<Utc>) -> anyhow::Result<()> {
    let path = data_dir.join(FILE);
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    match made {
        Ok(mut f) => writeln!(f, "{} {pack_id}", now.format("%Y-%m-%d")),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
    .with_context(|| {
        format!(
            "cannot write {}: no made-up content was added",
            path.display()
        )
    })
}

/// `html` with `line` directly above the submit button of every form that
/// posts (the forms the server's gate refuses; a search form sends with GET). A row of
/// buttons is kept whole, and a form with no button says it at its end.
pub fn closed_forms(html: &str, line: &str) -> String {
    // Same length as `html`, so an offset in one is an offset in the other.
    let lower = html.to_ascii_lowercase();
    let line = format!(
        "<p class=\"note muted sample-closed\" role=\"note\" style=\"grid-column:1/-1;margin:0\">{line}</p>"
    );
    let mut out = String::with_capacity(html.len());
    let (mut done, mut from) = (0, 0);
    while let Some(start) = lower[from..].find("<form").map(|i| from + i) {
        let Some(open) = lower[start..].find('>').map(|i| start + i + 1) else {
            break;
        };
        let end = lower[open..]
            .find("</form")
            .map_or(html.len(), |i| open + i);
        from = end;
        if !lower[start..open].contains("method=\"post\"") {
            continue;
        }
        let at = submit_at(&lower[open..end]).map_or(end, |i| open + i);
        out += &html[done..at];
        out += &line;
        done = at;
    }
    out += &html[done..];
    out
}

/// Where the line goes in a form's inside: before the first submit button a
/// visitor sees, or before the row of buttons that holds it.
fn submit_at(form: &str) -> Option<usize> {
    let at = form.match_indices('<').map(|(i, _)| i).find(|&i| {
        let tag = &form[i..i + form[i..].find('>').unwrap_or(form.len() - i)];
        let button = tag.starts_with("<button") && !tag.contains("type=\"button\"");
        let input = tag.starts_with("<input") && tag.contains("type=\"submit\"");
        (button || input) && !tag.contains(" hidden")
    })?;
    let row = form[..at].rfind("<div class=\"buttons\">");
    Some(
        row.filter(|&r| !form[r..at].contains("</div"))
            .unwrap_or(at),
    )
}
