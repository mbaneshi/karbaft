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

use crate::attributes::{AttrValue, validate_attributes};
use crate::category::AttributeDef;
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, SqliteConnection, Tx, Value, anyhow,
    async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

const READ: &str = "shop_product:read";

/// The most products one page of the catalogue holds.
pub const MAX_PAGE: u32 = 60;
const DEFAULT_PAGE: u32 = 24;

/// Logs the read and ends the transaction.
async fn logged(mut tx: Tx, ctx: &Ctx, what: &str, given: &[&str]) -> Result<(), CommandError> {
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
    /// before); a slug that names no product is refused.
    #[serde(default)]
    pub after: Option<String>,
}

/// The published categories and one page of the published products in
/// them, newest first: what `shop.catalogue` returns. A plain read on
/// `conn`, nothing written and nothing logged, so a public page can call
/// it on a read-only connection and show exactly what the command returns.
pub async fn load_catalogue(
    conn: &mut SqliteConnection,
    input: &CatalogueInput,
) -> Result<Value, CommandError> {
    let limit = input.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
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
    // Newest first. The cursor is the slug of the last product seen,
    // resolved to where that row stands in the order; ids are
    // time-ordered, so they settle two rows created in one millisecond.
    let cursor: Option<(String, String)> = match &input.after {
        Some(slug) => Some(
            sqlx::query_as(
                "SELECT created_at, id FROM shop_shop_product
                 WHERE json_extract(data, '$.slug') = ?",
            )
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await
            .map_err(anyhow::Error::from)?
            .ok_or_else(|| CommandError::NotFound(format!("product {slug}")))?,
        ),
        None => None,
    };
    let (after_at, after_id) = cursor.unzip();
    type Row = (String, String, String, i64, i64, Option<String>, String);
    let mut rows: Vec<Row> = sqlx::query_as(
        "SELECT json_extract(p.data, '$.slug'), json_extract(p.data, '$.name'),
                json_extract(p.data, '$.code'), json_extract(p.data, '$.price_rial'),
                json_extract(p.data, '$.in_stock'), json_extract(p.data, '$.photos[0].image'),
                json_extract(c.data, '$.slug')
         FROM shop_shop_product p
         JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
         WHERE json_extract(p.data, '$.published') = 1
           AND json_extract(c.data, '$.published') = 1
           AND (?1 IS NULL OR json_extract(c.data, '$.slug') = ?1)
           AND (?2 IS NULL OR p.created_at < ?2 OR (p.created_at = ?2 AND p.id < ?3))
         ORDER BY p.created_at DESC, p.id DESC
         LIMIT ?4",
    )
    .bind(&input.category)
    .bind(&after_at)
    .bind(&after_id)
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
    Ok(json!({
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
    }))
}

/// `shop.catalogue`: [`load_catalogue`] as an audited command.
pub struct Catalogue {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Catalogue {
    const NAME: &'static str = "shop.catalogue";
    const DESCRIPTION: &'static str = "List the store's published categories and a page of its published products \
         (newest first), optionally of one category; `next` is the cursor for the following page.";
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
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT p.data, c.data FROM shop_shop_product p
         JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
         WHERE json_extract(p.data, '$.slug') = ?
           AND json_extract(p.data, '$.published') = 1
           AND json_extract(c.data, '$.published') = 1",
    )
    .bind(slug)
    .fetch_optional(&mut *conn)
    .await
    .map_err(anyhow::Error::from)?;
    let Some((product, category)) = row else {
        return Err(CommandError::NotFound(format!("product {slug}")));
    };
    let (product, category) = (parse(&product)?, parse(&category)?);
    // The set decides what shows and in which order: a value whose
    // attribute left the set, or is not for the site, stays off the page.
    let values = product["attributes"].as_array();
    let attributes: Vec<Value> = attribute_set(&category)?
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
    Ok(json!({
        "slug": product["slug"],
        "name": product["name"],
        "code": product["code"],
        "price_rial": product["price_rial"],
        "in_stock": product["in_stock"],
        "description": product["description"],
        "photos": photos,
        "category": {"slug": category["slug"], "name": category["name"]},
        "attributes": attributes,
    }))
}

/// `shop.product`: [`load_product`] as an audited command.
pub struct ProductPage {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ProductPage {
    const NAME: &'static str = "shop.product";
    const DESCRIPTION: &'static str = "Show one published product by slug: price, photos, description, its category \
         and the attributes its category marks for the site, in the category's order.";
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
        let data: Option<String> =
            sqlx::query_scalar("SELECT data FROM shop_shop_category WHERE id = ?")
                .bind(&input.category)
                .fetch_optional(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let Some(data) = data else {
            return Err(CommandError::NotFound(format!(
                "category {}",
                input.category
            )));
        };
        let set = attribute_set(&parse(&data)?)?;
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
