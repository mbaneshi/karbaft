//! `/whats-new`: the release notes, newest first. A version's note is
//! `docs/releases/vX.Y.Z.md`, the files of the folder `docs/releases/vX.Y.Z/`
//! (one per piece, read as one note in the order of their names), or both.
//!
//! The notes are embedded at compile time, so the page needs no CMS page and
//! no database, and a release cannot ship without its notes being readable.
//! Persian only: the notes are written in Persian, so the page does not take
//! the language layer's prefixes.

use crate::analytics::Visit;
use crate::app::AppState;
use crate::public::{base_ctx, counted, server_error};
use axum::{
    extract::State, http::StatusCode, response::Html, response::IntoResponse, response::Response,
};
use minijinja::{Value, context, value::Serde};
use rust_embed::RustEmbed;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(RustEmbed)]
#[folder = "../../docs/releases/"]
struct Notes;

#[derive(Serialize, Debug, PartialEq)]
pub struct Release {
    /// `0.18.8`, without the `v`.
    pub version: String,
    /// Markdown without its first `# ` heading (the page draws its own).
    pub body: String,
}

/// `v0.18.8.md` and `v0.18.8/<piece>.md` -> `[0, 18, 8]`; anything else is not
/// a release note.
fn parse_version(file: &str) -> Option<[u64; 3]> {
    let name = file.strip_prefix('v')?.strip_suffix(".md")?;
    let v = name.split_once('/').map_or(name, |(v, _)| v);
    let mut parts = v.split('.').map(|p| p.parse::<u64>().ok());
    let out = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(out)
}

/// The heading that stands first, whichever piece is read first.
const FOR_THE_OWNER: &str = "## چه چیزی برای صاحب سایت تغییر کرد";

/// `files` as one note: without their `# ` titles, and what stands under one
/// heading in several files under that heading once. A line before the first
/// heading stands at the top.
pub fn one_note(files: &[String]) -> String {
    let untitled = files.iter().map(|text| {
        let text = text.trim();
        let rest = text.strip_prefix("# ");
        rest.map_or(text, |r| r.split_once('\n').map_or("", |(_, b)| b.trim()))
    });
    let untitled: Vec<&str> = untitled.filter(|t| !t.is_empty()).collect();
    if let [one] = untitled[..] {
        return one.to_owned();
    }
    let mut before: Vec<&str> = Vec::new();
    let mut sections: Vec<(&str, Vec<&str>)> = Vec::new();
    for text in untitled {
        let mut at = None;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let found = sections.iter().position(|(h, _)| *h == line);
            if line.starts_with("## ") {
                at = found.or_else(|| {
                    sections.push((line, Vec::new()));
                    Some(sections.len() - 1)
                });
            } else if let Some(at) = at {
                sections[at].1.push(line);
            } else {
                before.push(line);
            }
        }
    }
    sections.sort_by_key(|(heading, _)| *heading != FOR_THE_OWNER);
    let written = sections
        .iter()
        .map(|(h, lines)| format!("{h}\n\n{}", lines.join("\n")));
    let before = (!before.is_empty()).then(|| before.join("\n"));
    before
        .into_iter()
        .chain(written)
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Every embedded note, newest version first.
pub fn releases() -> Vec<Release> {
    let mut names: Vec<_> = Notes::iter().collect();
    // `v0.18.8.md` before `v0.18.8/…`, and these by name.
    names.sort_unstable();
    let mut found: BTreeMap<[u64; 3], Vec<String>> = BTreeMap::new();
    for name in names {
        let text = Notes::get(&name).and_then(|f| String::from_utf8(f.data.into_owned()).ok());
        if let (Some(key), Some(text)) = (parse_version(&name), text) {
            found.entry(key).or_default().push(text);
        }
    }
    let read = found.into_iter().rev().map(|([a, b, c], files)| Release {
        version: format!("{a}.{b}.{c}"),
        body: crate::brand::current().fill(&one_note(&files), "fa"),
    });
    read.filter(|r| !r.body.is_empty()).collect()
}

pub async fn whats_new(State(state): State<AppState>, visit: Visit) -> Response {
    // Persian text about our own product: a Portuguese site does not serve it.
    if state.live.base() == karb_core::text::Lang::Pt {
        return crate::public::not_found(&state).await;
    }
    // The notes are ours: a site with a brand of its own shows none.
    if !crate::brand::current().is_built_in() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let response = {
        let (site, theme) = base_ctx(&state).await;
        match state.renderer.render(
            "whats-new.html",
            context! { site, theme, releases => Value::from(Serde(&releases())) },
        ) {
            Ok(html) => Html(html).into_response(),
            Err(e) => server_error(&state, "whats-new.html", &e),
        }
    };
    counted(&state, &visit, response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_parse_strictly() {
        assert_eq!(parse_version("v0.18.8.md"), Some([0, 18, 8]));
        assert_eq!(parse_version("v0.18.8/site-day.md"), Some([0, 18, 8]));
        assert_eq!(parse_version("README.md"), None);
        assert_eq!(parse_version("next/v0.18.8.md"), None);
        assert_eq!(parse_version("v0.18.md"), None);
        assert_eq!(parse_version("v0.18.8.1.md"), None);
    }

    #[test]
    fn newest_first_and_numeric_not_textual() {
        let v: Vec<String> = releases().into_iter().map(|r| r.version).collect();
        let mut sorted = v.clone();
        sorted.sort_by_key(|s| {
            std::cmp::Reverse(
                s.split('.')
                    .map(|p| p.parse::<u64>().unwrap())
                    .collect::<Vec<_>>(),
            )
        });
        assert_eq!(v, sorted);
        assert!(v.len() >= 3);
    }
}
