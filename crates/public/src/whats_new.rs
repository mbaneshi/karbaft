//! `/whats-new`: the release notes (`docs/releases/vX.Y.Z.md`), newest first.
//!
//! The notes are embedded at compile time, so the page needs no CMS page and
//! no database, and a release cannot ship without its notes being readable.
//! Persian only: the notes are written in Persian, so the page does not take
//! the language layer's prefixes.

use karb_core::sdk::{Address, Answer, Lang, Refuse, Request, Who, async_trait, json};
use rust_embed::RustEmbed;
use serde::Serialize;

#[derive(RustEmbed)]
#[folder = "../../docs/releases/"]
struct Notes;

/// Puts the product's name into a note. The host hands it in; `None` where the
/// site has a brand of its own: the notes are ours, so it shows none.
pub type Fills = fn(&str) -> Option<String>;

#[derive(Serialize, Debug, PartialEq)]
struct Release {
    /// `0.18.8`, without the `v`.
    version: String,
    /// Markdown without its first `# ` heading (the page draws its own).
    body: String,
}

/// `v0.18.8.md` -> `[0, 18, 8]`; anything else is not a release note.
fn parse_version(file: &str) -> Option<[u64; 3]> {
    let v = file.strip_prefix('v')?.strip_suffix(".md")?;
    let mut parts = v.split('.').map(|p| p.parse::<u64>().ok());
    let out = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(out)
}

/// Every embedded note, newest version first.
fn releases(fills: Fills) -> Option<Vec<Release>> {
    fills("")?;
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
                    body: fills(body.trim())?,
                },
            ))
        })
        .filter(|(_, r)| !r.body.is_empty())
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    Some(found.into_iter().map(|(_, r)| r).collect())
}

pub(crate) struct WhatsNew(pub(crate) Fills);

#[async_trait]
impl Address for WhatsNew {
    fn path(&self) -> &'static str {
        "/whats-new"
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        // Persian text about our own product: a Portuguese site does not serve it.
        if req.read().await?.site().await?.lang == Lang::Pt {
            return Err(Refuse::NotFound);
        }
        let releases = releases(self.0).ok_or(Refuse::NotFound)?;
        Ok(Answer::Page {
            status: 200,
            template: "whats-new.html",
            data: json!({ "releases": releases }),
            path: "/whats-new",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_parse_strictly() {
        assert_eq!(parse_version("v0.18.8.md"), Some([0, 18, 8]));
        assert_eq!(parse_version("README.md"), None);
        assert_eq!(parse_version("v0.18.md"), None);
        assert_eq!(parse_version("v0.18.8.1.md"), None);
    }

    #[test]
    fn newest_first_and_numeric_not_textual() {
        let found = releases(|note| Some(note.to_owned())).unwrap();
        let v: Vec<String> = found.into_iter().map(|r| r.version).collect();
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
