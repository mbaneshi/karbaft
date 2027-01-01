//! What stands around a public page, asked by name: the groups by
//! `pages.frame`, the published pages by `site.menu`.

use karb_core::sdk::{Lang, Read, Value, json};

/// The stored facts around a page. Where nobody answers, or a part cannot be
/// read, it is empty and the host takes its own default.
#[derive(Debug, Default)]
pub struct Frame {
    /// The `site` group as stored; `None` where it cannot be read.
    pub site: Option<Value>,
    /// The `chrome` group as stored; `None` where it cannot be read.
    pub chrome: Option<Value>,
    /// The published pages of the automatic menu, `(slug, title)`, oldest
    /// first; in a second language those it has, under their titles there.
    pub pages: Vec<(String, String)>,
    /// Whether the privacy notice is published.
    pub privacy: bool,
    /// Whether the blog has a post to show in this language.
    pub posts: bool,
    pub phone: Phone,
}

/// What a visitor on a phone gets on top of the page. The bar's number, address
/// and words are here only while the bar is on.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Phone {
    pub fold_menu: bool,
    pub action_bar: bool,
    pub bar_phone: Option<String>,
    pub bar_book_href: Option<String>,
    pub bar_call_label: Option<String>,
    pub bar_book_label: Option<String>,
}

/// `lang`: the second language of the page, `None` for the site's own.
pub async fn frame(read: &mut Read, lang: Option<Lang>) -> Frame {
    let menu = menu(read, lang).await;
    let found = match read.ask("pages.frame", json!({})).await {
        Ok(Some(found)) => found,
        nothing => {
            let error = nothing.err().map(|e| e.to_string());
            tracing::warn!(?error, "the frame of the page could not be read");
            Value::Null
        }
    };
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let phone = &found["phone"];
    Frame {
        site: Some(found["site"].clone()).filter(|v| !v.is_null()),
        chrome: found["chrome"]["json"]
            .as_str()
            .and_then(|t| serde_json::from_str(t).ok()),
        privacy: menu["privacy"]["published"] == true,
        // With nobody to say, the site's own language keeps the blog's link.
        posts: menu["posts"]["published"]
            .as_bool()
            .unwrap_or(lang.is_none()),
        pages: menu["pages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| Some((text(&p["slug"])?, text(&p["title"])?)))
            .collect(),
        phone: Phone {
            fold_menu: phone["fold_menu"] == true,
            action_bar: phone["action_bar"] == true,
            bar_phone: text(&phone["bar_phone"]),
            bar_book_href: text(&phone["bar_book_href"]),
            bar_call_label: text(&phone["bar_call_label"]),
            bar_book_label: text(&phone["bar_book_label"]),
        },
    }
}

async fn menu(read: &mut Read, lang: Option<Lang>) -> Value {
    let narrow = match lang {
        Some(lang) => json!({ "lang": lang.as_str() }),
        None => json!({}),
    };
    match read.ask("site.menu", narrow).await {
        Ok(found) => found.unwrap_or_default(),
        Err(e) => {
            tracing::warn!(error = %e, "menu pages failed to load");
            Value::Null
        }
    }
}
