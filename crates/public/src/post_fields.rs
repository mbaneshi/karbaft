//! What a listed post carries besides its stored fields.

use crate::excerpt_of;
use crate::render::{Host, jalali_filter};
use karb_core::sdk::{Lang, Value};

/// The post with `href` (under the language's prefix), `date` (as the posts
/// block shows it: the Jalali day on a Persian page, the ISO day otherwise;
/// absent without a publish time) and `excerpt` (the text of a first body
/// line `<!--excerpt: ... -->`; absent otherwise).
pub fn ready_fields(mut v: Value, lang: Option<Lang>, portuguese: bool, host: Host) -> Value {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let href = format!("{prefix}/blog/{}", v["slug"].as_str().unwrap_or_default());
    let days = lang.or(portuguese.then_some(Lang::Pt));
    let date = v["published_at"].as_str().map(|at| match days {
        Some(Lang::Pt) => (host.full_date)(at),
        Some(l) if l != Lang::Fa => at.chars().take(10).collect(),
        _ => jalali_filter(at),
    });
    let excerpt = excerpt_of(v["body"].as_str().unwrap_or_default());
    v["href"] = Value::String(href);
    if let Some(d) = date {
        v["date"] = Value::String(d);
    }
    if let Some(e) = excerpt {
        v["excerpt"] = Value::String(e);
    }
    v
}
