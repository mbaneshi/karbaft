//! The four questions the server asks of the shop's own tables: what the
//! owner still has to fill in, whether the shop can take an order, whether the
//! owner has published a product of their own, and how many purchase requests
//! wait unanswered.
//!
//! These are **direct calls from the server** (`karb-server`'s
//! `shop_facts.rs` calls them when the `shop` feature is built), not
//! commands: the questions are asked while the module is switched off too, and
//! a command is refused while its module is off. A hook the module declares
//! (proposal B) would replace those calls. They read only this module's
//! tables and change nothing; each query is the one the server held before.

use karb_core::sdk::{SqliteConnection, sqlx};

const PRODUCT: &str = "SELECT EXISTS(SELECT 1 FROM shop_shop_product p
     JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
     WHERE json_extract(p.data, '$.published') = 1
       AND json_extract(c.data, '$.published') = 1)";

const CATEGORY: &str = "SELECT EXISTS(SELECT 1 FROM shop_shop_category
     WHERE json_extract(data, '$.published') = 1)";

/// The first missing step of the shop, as the dashboard screen it is filled
/// on; `None` once a published product sits in a published category.
pub async fn first_missing_step(conn: &mut SqliteConnection) -> sqlx::Result<Option<&'static str>> {
    if sqlx::query_scalar(PRODUCT).fetch_one(&mut *conn).await? {
        return Ok(None);
    }
    if sqlx::query_scalar(CATEGORY).fetch_one(&mut *conn).await? {
        return Ok(Some("/e/shop_product"));
    }
    Ok(Some("/e/shop_category"))
}

/// Whether a delivery method is on, and whether a way to pay is on (none is
/// until the owner turns one on).
pub async fn delivery_and_payment(conn: &mut SqliteConnection) -> sqlx::Result<(bool, bool)> {
    sqlx::query_as(
        "SELECT \
           EXISTS (SELECT 1 FROM shop_shop_delivery_method \
             WHERE json_extract(data, '$.active') = 1), \
           EXISTS (SELECT 1 FROM shop_shop_settings \
             WHERE json_extract(data, '$.key') = 'site' \
               AND (json_extract(data, '$.on_delivery') = 1 \
                 OR json_extract(data, '$.card') = 1))",
    )
    .fetch_one(conn)
    .await
}

/// Whether a product of the owner's own is published; a pack's sample (written
/// by `system`) does not count.
pub async fn has_own_product(conn: &mut SqliteConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM shop_shop_product p
           LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
           WHERE json_extract(p.data, '$.published') = 1
             AND COALESCE(json_extract(c.data, '$.published'), 1) = 1
             AND COALESCE(p.updated_by, p.created_by) <> 'system')",
    )
    .fetch_one(conn)
    .await
}

/// The unanswered purchase requests (the rows `?status=new` lists): how many,
/// and when the oldest came in.
pub async fn new_requests(conn: &mut SqliteConnection) -> sqlx::Result<(i64, Option<String>)> {
    sqlx::query_as(
        "SELECT COUNT(*), MIN(created_at) FROM shop_shop_request
         WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
    )
    .fetch_one(conn)
    .await
}

/// Every stored row of categories and products, as `(kind, data)` with the
/// data as stored (JSON text), in that order, for the delivery check. A table
/// this site does not have is skipped.
pub async fn sample_rows(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(&'static str, String)>> {
    let mut out = Vec::new();
    for (table, what) in [
        ("shop_shop_category", "category"),
        ("shop_shop_product", "product"),
    ] {
        let there: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?)",
        )
        .bind(table)
        .fetch_one(&mut *conn)
        .await?;
        if !there {
            continue;
        }
        let rows: Vec<String> =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT data FROM {table}")))
                .fetch_all(&mut *conn)
                .await?;
        out.extend(rows.into_iter().map(|data| (what, data)));
    }
    Ok(out)
}
