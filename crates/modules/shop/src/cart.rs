//! A cart is a list in an address, `slug:qty,...`: nothing about a visitor
//! is stored until an order is placed. This reads such a list and prices it
//! from the catalogue; the pages and the order's create hook share it.

use crate::order::{DeliveryMethod, ShopSettings};
use karb_core::sdk::{SqliteConnection, anyhow, sqlx};

/// Lines one order takes.
pub const MAX_LINES: usize = 30;
/// Of one product.
pub const MAX_QTY: u32 = 20;

/// `slug:qty`, or `None` for anything else (the quantity is not ranged).
fn entry(text: &str) -> Option<(&str, u32)> {
    let (slug, qty) = text.split_once(':')?;
    let slug_ok = (1..=60).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'));
    let qty_ok = (1..=4).contains(&qty.len()) && qty.bytes().all(|b| b.is_ascii_digit());
    (slug_ok && qty_ok)
        .then(|| Some((slug, qty.parse().ok()?)))
        .flatten()
}

fn add(lines: &mut Vec<(String, u32)>, slug: &str, qty: u32) {
    match lines.iter_mut().find(|(s, _)| s == slug) {
        Some((_, total)) => *total = total.saturating_add(qty),
        None => lines.push((slug.to_owned(), qty)),
    }
}

/// The list as an order takes it: every entry readable, each quantity 1 to
/// [`MAX_QTY`], at most [`MAX_LINES`] products. The error is a field code.
pub fn parse_items(text: &str) -> Result<Vec<(String, u32)>, &'static str> {
    let mut lines = vec![];
    for part in text.split(',').filter(|p| !p.is_empty()) {
        let (slug, qty) = entry(part).ok_or("unknown")?;
        if qty == 0 {
            return Err("quantity");
        }
        add(&mut lines, slug, qty);
        if lines.len() > MAX_LINES {
            return Err("lines");
        }
    }
    if lines.is_empty() {
        return Err("empty");
    }
    if lines.iter().any(|(_, qty)| *qty > MAX_QTY) {
        return Err("quantity");
    }
    Ok(lines)
}

/// The list as a page reads it: what it cannot read is left out, a quantity
/// above the most is the most, and lines past the limit are dropped.
pub fn read_items(text: &str) -> Vec<(String, u32)> {
    let mut lines = vec![];
    for part in text.split(',').take(4 * MAX_LINES) {
        if let Some((slug, qty)) = entry(part).filter(|(_, qty)| *qty > 0) {
            add(&mut lines, slug, qty);
        }
    }
    lines.truncate(MAX_LINES);
    for (_, qty) in &mut lines {
        *qty = (*qty).min(MAX_QTY);
    }
    lines
}

/// The list written back into an address.
pub fn write_items<'a>(lines: impl IntoIterator<Item = (&'a str, u32)>) -> String {
    let parts: Vec<String> = lines
        .into_iter()
        .map(|(slug, qty)| format!("{slug}:{qty}"))
        .collect();
    parts.join(",")
}

/// Why a line cannot be bought now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// No published product of a published category has this address.
    Gone,
    OutOfStock,
    /// Priced 0, "call us": it keeps the request form.
    NoPrice,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub slug: String,
    pub name: String,
    pub photo: Option<String>,
    pub price_rial: i64,
    pub qty: u32,
    /// 0 for a line that cannot be bought.
    pub total_rial: i64,
    pub problem: Option<Problem>,
}

/// One line priced from the catalogue as it is now.
pub async fn line(conn: &mut SqliteConnection, slug: &str, qty: u32) -> anyhow::Result<Line> {
    let row: Option<(String, i64, bool, Option<String>)> = sqlx::query_as(
        "SELECT json_extract(p.data, '$.name'), json_extract(p.data, '$.price_rial'),
                json_extract(p.data, '$.in_stock'), json_extract(p.data, '$.photos[0].image')
         FROM shop_shop_product p
         LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
         WHERE json_extract(p.data, '$.slug') = ?
           AND json_extract(p.data, '$.published') = 1
           AND COALESCE(json_extract(c.data, '$.published'), 1) = 1",
    )
    .bind(slug)
    .fetch_optional(&mut *conn)
    .await?;
    let mut line = Line {
        slug: slug.to_owned(),
        name: String::new(),
        photo: None,
        price_rial: 0,
        qty,
        total_rial: 0,
        problem: Some(Problem::Gone),
    };
    if let Some((name, price_rial, in_stock, photo)) = row {
        line.name = name;
        line.photo = photo;
        line.price_rial = price_rial;
        line.problem = if price_rial <= 0 {
            Some(Problem::NoPrice)
        } else if !in_stock {
            Some(Problem::OutOfStock)
        } else {
            None
        };
        if line.problem.is_none() {
            line.total_rial = price_rial
                .checked_mul(i64::from(qty))
                .ok_or_else(|| anyhow::anyhow!("a line total does not fit"))?;
        }
    }
    Ok(line)
}

/// The `site` settings row; everything off while there is none.
pub async fn settings(conn: &mut SqliteConnection) -> anyhow::Result<ShopSettings> {
    let data: Option<String> = sqlx::query_scalar(
        "SELECT data FROM shop_shop_settings WHERE json_extract(data, '$.key') = 'site'",
    )
    .fetch_optional(&mut *conn)
    .await?;
    Ok(match data {
        Some(data) => serde_json::from_str(&data)?,
        None => ShopSettings::default(),
    })
}

#[derive(Debug, Clone)]
pub struct Delivery {
    pub id: String,
    pub name: String,
    pub price_rial: i64,
}

/// The active delivery methods, in the owner's order.
pub async fn deliveries(conn: &mut SqliteConnection) -> anyhow::Result<Vec<Delivery>> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, data FROM shop_shop_delivery_method
         WHERE json_extract(data, '$.active') = 1
         ORDER BY json_extract(data, '$.position'), id LIMIT 20",
    )
    .fetch_all(&mut *conn)
    .await?;
    rows.into_iter()
        .map(|(id, data)| {
            let method: DeliveryMethod = serde_json::from_str(&data)?;
            Ok(Delivery {
                id,
                name: method.name,
                price_rial: method.price_rial,
            })
        })
        .collect()
}

/// Whether this store takes orders: a way to pay and a way to deliver.
pub async fn ordering(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    use crate::order::PaymentMethod::{Card, OnDelivery};
    let settings = settings(conn).await?;
    Ok((settings.allows(OnDelivery) || settings.allows(Card))
        && !deliveries(conn).await?.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_strictly_for_an_order_and_leniently_for_a_page() {
        assert_eq!(
            parse_items("a:1,b-2:20,a:2"),
            Ok(vec![("a".into(), 3), ("b-2".into(), 20)])
        );
        for (text, code) in [
            ("", "empty"),
            (",", "empty"),
            ("a", "unknown"),
            ("A:1", "unknown"),
            ("a:-1", "unknown"),
            ("a:0", "quantity"),
            ("a:21", "quantity"),
            ("a:11,a:10", "quantity"),
        ] {
            assert_eq!(parse_items(text), Err(code), "{text}");
        }
        let many: Vec<String> = (0..31).map(|i| format!("p{i}:1")).collect();
        assert_eq!(parse_items(&many.join(",")), Err("lines"));
        assert_eq!(read_items(&many.join(",")).len(), MAX_LINES);
        assert_eq!(
            read_items("x,a:0,b:99,b:1,c:2"),
            [("b".to_owned(), MAX_QTY), ("c".to_owned(), 2)]
        );
        assert_eq!(write_items([("a", 2), ("b", 1)]), "a:2,b:1");
    }
}
