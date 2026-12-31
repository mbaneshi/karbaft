//! The one do-not-contact rule. A business that said no, or where anyone
//! said no, is closed to every message and call, and so is every number on
//! its records: another business with one of those numbers is closed too, and
//! so are the numbers on that one (one step, no further: a shared reception
//! number must not close a whole building). Numbers are compared whatever
//! their spelling. Known limit: a number typed without its area code is not
//! matched.

use crate::outreach::other;
use crate::rows;
use karb_core::sdk::to_db;
use karb_core::sdk::{
    CommandError, Ctx, Db, Read, SqliteConnection, Value, anyhow, async_trait, jalali, json, sqlx,
};
use std::collections::HashSet;

/// The numbers in a phone field, each as its first ten digits after the
/// prefix: Persian, Arabic and Latin digits, any punctuation, and several
/// numbers in one field ("a; b", "a یا b") read the same.
pub(crate) fn number_keys(field: &str) -> Vec<String> {
    let field = field.replace(" - ", ";");
    let mut keys = Vec::new();
    let mut digits = String::new();
    let mut area = String::new();
    for c in field.chars().chain([';']) {
        match c {
            '0'..='9' => digits.push(c),
            '۰'..='۹' => digits.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => digits.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            // Formatting inside one number.
            ' '
            | '-'
            | '('
            | ')'
            | '.'
            | '+'
            | '\u{a0}'
            | '\u{200c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{2066}'..='\u{2069}' => {}
            _ if digits.is_empty() => {}
            // An area code written apart belongs to the number after it.
            _ if area.is_empty() && digits.starts_with('0') && matches!(digits.len(), 3 | 4) => {
                area = std::mem::take(&mut digits);
            }
            _ => {
                let number = std::mem::take(&mut area) + &std::mem::take(&mut digits);
                keys.extend(key(&number));
            }
        }
    }
    keys
}

/// Without the international or trunk prefix, so that `+98 21…` and `021…`
/// are one number. Shorter than eight digits is not a number; past ten is a
/// second line written onto the first (`021-12345678-9`).
fn key(digits: &str) -> Option<String> {
    let mut d = digits.strip_prefix("00").unwrap_or(digits);
    if d.len() > 10 {
        d = d.strip_prefix("98").unwrap_or(d);
    }
    d = d.strip_prefix('0').unwrap_or(d);
    (d.len() >= 8).then(|| d[..d.len().min(10)].to_owned())
}

/// What is closed to contact.
pub(crate) struct Closed {
    pub businesses: HashSet<String>,
    numbers: HashSet<String>,
}

impl Closed {
    /// Whether any number in `field` is closed.
    pub fn number(&self, field: &str) -> bool {
        number_keys(field).iter().any(|k| self.numbers.contains(k))
    }
}

/// One business or one contact: the business's id, whether this one said no
/// (1) and the phone field.
pub(crate) type Said = (Option<String>, Option<i64>, Option<String>);

pub(crate) async fn closed(conn: &mut SqliteConnection) -> Result<Closed, CommandError> {
    let rows: Vec<Said> = sqlx::query_as(
        // Compared and cast in SQL, so a row with an odd value in it is still
        // read: the callers report such a row themselves.
        "SELECT id, json_extract(data, '$.do_not_contact') = 1,
                CAST(json_extract(data, '$.phone') AS TEXT)
         FROM crm_crm_business
         UNION ALL
         SELECT CAST(json_extract(data, '$.business') AS TEXT),
                json_extract(data, '$.do_not_contact') = 1,
                CAST(json_extract(data, '$.phone') AS TEXT)
         FROM crm_crm_contact",
    )
    .fetch_all(conn)
    .await
    .map_err(other)?;
    Ok(close(&rows))
}

/// The rule itself, on every business and every contact.
pub(crate) fn close(rows: &[Said]) -> Closed {
    let mut businesses: HashSet<String> = rows
        .iter()
        .filter(|r| r.1 == Some(1))
        .filter_map(|r| r.0.clone())
        .collect();
    let numbers_of = |of: &HashSet<String>| -> HashSet<String> {
        rows.iter()
            .filter(|r| r.0.as_ref().is_some_and(|b| of.contains(b)))
            .filter_map(|r| r.2.as_deref())
            .flat_map(number_keys)
            .collect()
    };
    let said = numbers_of(&businesses);
    for (business, _, phone) in rows {
        let phone = phone.as_deref().unwrap_or_default();
        if number_keys(phone).iter().any(|k| said.contains(k)) {
            businesses.extend(business.clone());
        }
    }
    // The twins' own numbers too, without closing anyone further.
    let numbers = numbers_of(&businesses);
    Closed {
        businesses,
        numbers,
    }
}

/// Whether the business with this id is closed to contact.
pub(crate) async fn business_said_no(
    conn: &mut SqliteConnection,
    business: &str,
) -> Result<bool, CommandError> {
    Ok(closed(conn).await?.businesses.contains(business))
}

/// A contact's no is also written on the business, so that it stays when the
/// contact is deleted or moved, with why and when in the notes where they have
/// room: what a person wrote there is never cut. Lifting it is a person's own
/// edit of the business.
pub(crate) async fn keep(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    contact: &Value,
) -> anyhow::Result<()> {
    if contact["do_not_contact"] != true {
        return Ok(());
    }
    let day = jalali::day_label(ctx.clock.now().date_naive());
    let note = format!("تماس نگیرید ({day}): یکی از مخاطبان این کسب‌وکار خواست.");
    sqlx::query(
        "UPDATE crm_crm_business
         SET data = json_set(data, '$.do_not_contact', json('true'),
                 '$.notes', CASE
                     WHEN length(COALESCE(json_extract(data, '$.notes'), '')) + 1 + length(?2)
                          <= 4000
                     THEN trim(COALESCE(json_extract(data, '$.notes'), '') || char(10) || ?2,
                               char(10))
                     ELSE json_extract(data, '$.notes')
                 END),
             version = version + 1, updated_at = ?3
         WHERE id = ?1 AND COALESCE(json_extract(data, '$.do_not_contact'), 0) != 1",
    )
    .bind(contact["business"].as_str().unwrap_or_default())
    .bind(note)
    .bind(to_db(ctx.clock.now()))
    .execute(conn)
    .await?;
    Ok(())
}

/// Contacts that had already said no when this rule arrived.
pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_no_backfill (done INTEGER PRIMARY KEY);
    UPDATE crm_crm_business
    SET data = json_set(data, '$.do_not_contact', json('true')), version = version + 1
    WHERE NOT EXISTS (SELECT 1 FROM crm_no_backfill)
      AND COALESCE(json_extract(data, '$.do_not_contact'), 0) != 1
      AND id IN (SELECT json_extract(data, '$.business') FROM crm_crm_contact
                 WHERE json_extract(data, '$.do_not_contact') = 1);
    INSERT OR IGNORE INTO crm_no_backfill (done) VALUES (1);";

/// The businesses closed to contact, for the screens that offer a call.
pub struct ClosedBusinesses {
    pub db: Db,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClosedInput {}

#[async_trait]
impl karb_core::sdk::Command for ClosedBusinesses {
    const NAME: &'static str = "crm.contact.closed";
    const DESCRIPTION: &'static str =
        "The ids of the businesses that must not be called or written to.";
    const PERMISSION: &'static str = "crm_business:read";
    const AUTONOMY: karb_core::sdk::Autonomy = karb_core::sdk::Autonomy::Never;
    type Input = ClosedInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: ClosedInput) -> Result<Value, CommandError> {
        let mut read: Read = self.db.read().await?;
        let closed = rows::closed(&mut read.records()).await?;
        let mut ids: Vec<String> = closed.businesses.into_iter().collect();
        ids.sort();
        Ok(json!({ "businesses": ids }))
    }
}
