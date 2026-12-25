//! Which SEO, alias and redirect rows of the home export stay home: those
//! whose address or target is an unpublished page, post or product, judged
//! as the public site judges it (a product is shown only when it is
//! published and its category, when it has one, is too). A page or post under a language prefix is judged
//! by its translation too.

use crate::app::AppState;
use serde_json::Value;
use sqlx::{AssertSqlSafe, SqliteConnection};
use std::collections::BTreeSet;

/// The addresses that answer nothing because what they name is unpublished,
/// and the ones the site serves.
#[derive(Default)]
pub(crate) struct Hidden {
    served: BTreeSet<String>,
    hidden: BTreeSet<String>,
    /// `/<lang>/…` addresses of published pages and posts whose translation
    /// is not published.
    untranslated: BTreeSet<String>,
    /// The site's own origin, to read a full canonical address.
    origin: String,
}

/// The matching form of an address, as the alias, redirect and SEO modules
/// compare them: percent-decoded, ASCII lower case, no trailing slash. The
/// addresses of pages, posts and products are ASCII, so this is all they need.
fn key(address: &str) -> String {
    let bytes = address.as_bytes();
    let hex = |i: usize| bytes.get(i).and_then(|b| char::from(*b).to_digit(16));
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                i += 3;
            }
            (b, ..) => {
                out.push(b);
                i += 1;
            }
        }
    }
    out.make_ascii_lowercase();
    let out = String::from_utf8_lossy(&out);
    let trimmed = out.trim_end_matches('/');
    if trimmed.is_empty() {
        "/".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// `key` without a second-language prefix: `/en/about` is about `/about`.
fn without_language(key: &str) -> Option<String> {
    let rest = key.strip_prefix('/')?;
    let (code, tail) = rest.split_once('/').unwrap_or((rest, ""));
    crate::language::parse(code)?;
    Some(format!("/{tail}"))
}

impl Hidden {
    pub(crate) async fn read(state: &AppState, tx: &mut SqliteConnection) -> anyhow::Result<Self> {
        let mut out = Hidden {
            served: BTreeSet::new(),
            hidden: BTreeSet::new(),
            untranslated: BTreeSet::new(),
            origin: state
                .config
                .base_url
                .as_str()
                .trim_end_matches('/')
                .to_owned(),
        };
        for (type_, prefix) in [("page", "/"), ("post", "/blog/")] {
            let Some(def) = state.modules.entity(type_) else {
                continue;
            };
            let rows: Vec<(String,)> =
                sqlx::query_as(AssertSqlSafe(format!("SELECT data FROM {}", def.table)))
                    .fetch_all(&mut *tx)
                    .await?;
            for (data,) in rows {
                let data: Value = serde_json::from_str(&data)?;
                let Some(slug) = data["slug"].as_str() else {
                    continue;
                };
                let set = if data["published"] == true {
                    &mut out.served
                } else {
                    &mut out.hidden
                };
                set.insert(key(&format!("{prefix}{slug}")));
                if type_ == "page" && slug == "home" {
                    set.insert("/".to_owned());
                }
            }
        }
        // Read from the tables themselves: a build without the shop still
        // knows which product addresses another build left unpublished.
        let (shop,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name IN ('shop_shop_product', 'shop_shop_category')",
        )
        .fetch_one(&mut *tx)
        .await?;
        if shop == 2 {
            let rows: Vec<(String, bool)> = sqlx::query_as(
                "SELECT json_extract(p.data, '$.slug'),
                        COALESCE(json_extract(p.data, '$.published') = 1
                                 AND COALESCE(json_extract(c.data, '$.published'), 1) = 1, 0)
                 FROM shop_shop_product p
                 LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
                 WHERE json_extract(p.data, '$.slug') IS NOT NULL",
            )
            .fetch_all(&mut *tx)
            .await?;
            for (slug, shown) in rows {
                let set = if shown {
                    &mut out.served
                } else {
                    &mut out.hidden
                };
                set.insert(key(&format!("/products/{slug}")));
            }
        }
        out.translations(state, tx).await?;
        out.follow(state, tx).await?;
        Ok(out)
    }

    /// Without a published translation, a post's `/<lang>/` address answers
    /// 404, and so does a page's while the language is not yet live; both are
    /// then hidden addresses. A live language sends the page's to the base
    /// page instead, and a retired one redirects, so those stay addresses.
    async fn translations(
        &mut self,
        state: &AppState,
        tx: &mut SqliteConnection,
    ) -> anyhow::Result<()> {
        let (_, ready) = crate::language::available(state).await;
        for code in ["ar", "en", "pt"] {
            let Some(lang) = crate::language::parse(code) else {
                continue;
            };
            let retired = crate::language::retired(state, lang).await;
            for (type_, prefix) in [("page", "/"), ("post", "/blog/")] {
                let Some(def) = state.modules.entity(type_) else {
                    continue;
                };
                let rows: Vec<(String, bool)> = sqlx::query_as(AssertSqlSafe(format!(
                    "SELECT json_extract(p.data, '$.slug'), COALESCE(t.published, 0)
                     FROM {} p LEFT JOIN translation t
                       ON t.target_type = ? AND t.target_id = p.id AND t.lang = ?
                     WHERE json_extract(p.data, '$.published') = 1",
                    def.table
                )))
                .bind(type_)
                .bind(code)
                .fetch_all(&mut *tx)
                .await?;
                let not_found = !retired && (type_ == "post" || !ready.contains(&lang));
                for (slug, translated) in rows {
                    if translated {
                        continue;
                    }
                    let mut at = vec![key(&format!("/{code}{prefix}{slug}"))];
                    if type_ == "page" && slug == "home" {
                        at.push(format!("/{code}"));
                    }
                    if not_found {
                        self.hidden.extend(at.iter().cloned());
                    }
                    self.untranslated.extend(at);
                }
            }
        }
        Ok(())
    }

    /// An SEO row's address shows nothing of its own: hidden, or a language
    /// address whose translation is not published.
    fn unshown(&self, address: &str) -> bool {
        let at = key(address);
        self.is_hidden(address) || (!self.served.contains(&at) && self.untranslated.contains(&at))
    }

    /// An alias of a hidden page, and a redirect that leads to a hidden
    /// address, are hidden addresses themselves; repeated until no more are.
    async fn follow(&mut self, state: &AppState, tx: &mut SqliteConnection) -> anyhow::Result<()> {
        let mut links: Vec<(String, String)> = vec![];
        for type_ in ["alias", "redirects_rule"] {
            let Some(def) = state.modules.entity(type_) else {
                continue;
            };
            let rows: Vec<(String,)> =
                sqlx::query_as(AssertSqlSafe(format!("SELECT data FROM {}", def.table)))
                    .fetch_all(&mut *tx)
                    .await?;
            for (data,) in rows {
                let data: Value = serde_json::from_str(&data)?;
                if let Some(link) = link(type_, &data) {
                    links.push(link);
                }
            }
        }
        loop {
            let found: Vec<String> = links
                .iter()
                .filter(|(from, to)| {
                    !self.served.contains(from) && !self.hidden.contains(from) && self.is_hidden(to)
                })
                .map(|(from, _)| from.clone())
                .collect();
            if found.is_empty() {
                return Ok(());
            }
            self.hidden.extend(found);
        }
    }

    /// A live address wins over a hidden one of the same name.
    fn is_hidden(&self, address: &str) -> bool {
        let at = key(address);
        if self.served.contains(&at) {
            return false;
        }
        self.hidden.contains(&at)
            || without_language(&at).is_some_and(|base| self.hidden.contains(&base))
    }

    /// Whether the row of `type_` stays home.
    pub(crate) fn hides(&self, type_: &str, data: &Value) -> bool {
        let text = |field: &str| data[field].as_str().unwrap_or_default();
        match type_ {
            "seo_meta" => {
                let canonical = text("canonical");
                let path = canonical.strip_prefix(&self.origin).unwrap_or(canonical);
                self.unshown(text("address")) || (!path.is_empty() && self.unshown(path))
            }
            // The site serves an alias only when its target is published.
            "alias" => link(type_, data)
                .is_some_and(|(from, to)| !self.served.contains(&to) || self.is_hidden(&from)),
            "redirects_rule" => {
                self.is_hidden(text("from"))
                    || link(type_, data).is_some_and(|(_, to)| self.is_hidden(&to))
            }
            _ => false,
        }
    }
}

/// `(address, what it leads to)` of an alias or a redirect row, both in
/// matching form.
fn link(type_: &str, data: &Value) -> Option<(String, String)> {
    let text = |field: &str| data[field].as_str().filter(|s| !s.is_empty());
    let (from, to) = if type_ == "alias" {
        let prefix = if data["kind"] == "post" {
            "/blog/"
        } else {
            "/"
        };
        (text("path")?, format!("{prefix}{}", text("target")?))
    } else {
        (text("from")?, text("to")?.to_owned())
    };
    Some((key(from), key(&to)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_address_has_one_key() {
        assert_eq!(key("/%41bout/"), "/about");
        assert_eq!(key("/"), "/");
        assert_eq!(key("/100%"), "/100%");
        assert_eq!(without_language("/en/about").as_deref(), Some("/about"));
        assert_eq!(without_language("/en").as_deref(), Some("/"));
        assert_eq!(without_language("/about"), None);
    }
}
