//! Which SEO, alias and redirect rows of the home export stay home: those
//! whose address or target is an unpublished page, post or product, judged
//! as the public site judges it (a product is shown only when it is
//! published and its category, when it has one, is too). A page or post under a language prefix is judged
//! by its translation too.

use crate::{Host, Site};
use karb_core::module_db::Read;
use serde_json::{Value, json};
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
    /// No shop in this build: nobody can say whether a product is published.
    no_shop: bool,
    /// Then, the addresses that lead to one.
    unknown: BTreeSet<String>,
    /// The site's own origin, to read a full canonical address.
    origin: String,
}

/// The types whose rows name addresses.
pub(crate) const LINKED: [&str; 3] = ["seo_meta", "alias", "redirects_rule"];

/// Where a product's own address begins.
const PRODUCTS: &str = "/products/";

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
    crate::language(code)?;
    Some(format!("/{tail}"))
}

impl Hidden {
    pub(crate) async fn read(host: &impl Host, read: &mut Read) -> anyhow::Result<Self> {
        let state = &host.site();
        let tx = read.conn();
        let mut out = Hidden {
            served: BTreeSet::new(),
            hidden: BTreeSet::new(),
            untranslated: BTreeSet::new(),
            no_shop: false,
            unknown: BTreeSet::new(),
            origin: state.base_url.as_str().trim_end_matches('/').to_owned(),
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
        let reads = state.modules.screen_reads();
        match reads
            .ask_as_host(read, "shop.unpublished", json!({}))
            .await?
        {
            Some(told) => {
                for product in told["products"].as_array().into_iter().flatten() {
                    let set = if product["unpublished"] == true {
                        &mut out.hidden
                    } else {
                        &mut out.served
                    };
                    let slug = product["slug"].as_str().unwrap_or_default();
                    set.insert(key(&format!("{PRODUCTS}{slug}")));
                }
            }
            None => out.no_shop = true,
        }
        let tx = read.conn();
        out.translations(host, state, tx).await?;
        out.follow(state, tx).await?;
        Ok(out)
    }

    /// Without a published translation, a post's `/<lang>/` address answers
    /// 404, and so does a page's while the language is not yet live; both are
    /// then hidden addresses. A live language sends the page's to the base
    /// page instead, and a retired one redirects, so those stay addresses.
    async fn translations(
        &mut self,
        host: &impl Host,
        state: &Site,
        tx: &mut SqliteConnection,
    ) -> anyhow::Result<()> {
        let ready = host.ready_languages().await;
        for code in ["ar", "en", "pt"] {
            let Some(lang) = crate::language(code) else {
                continue;
            };
            let retired = host.retired(lang).await;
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
    async fn follow(&mut self, state: &Site, tx: &mut SqliteConnection) -> anyhow::Result<()> {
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
                break;
            }
            self.hidden.extend(found);
        }
        loop {
            let found: Vec<String> = links
                .iter()
                .filter(|(from, to)| !self.cannot_tell(from) && self.cannot_tell(to))
                .map(|(from, _)| from.clone())
                .filter(|from| !self.served.contains(from) && !self.hidden.contains(from))
                .collect();
            if found.is_empty() {
                return Ok(());
            }
            self.unknown.extend(found);
        }
    }

    /// Whether `address` is a product's, or leads to one, and this build
    /// cannot say whether the site would show it.
    fn cannot_tell(&self, address: &str) -> bool {
        let at = key(address);
        let base = without_language(&at);
        let mut ways = [Some(at), base].into_iter().flatten();
        self.no_shop
            && ways
                .clone()
                .all(|a| !self.served.contains(&a) && !self.hidden.contains(&a))
            && ways.any(|a| {
                let slug = a.strip_prefix(PRODUCTS);
                slug.is_some_and(|slug| slug != "*") || self.unknown.contains(&a)
            })
    }

    /// Whether the row of `type_` is one of those: what an earlier export
    /// wrote of it stays as it is, and nothing new is written.
    pub(crate) fn leaves(&self, type_: &str, data: &Value) -> bool {
        self.addresses(type_, data)
            .iter()
            .any(|address| self.cannot_tell(address))
    }

    /// Every address the row names.
    fn addresses(&self, type_: &str, data: &Value) -> Vec<String> {
        let text = |field: &str| data[field].as_str().unwrap_or_default();
        match type_ {
            "seo_meta" => {
                let canonical = text("canonical");
                let path = canonical.strip_prefix(&self.origin).unwrap_or(canonical);
                vec![text("address").to_owned(), path.to_owned()]
            }
            "alias" => vec![text("path").to_owned()],
            "redirects_rule" => vec![text("from").to_owned(), text("to").to_owned()],
            _ => Vec::new(),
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
