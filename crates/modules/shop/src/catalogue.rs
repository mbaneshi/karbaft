//! The catalogue's read commands: the list a storefront shows
//! (`shop.catalogue`), one product's page (`shop.product`) and the check of
//! attribute values against a category's set (`shop.product.check`).
//!
//! The first two return only what is published. Their reading is in two
//! plain functions, [`load_catalogue`] and [`load_product`], which write
//! nothing: a public page calls those, a command wraps them.
//!
//! Each command logs that it ran, with the names of the inputs it was given
//! and never their values (K1: every command is audited), as
//! `knowledge.search` does.

use crate::attributes::{AttrValue, fold, validate_attributes};
use crate::category::{AttributeDef, Category};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Find, SqliteConnection,
    Tx, Value, anyhow, async_trait, currency_in, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

const READ: &str = "shop_product:read";

/// The most products one page of the catalogue holds.
pub const MAX_PAGE: u32 = 60;
const DEFAULT_PAGE: u32 = 24;

/// The most related products a product's page lists.
pub const MAX_RELATED: u32 = 4;

/// Logs the read and ends the transaction.
async fn logged(
    mut tx: Tx,
    ctx: &Ctx,
    what: &str,
    given: &[&'static str],
) -> Result<(), CommandError> {
    tx.audit(
        ctx,
        Audit {
            entity_type: "shop_catalogue",
            entity_id: what,
            event: "shop_catalogue.read",
            changed: given,
        },
    )
    .await?;
    tx.commit().await
}

fn parse(text: &str) -> Result<Value, CommandError> {
    Ok(serde_json::from_str(text).map_err(anyhow::Error::from)?)
}

/// The attribute set stored on a category row.
fn attribute_set(category: &Value) -> Result<Vec<AttributeDef>, CommandError> {
    Ok(serde_json::from_value(category["attributes"].clone()).map_err(anyhow::Error::from)?)
}

/// How a list of products is ordered: a closed list. An unknown name is
/// refused by the command's schema; the public page ignores it (newest).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Sort {
    /// Newest first: the order of creation, as before sorting existed.
    #[default]
    Newest,
    /// Lowest price first; a product priced 0 ("call us") comes after them.
    Cheapest,
    /// Highest price first; a product priced 0 ("call us") comes after them.
    Dearest,
}

impl Sort {
    /// Every sort, in the order a page offers them.
    pub const ALL: [Sort; 3] = [Sort::Newest, Sort::Cheapest, Sort::Dearest];

    /// The sort's name in an address and in JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Sort::Newest => "newest",
            Sort::Cheapest => "cheapest",
            Sort::Dearest => "dearest",
        }
    }

    /// The sort of this name; `None` for any other text.
    pub fn parse(name: &str) -> Option<Sort> {
        Sort::ALL.into_iter().find(|s| s.as_str() == name)
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogueInput {
    /// The slug of a published category; omitted = every published category.
    #[serde(default)]
    pub category: Option<String>,
    /// Products per page: 24 when omitted, at most 60.
    #[serde(default)]
    pub limit: Option<u32>,
    /// The slug of the last product already seen (`next` of the page
    /// before, read with the same `sort`); a slug that names no listed
    /// product is refused.
    #[serde(default)]
    pub after: Option<String>,
    /// Words to find in a product's name or code; every word must be there.
    #[serde(default)]
    #[schemars(length(max = 100))]
    pub q: Option<String>,
    /// The order; newest first when omitted.
    #[serde(default)]
    pub sort: Option<Sort>,
    /// The lowest price in the smallest unit of the site's currency (whole
    /// rials on a rial site). A product priced 0 ("call us") has
    /// no known price, so a price bound leaves it out.
    #[serde(default)]
    #[schemars(range(min = 0))]
    pub min_price: Option<i64>,
    /// The highest price, in the same unit.
    #[serde(default)]
    #[schemars(range(min = 0))]
    pub max_price: Option<i64>,
    /// `true`: only products in stock. `false` or omitted: all.
    #[serde(default)]
    pub in_stock: Option<bool>,
}

/// The longest search text: the command refuses a longer one, the public
/// page cuts it.
pub const MAX_QUERY_CHARS: usize = 100;

/// The most words of a search that count; the rest are dropped.
pub const MAX_WORDS: usize = 5;

/// `text` as a `LIKE` pattern that finds it anywhere: folded like the
/// column ([`FOLDED`]), with `%`, `_` and the escape character itself
/// escaped, so a visitor's wildcard is a plain character.
fn like_pattern(word: &str) -> String {
    let mut out = String::from("%");
    for c in fold(word).chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

/// The words of a search as `LIKE` patterns: at most [`MAX_WORDS`].
fn search_patterns(q: Option<&str>) -> Vec<String> {
    q.unwrap_or("")
        .split_whitespace()
        .map(like_pattern)
        .filter(|p| p.len() > 2)
        .take(MAX_WORDS)
        .collect()
}

/// A text column as a search compares it, in SQL: what [`fold`] does to the
/// words (Persian and Arabic digits as ASCII, Arabic ي and ك as Persian, no
/// zero-width non-joiner, lowercase). A fixed expression: nothing a visitor
/// sends is part of it.
macro_rules! folded {
    ($column:literal) => {
        concat!(
            "lower(",
            "replace(replace(replace(replace(replace(replace(replace(replace(replace(replace(",
            "replace(replace(replace(replace(replace(replace(replace(replace(replace(replace(",
            "replace(replace(replace(replace(",
            $column,
            ", char(1610), char(1740)), char(1609), char(1740)), char(1603), char(1705)), char(8204), '')",
            ", char(1776), '0'), char(1777), '1'), char(1778), '2'), char(1779), '3'), char(1780), '4')",
            ", char(1781), '5'), char(1782), '6'), char(1783), '7'), char(1784), '8'), char(1785), '9')",
            ", char(1632), '0'), char(1633), '1'), char(1634), '2'), char(1635), '3'), char(1636), '4')",
            ", char(1637), '5'), char(1638), '6'), char(1639), '7'), char(1640), '8'), char(1641), '9')",
            ")"
        )
    };
}

/// One word of the search (`?N`, null when there is none): in the name or
/// in the code.
macro_rules! word {
    ($n:literal) => {
        concat!(
            " AND (?",
            $n,
            " IS NULL OR ",
            folded!("json_extract(p.data, '$.name')"),
            " LIKE ?",
            $n,
            " ESCAPE '\\' OR ",
            folded!("json_extract(p.data, '$.code')"),
            " LIKE ?",
            $n,
            " ESCAPE '\\')"
        )
    };
}

/// What a visitor may see (a published product whose category, when it has
/// one, is published), narrowed by the filters. `?1` category slug,
/// `?2` in stock only, `?3` lowest and `?4` highest price, `?5` to `?9`
/// the search words; each is null when not asked for. Everything is a bound
/// value.
macro_rules! visible {
    () => {
        concat!(
            " FROM shop_shop_product p
             LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
             WHERE json_extract(p.data, '$.published') = 1
               AND COALESCE(json_extract(c.data, '$.published'), 1) = 1
               AND (?1 IS NULL OR json_extract(c.data, '$.slug') = ?1)
               AND (?2 IS NULL OR json_extract(p.data, '$.in_stock') = 1)
               AND (?3 IS NULL OR (json_extract(p.data, '$.price_rial') > 0
                    AND json_extract(p.data, '$.price_rial') >= ?3))
               AND (?4 IS NULL OR (json_extract(p.data, '$.price_rial') > 0
                    AND json_extract(p.data, '$.price_rial') <= ?4))",
            word!("5"),
            word!("6"),
            word!("7"),
            word!("8"),
            word!("9")
        )
    };
}

/// The two leading sort keys (`?10` is the sort's name). `K1` puts "call
/// us" products (price 0) after the priced ones in a price order; `K2` is
/// the price, negated for dearest first. Both are 0 for newest, where the
/// creation time alone decides.
macro_rules! k1 {
    () => {
        "(CASE WHEN ?10 = 'newest' THEN 0 ELSE json_extract(p.data, '$.price_rial') = 0 END)"
    };
}
macro_rules! k2 {
    () => {
        "(CASE ?10 WHEN 'cheapest' THEN json_extract(p.data, '$.price_rial')
           WHEN 'dearest' THEN -json_extract(p.data, '$.price_rial') ELSE 0 END)"
    };
}

/// The published categories and one page of the published products in
/// them: what `shop.catalogue` returns. Narrowed by the search words, the
/// price bounds and "in stock"; ordered by `sort`. `total` counts every
/// product the filters leave, on all pages. A negative price bound is
/// refused. A plain read on `conn`, nothing
/// written and nothing logged, so a public page can call it on a read-only
/// connection and show exactly what the command returns.
pub async fn load_catalogue(
    conn: &mut SqliteConnection,
    input: &CatalogueInput,
) -> Result<Value, CommandError> {
    let limit = input.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let sort = input.sort.unwrap_or_default();
    if input.min_price.is_some_and(|p| p < 0) || input.max_price.is_some_and(|p| p < 0) {
        return Err(CommandError::Invalid(FieldErrors::root(
            "minimum",
            "a price is never negative".to_owned(),
        )));
    }
    if input
        .q
        .as_ref()
        .is_some_and(|q| q.chars().count() > MAX_QUERY_CHARS)
    {
        return Err(CommandError::Invalid(FieldErrors::root(
            "maxLength",
            format!("a search is at most {MAX_QUERY_CHARS} characters"),
        )));
    }
    let categories: Vec<(String, String)> = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), json_extract(data, '$.name')
         FROM shop_shop_category WHERE json_extract(data, '$.published') = 1
         ORDER BY json_extract(data, '$.position'), json_extract(data, '$.name')",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(anyhow::Error::from)?;
    if let Some(slug) = &input.category
        && !categories.iter().any(|(s, _)| s == slug)
    {
        return Err(CommandError::NotFound(format!("category {slug}")));
    }
    // The cursor is the slug of the last product seen, resolved to where
    // that row stands in the chosen order: the two sort keys, then the
    // creation time; ids are time-ordered, so they settle two rows created
    // in one millisecond. A page is therefore right for every sort.
    let cursor: Option<(String, String, i64)> = match &input.after {
        Some(slug) => Some(
            sqlx::query_as(
                "SELECT p.created_at, p.id, json_extract(p.data, '$.price_rial')
                 FROM shop_shop_product p
                 LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
                 WHERE json_extract(p.data, '$.slug') = ?
                   AND json_extract(p.data, '$.published') = 1
                   AND COALESCE(json_extract(c.data, '$.published'), 1) = 1",
            )
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await
            .map_err(anyhow::Error::from)?
            .ok_or_else(|| CommandError::NotFound(format!("product {slug}")))?,
        ),
        None => None,
    };
    let after = cursor.map(|(at, id, price)| {
        let (k1, k2) = match sort {
            Sort::Newest => (0, 0),
            Sort::Cheapest => (i64::from(price == 0), price),
            Sort::Dearest => (i64::from(price == 0), -price),
        };
        (k1, k2, at, id)
    });
    let words = search_patterns(input.q.as_deref());
    let word = |i: usize| words.get(i).cloned();
    let in_stock = input.in_stock.filter(|only| *only).map(|_| 1_i64);

    let total: i64 = sqlx::query_scalar(concat!("SELECT COUNT(*)", visible!()))
        .bind(&input.category)
        .bind(in_stock)
        .bind(input.min_price)
        .bind(input.max_price)
        .bind(word(0))
        .bind(word(1))
        .bind(word(2))
        .bind(word(3))
        .bind(word(4))
        .fetch_one(&mut *conn)
        .await
        .map_err(anyhow::Error::from)?;

    type Row = (
        String,
        String,
        String,
        i64,
        i64,
        Option<String>,
        Option<String>,
    );
    let mut rows: Vec<Row> = sqlx::query_as(concat!(
        "SELECT json_extract(p.data, '$.slug'), json_extract(p.data, '$.name'),
                json_extract(p.data, '$.code'), json_extract(p.data, '$.price_rial'),
                json_extract(p.data, '$.in_stock'), json_extract(p.data, '$.photos[0].image'),
                json_extract(c.data, '$.slug')",
        visible!(),
        " AND (?11 IS NULL OR ",
        k1!(),
        " > ?11 OR (",
        k1!(),
        " = ?11 AND (",
        k2!(),
        " > ?12 OR (",
        k2!(),
        " = ?12 AND (
               p.created_at < ?13 OR (p.created_at = ?13 AND p.id < ?14))))))
         ORDER BY ",
        k1!(),
        ", ",
        k2!(),
        ", p.created_at DESC, p.id DESC
         LIMIT ?15",
    ))
    .bind(&input.category)
    .bind(in_stock)
    .bind(input.min_price)
    .bind(input.max_price)
    .bind(word(0))
    .bind(word(1))
    .bind(word(2))
    .bind(word(3))
    .bind(word(4))
    .bind(sort.as_str())
    .bind(after.as_ref().map(|a| a.0))
    .bind(after.as_ref().map(|a| a.1))
    .bind(after.as_ref().map(|a| a.2.clone()))
    .bind(after.as_ref().map(|a| a.3.clone()))
    .bind(i64::from(limit) + 1)
    .fetch_all(&mut *conn)
    .await
    .map_err(anyhow::Error::from)?;
    let next = if rows.len() > limit as usize {
        rows.truncate(limit as usize);
        rows.last().map(|r| r.0.clone())
    } else {
        None
    };
    let currency = currency_in(&mut *conn).await?;
    Ok(json!({
        // Every amount below is minor units of this currency (whole rials for IRR).
        "currency": currency.code(),
        "categories": categories
            .into_iter()
            .map(|(slug, name)| json!({"slug": slug, "name": name}))
            .collect::<Vec<_>>(),
        "products": rows
            .into_iter()
            .map(|(slug, name, code, price_rial, in_stock, photo, category)| json!({
                "slug": slug, "name": name, "code": code, "price_rial": price_rial,
                "in_stock": in_stock != 0, "photo": photo, "category": category,
            }))
            .collect::<Vec<_>>(),
        "next": next,
        "total": total,
        "sort": sort.as_str(),
    }))
}

/// `shop.catalogue`: [`load_catalogue`] as an audited command.
pub struct Catalogue {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Catalogue {
    const NAME: &'static str = "shop.catalogue";
    const DESCRIPTION: &'static str = "List the store's published categories and a page of its published products, \
         optionally of one category, found by words in the name or code (`q`), within a price range in \
         the smallest unit of the site's currency (the answer's `currency`; whole rials on a rial site) or in stock only, ordered by `sort` (newest, cheapest, dearest); `next` is the cursor \
         for the following page and `total` counts every match.";
    const PERMISSION: &'static str = READ;
    /// `Ask` for now: `Auto` (spec §5.9, R0) needs a reviewed entry in the
    /// F1 allowlist (`crates/server/tests/h0_safety.rs`).
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = CatalogueInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CatalogueInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let out = load_catalogue(tx.conn(), &input).await?;
        let mut given = vec![];
        for (name, set) in [
            ("category", input.category.is_some()),
            ("limit", input.limit.is_some()),
            ("after", input.after.is_some()),
            ("q", input.q.is_some()),
            ("sort", input.sort.is_some()),
            ("min_price", input.min_price.is_some()),
            ("max_price", input.max_price.is_some()),
            ("in_stock", input.in_stock.is_some()),
        ] {
            if set {
                given.push(name);
            }
        }
        logged(tx, ctx, "catalogue", &given).await?;
        Ok(out)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProductInput {
    /// The product's slug.
    pub slug: String,
}

/// One published product as its page shows it: what `shop.product`
/// returns. A plain read on `conn`, like [`load_catalogue`].
pub async fn load_product(conn: &mut SqliteConnection, slug: &str) -> Result<Value, CommandError> {
    Ok(product_with_id(conn, slug).await?.1)
}

/// [`load_product`] and the product's id, which the answer does not carry.
pub(crate) async fn product_with_id(
    conn: &mut SqliteConnection,
    slug: &str,
) -> Result<(String, Value), CommandError> {
    type Found = (String, String, Option<String>, Option<String>);
    let row: Option<Found> = sqlx::query_as(
        "SELECT p.id, p.data, c.data, c.id FROM shop_shop_product p
         LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
         WHERE json_extract(p.data, '$.slug') = ?
           AND json_extract(p.data, '$.published') = 1
           AND COALESCE(json_extract(c.data, '$.published'), 1) = 1",
    )
    .bind(slug)
    .fetch_optional(&mut *conn)
    .await
    .map_err(anyhow::Error::from)?;
    let Some((id, product, category, category_id)) = row else {
        return Err(CommandError::NotFound(format!("product {slug}")));
    };
    let product = parse(&product)?;
    // A product with no category has no attribute set, no breadcrumb and no
    // related list.
    let category = category.as_deref().map(parse).transpose()?;
    // The set decides what shows and in which order: a value whose
    // attribute left the set, or is not for the site, stays off the page.
    let values = product["attributes"].as_array();
    let set = category.as_ref().map(attribute_set).transpose()?;
    let attributes: Vec<Value> = set
        .unwrap_or_default()
        .into_iter()
        .filter(|def| def.on_site)
        .filter_map(|def| {
            let value = values?.iter().find(|v| v["key"] == def.key.as_str())?;
            Some(json!({
                "key": def.key,
                "label": def.label,
                "value": value["value"],
                "unit": def.unit.filter(|u| !u.is_empty()),
            }))
        })
        .collect();
    let photos: Vec<Value> = product["photos"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| json!({"image": p["image"], "alt": p["alt"]}))
        .collect();
    // Other published products of the same category, newest first.
    type Related = (String, String, String, i64, i64, Option<String>);
    let related: Vec<Related> = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), json_extract(data, '$.name'),
                json_extract(data, '$.code'), json_extract(data, '$.price_rial'),
                json_extract(data, '$.in_stock'), json_extract(data, '$.photos[0].image')
         FROM shop_shop_product
         WHERE json_extract(data, '$.category') = ?1
           AND json_extract(data, '$.published') = 1
           AND json_extract(data, '$.slug') <> ?2
         ORDER BY created_at DESC, id DESC
         LIMIT ?3",
    )
    .bind(&category_id)
    .bind(slug)
    .bind(i64::from(MAX_RELATED))
    .fetch_all(&mut *conn)
    .await
    .map_err(anyhow::Error::from)?;
    let related: Vec<Value> = related
        .into_iter()
        .map(|(slug, name, code, price_rial, in_stock, photo)| {
            json!({
                "slug": slug, "name": name, "code": code, "price_rial": price_rial,
                "in_stock": in_stock != 0, "photo": photo,
                "category": category.as_ref().map(|c| c["slug"].clone()),
            })
        })
        .collect();
    let currency = currency_in(&mut *conn).await?;
    let page = json!({
        // `price_rial` and the prices in `related` are minor units of this
        // currency (whole rials for IRR).
        "currency": currency.code(),
        "slug": product["slug"],
        "name": product["name"],
        "code": product["code"],
        "price_rial": product["price_rial"],
        "in_stock": product["in_stock"],
        "description": product["description"],
        "photos": photos,
        "category": category.map(|c| json!({"slug": c["slug"], "name": c["name"]})),
        "attributes": attributes,
        "related": related,
    });
    Ok((id, page))
}

/// `shop.product`: [`load_product`] as an audited command.
pub struct ProductPage {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ProductPage {
    const NAME: &'static str = "shop.product";
    const DESCRIPTION: &'static str = "Show one published product by slug: price, photos, description, its category, \
         the attributes its category marks for the site, in the category's order, and up to four other \
         published products of the same category (`related`).";
    const PERMISSION: &'static str = READ;
    /// `Ask` for now; see [`Catalogue`].
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = ProductInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ProductInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let out = load_product(tx.conn(), &input.slug).await?;
        logged(tx, ctx, "product", &["slug"]).await?;
        Ok(out)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    /// The id of the category the product is in.
    pub category: String,
    /// The product's attribute values.
    pub attributes: Vec<AttrValue>,
}

/// `shop.product.check`: what is wrong with a product's attribute values
/// for its category. A save cannot say this (it sees one row), so a form
/// or an import asks here first.
pub struct CheckProduct {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for CheckProduct {
    const NAME: &'static str = "shop.product.check";
    const DESCRIPTION: &'static str = "Check a product's attribute values against its category's attribute set; returns \
         `errors` as JSON pointers into the product (`/attributes/2/value`) with a code each.";
    const PERMISSION: &'static str = READ;
    /// `Ask` for now; see [`Catalogue`].
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = CheckInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CheckInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let by_id = Find::all().eq("id", input.category.as_str());
        let rows = tx
            .records()
            .find_as::<Value>(Category::TYPE, &by_id)
            .await?;
        let Some(data) = rows.into_iter().next() else {
            return Err(CommandError::NotFound(format!(
                "category {}",
                input.category
            )));
        };
        let set = attribute_set(&data.map_err(anyhow::Error::from)?)?;
        let errors: Vec<Value> = validate_attributes(&set, &input.attributes)
            .into_iter()
            .map(
                |(pointer, code)| json!({"pointer": format!("/attributes{pointer}"), "code": code}),
            )
            .collect();
        logged(tx, ctx, "check", &["category", "attributes"]).await?;
        Ok(json!({ "errors": errors }))
    }
}
