//! `/whats-new`: the release notes (`docs/releases/vX.Y.Z.md`), newest first.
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

/// `v0.18.8.md` -> `[0, 18, 8]`; anything else is not a release note.
fn parse_version(file: &str) -> Option<[u64; 3]> {
    let v = file.strip_prefix('v')?.strip_suffix(".md")?;
    let mut parts = v.split('.').map(|p| p.parse::<u64>().ok());
    let out = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(out)
}

/// Every embedded note, newest version first.
pub fn releases() -> Vec<Release> {
    let mut found: Vec<([u64; 3], Release)> = Notes::iter()
        .filter_map(|name| {
            let key = parse_version(&name)?;
            let text = String::from_utf8(Notes::get(&name)?.data.into_owned()).ok()?;
            let body = match text.trim_start().strip_prefix("# ") {
                Some(rest) => rest.split_once('\n').map_or("", |(_, b)| b),
                None => text.as_str(),
            };
            Some((
                key,
                Release {
                    version: format!("{}.{}.{}", key[0], key[1], key[2]),
                    body: crate::brand::current().fill(body.trim(), "fa"),
                },
            ))
        })
        .filter(|(_, r)| !r.body.is_empty())
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    found.into_iter().map(|(_, r)| r).collect()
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

    /// A file time in the program would make two builds of one commit differ.
    #[test]
    fn an_embedded_file_carries_no_time() {
        let name = Notes::iter().next().expect("a release note");
        let meta = Notes::get(&name).expect("the note").metadata;
        assert!(matches!(meta.last_modified(), None | Some(0)));
        assert!(matches!(meta.created(), None | Some(0)));
    }

    #[test]
    fn versions_parse_strictly() {
        assert_eq!(parse_version("v0.18.8.md"), Some([0, 18, 8]));
        assert_eq!(parse_version("README.md"), None);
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
