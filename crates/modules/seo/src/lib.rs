//! Page SEO and structured data (NC-15, #439): the owner's title, description,
//! canonical, noindex and JSON-LD kind per address, verification tags, an
//! organization and a trust seal. Defaults (canonical, Open Graph, JSON-LD on
//! every address) are opt-in per site. No kernel change: the module keys its
//! rows by address, like redirects, and edits the page head on the way out.

pub mod address;

use karb_core::sdk::{
    CommandError, Ctx, Entity, FieldErrors, Find, Module, ModuleBuilder, NamedRead, Read,
    RecordHook, Records, anyhow, json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The matching key of an address; `/` is the home page.
pub fn address_key(s: &str) -> Option<String> {
    address::key(s)
}

/// Whether the address `path` is one of `keys` ([`seo.hidden`]); a query or
/// fragment does not count, and an empty path is the home page.
pub fn is_hidden(keys: &[String], path: &str) -> bool {
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let key = address_key(if path.is_empty() { "/" } else { path });
    keys.iter().any(|k| key.as_deref() == Some(k.as_str()))
}

fn media_id_ok(id: &str) -> bool {
    // A pack may seed the address form `/media/<id>`.
    let id = id.strip_prefix("/media/").unwrap_or(id);
    id.is_empty() || (id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

/// A full address for a canonical: kept at render time only when it is on
/// this site's own host (the origin is not known at save).
fn full_url_ok(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && !url.contains(['"', '<', '>', ' ', '\\'])
        && !url.chars().any(char::is_control)
}

fn https_ok(url: &str) -> bool {
    url.is_empty()
        || (url.starts_with("https://")
            && !url.contains(['"', '<', '>', ' ', '\\'])
            && !url.chars().any(char::is_control))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["خودکار", "خدمت", "بدون داده‌های ساختاریافته"]))]
pub enum Kind {
    #[default]
    Auto,
    Service,
    None,
}

/// The owner's JSON-LD: an object, or a list of objects; `None` when it is
/// not valid JSON of that shape. An empty text is no JSON-LD.
pub fn jsonld_parse(text: &str) -> Option<Vec<Value>> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    match v {
        Value::Object(_) => Some(vec![v]),
        Value::Array(items) if !items.is_empty() && items.iter().all(Value::is_object) => {
            Some(items)
        }
        _ => None,
    }
}

/// What the owner set for one address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["address", "title", "description", "image", "noindex", "canonical", "kind", "jsonld"],
    "x-icon" = "search",
    "x-description" = "عنوان، توضیح و تصویر اشتراک هر نشانی برای موتورهای جستجو و پیش‌نمایش پیوند."
))]
pub struct SeoMeta {
    #[schemars(length(min = 1, max = 500), extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub address: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(length(max = 600), extend("x-label" = "توضیح", "x-widget" = "textarea"))]
    pub description: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "تصویر اشتراک", "x-widget" = "image_file"))]
    pub image: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "در جستجو نیاید"))]
    pub noindex: bool,
    /// A path on this site; empty = the address itself.
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "نشانی اصلی (canonical)", "x-widget" = "text"))]
    pub canonical: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "داده‌های ساختاریافته"))]
    pub kind: Kind,
    /// JSON-LD exactly as it should be served (an object, or a list of
    /// objects), for a site moved from another stack. When set it replaces
    /// the generated JSON-LD of this address.
    #[serde(default)]
    #[schemars(
        length(max = 20000),
        extend("x-label" = "JSON-LD دلخواه", "x-widget" = "textarea")
    )]
    pub jsonld: String,
}

impl Entity for SeoMeta {
    const TYPE: &'static str = "seo_meta";
    const LABEL: &'static str = "سئوی نشانی";
    const LABEL_PLURAL: &'static str = "سئوی نشانی‌ها";
    const TITLE_FIELD: &'static str = "address";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "address",
        "title",
        "description",
        "noindex",
        "canonical",
        "kind",
    ];

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut e = vec![];
        let s = |k: &str| data[k].as_str().unwrap_or_default();
        if address_key(s("address")).is_none() {
            e.push(("/address".to_owned(), "pattern".to_owned()));
        }
        if !media_id_ok(s("image")) {
            e.push(("/image".to_owned(), "pattern".to_owned()));
        }
        let canonical = s("canonical");
        if !canonical.is_empty() && !address::is_site_path(canonical) && !full_url_ok(canonical) {
            e.push(("/canonical".to_owned(), "pattern".to_owned()));
        }
        if jsonld_parse(s("jsonld")).is_none() && !s("jsonld").trim().is_empty() {
            e.push(("/jsonld".to_owned(), "pattern".to_owned()));
        }
        e
    }

    async fn created(
        hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        refuse_duplicate(&mut hook.records(), id, data).await
    }

    async fn updated(
        hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        refuse_duplicate(&mut hook.records(), id, data).await
    }
}

/// One row per address.
async fn refuse_duplicate(records: &mut Records<'_>, id: &str, data: &Value) -> anyhow::Result<()> {
    let mine = address_key(data["address"].as_str().unwrap_or_default());
    for row in records.find(SeoMeta::TYPE, &Find::all()).await? {
        let theirs = address_key(row["data"]["address"].as_str().unwrap_or_default());
        if row["id"] != id && theirs.is_some() && theirs == mine {
            return Err(refused(
                "/data/address",
                "slug.taken",
                "this address already has an SEO row",
            ));
        }
    }
    Ok(())
}

/// A hook's "no" as the answer the caller sees: a 422 with this code.
fn refused(at: &str, code: &str, message: &str) -> anyhow::Error {
    let mut errors = FieldErrors::default();
    errors.insert(at.to_owned(), code.to_owned(), message.to_owned());
    anyhow::Error::new(CommandError::Invalid(errors))
}

/// The records `find` names; a row that does not fit its type is left out.
async fn rows<T: Entity>(records: &mut Records<'_>, find: &Find) -> Result<Vec<T>, CommandError> {
    let found = records.find_as::<T>(T::TYPE, find).await?;
    Ok(found.into_iter().filter_map(Result::ok).collect())
}

/// A `<meta name content>` verification tag (Google, Bing, Yandex, ...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "content"],
    "x-icon" = "check",
    "x-description" = "برچسب تأیید مالکیت سایت برای ابزارهای موتور جستجو."
))]
pub struct SeoTag {
    #[schemars(length(min = 1, max = 60), extend("x-label" = "نام برچسب", "x-widget" = "text"))]
    pub name: String,
    #[schemars(length(min = 1, max = 200), extend("x-label" = "مقدار", "x-widget" = "text"))]
    pub content: String,
}

impl Entity for SeoTag {
    const TYPE: &'static str = "seo_tag";
    const LABEL: &'static str = "برچسب تأیید";
    const LABEL_PLURAL: &'static str = "برچسب‌های تأیید";
    const TITLE_FIELD: &'static str = "name";
    const AUDIT_VALUES: &'static [&'static str] = &["name"];

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut e = vec![];
        let name = data["name"].as_str().unwrap_or_default();
        if name.is_empty()
            || !name.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, ':' | '_' | '.' | '-')
            })
        {
            e.push(("/name".to_owned(), "pattern".to_owned()));
        }
        let content = data["content"].as_str().unwrap_or_default();
        if content.contains(['<', '>']) || content.chars().any(char::is_control) {
            e.push(("/content".to_owned(), "pattern".to_owned()));
        }
        e
    }
}

/// The site-wide row: defaults switch, organization and trust seal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "defaults", "logo", "phone", "address", "profiles", "seal_image", "seal_link"],
    "x-icon" = "globe",
    "x-description" = "معرفی سازمان برای موتورهای جستجو، و نشان اعتماد. فقط یک ردیف."
))]
pub struct SeoSite {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام سازمان", "x-widget" = "text"))]
    pub name: String,
    /// Opt-in: canonical, Open Graph and JSON-LD on every public address.
    #[serde(default)]
    #[schemars(extend("x-label" = "برچسب‌های خودکار برای همهٔ نشانی‌ها"))]
    pub defaults: bool,
    #[serde(default)]
    #[schemars(extend("x-label" = "نشان (لوگو)", "x-widget" = "image_file"))]
    pub logo: String,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "تلفن", "x-widget" = "text"))]
    pub phone: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "نشانی پستی", "x-widget" = "text"))]
    pub address: String,
    /// One https link per line (social profiles).
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "پیوند شبکه‌های اجتماعی (هر خط یکی)", "x-widget" = "textarea"))]
    pub profiles: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "تصویر نماد اعتماد", "x-widget" = "image_file"))]
    pub seal_image: String,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "پیوند نماد اعتماد", "x-widget" = "text"))]
    pub seal_link: String,
}

impl Entity for SeoSite {
    const TYPE: &'static str = "seo_site";
    const LABEL: &'static str = "سازمان و نماد اعتماد";
    const LABEL_PLURAL: &'static str = "سازمان و نماد اعتماد";
    const TITLE_FIELD: &'static str = "name";
    const AUDIT_VALUES: &'static [&'static str] = &["name", "defaults"];

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut e = vec![];
        let s = |k: &str| data[k].as_str().unwrap_or_default();
        for k in ["logo", "seal_image"] {
            if !media_id_ok(s(k)) {
                e.push((format!("/{k}"), "pattern".to_owned()));
            }
        }
        if !https_ok(s("seal_link")) {
            e.push(("/seal_link".to_owned(), "pattern".to_owned()));
        }
        if !s("profiles").lines().all(|l| https_ok(l.trim())) {
            e.push(("/profiles".to_owned(), "pattern".to_owned()));
        }
        e
    }

    /// One row holds because there is one writer: the count runs inside the
    /// create's write transaction, so no second create stands between its
    /// insert and its count. A store with concurrent writers would need a
    /// unique key.
    async fn created(
        hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        if hook.records().count(Self::TYPE, &Find::all()).await? > 1 {
            return Err(refused(
                "",
                "seo.one_site",
                "there is only one organization row",
            ));
        }
        Ok(())
    }
}

/// `seo.head`: what the owner set for the address `path` and for the whole
/// site. `address` is `null` for a path that is no plain address of the site.
async fn head(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let path = asked["path"].as_str().unwrap_or_default();
    let Some(key) = address_key(path) else {
        return Ok(json!({"address": null, "page": null, "site": null, "tags": []}));
    };
    let mut records = read.records();
    // An address stands once, so the order of the rows plays no part.
    // The page's own row first. A row is stored as the owner typed it
    // ("/About/" for "/about"), so another spelling is found only among all.
    let exact = Find::all().eq("address", key.clone());
    let mut metas = rows::<SeoMeta>(&mut records, &exact).await?;
    if metas.is_empty() {
        metas = rows::<SeoMeta>(&mut records, &Find::all().order_by("id")).await?;
    }
    let is_here = |m: &SeoMeta| address_key(&m.address).as_deref() == Some(key.as_str());
    let page = metas.into_iter().find(is_here).map(|m| {
        json!({
            "title": m.title,
            "description": m.description,
            "image": m.image,
            "noindex": m.noindex,
            "canonical": m.canonical,
            // A list of objects as text; what does not read as one is none.
            "jsonld": json!(jsonld_parse(&m.jsonld).unwrap_or_default()).to_string(),
            "kind": match m.kind {
                Kind::Auto => "",
                Kind::Service => "service",
                Kind::None => "none",
            },
        })
    });
    let site = rows::<SeoSite>(&mut records, &Find::all().limit(1)).await?;
    let tags = rows::<SeoTag>(&mut records, &Find::all()).await?;
    Ok(json!({
        "address": {"path": key}, "page": page, "site": site.first(), "tags": tags,
    }))
}

/// `seo.hidden`: which of `paths` (one a line) the owner marked `noindex`, as
/// they are written there, and how many addresses are marked in all. Rows that
/// cannot be read mark nothing.
async fn hidden(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let marked = Find::all().eq("noindex", true);
    let found = rows::<SeoMeta>(&mut read.records(), &marked).await;
    let keys: Vec<String> = match found {
        Ok(found) => found
            .into_iter()
            .filter_map(|m| address_key(&m.address))
            .collect(),
        Err(e) => {
            tracing::warn!(error = ?e, "seo rows failed to load");
            vec![]
        }
    };
    let paths = asked["paths"].as_str().unwrap_or_default().split('\n');
    let hidden = paths.filter(|p| is_hidden(&keys, p));
    let hidden: Vec<Value> = hidden.map(|p| json!({ "path": p })).collect();
    Ok(json!({"marked": {"count": keys.len()}, "hidden": hidden}))
}

pub struct Seo;

impl Module for Seo {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<SeoMeta>();
        m.entity::<SeoTag>();
        m.entity::<SeoSite>();
        m.named_read(
            NamedRead::new("seo.head")
                .value("address")
                .gives(&["path"])
                .value("page")
                .gives(&[
                    "title",
                    "description",
                    "image",
                    "noindex",
                    "canonical",
                    "jsonld",
                    "kind",
                ])
                .value("site")
                .gives(&[
                    "name",
                    "defaults",
                    "logo",
                    "phone",
                    "address",
                    "profiles",
                    "seal_image",
                    "seal_link",
                ])
                .rows("tags")
                .gives(&["name", "content"])
                .narrow_by(&["path"])
                .load(|read, asked| Box::pin(head(read, asked))),
        );
        m.named_read(
            NamedRead::new("seo.hidden")
                .value("marked")
                .gives(&["count"])
                .rows("hidden")
                .gives(&["path"])
                .narrow_by(&["paths"])
                .load(|read, asked| Box::pin(hidden(read, asked))),
        );
    }
}

#[cfg(test)]
mod hidden_tests {
    use super::is_hidden;

    #[test]
    fn a_marked_address_is_matched_without_query_and_slash() {
        let keys = ["/".to_owned(), "/about".to_owned()];
        for path in ["", "/", "/about", "/About/", "/about?x=1", "/about#a", "?q"] {
            assert!(is_hidden(&keys, path), "{path}");
        }
        for path in ["/team", "about", "/%FF"] {
            assert!(!is_hidden(&keys, path), "{path}");
        }
    }
}
