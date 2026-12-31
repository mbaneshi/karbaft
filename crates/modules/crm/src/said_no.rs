//! The one do-not-contact rule. A business that said no, or where anyone
//! said no, is closed to every message and call, and so is every number on
//! its records: another business with one of those numbers is closed too, and
//! so are the numbers on that one (one step, no further: a shared reception
//! number must not close a whole building). Numbers are compared whatever
//! their spelling. Known limit: a number typed without its area code is not
//! matched.

use crate::outreach::other;
use crate::{Business, Contact};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    CommandError, Ctx, Db, Entity, FieldErrors, Read, SqliteConnection, Value, anyhow, async_trait,
    jalali, json, sqlx,
};
use serde::{Deserialize, Deserializer, Serialize};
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

/// `do_not_contact` in a stored row, in SQL. Only a missing one, `null`,
/// `false` and `0` say that a person may be written to. Any other value says
/// no: somebody put it there, and a message that went out can't be taken back.
macro_rules! no_in_sql {
    () => {
        "COALESCE(json_extract(data, '$.do_not_contact'), 0) <> 0"
    };
}
pub(crate) use no_in_sql;

/// Whether a stored text may say `$key` twice, by its letters alone.
macro_rules! maybe_twice_in_sql {
    ($key:literal) => {
        concat!("data GLOB '*\"", $key, "\"*\"", $key, "\"*'")
    };
}

/// The same for certain. The letters are looked at first: only a text in
/// question is read as JSON for it.
macro_rules! twice_in_sql {
    ($key:literal) => {
        concat!(
            "(",
            maybe_twice_in_sql!($key),
            " AND (SELECT COUNT(*) FROM json_each(data) WHERE key = '",
            $key,
            "') > 1)"
        )
    };
}

/// A stored text to look at closer: no JSON, no object, or a key perhaps said
/// twice. An index holds these alone ([`SUSPECTS`]), so asking whether there is
/// one costs a message nothing, however many businesses there are. `json_type`
/// fails on what is no JSON: so CASE, not OR.
macro_rules! suspect_in_sql {
    () => {
        concat!(
            "CASE WHEN json_valid(data) THEN json_type(data) <> 'object' OR ",
            maybe_twice_in_sql!("do_not_contact"),
            " OR ",
            maybe_twice_in_sql!("business"),
            " OR ",
            maybe_twice_in_sql!("phone"),
            " OR ",
            maybe_twice_in_sql!("offers_ok"),
            " ELSE 1 END"
        )
    };
}

/// Of a suspect: whether there is really no going by it. SQL takes the first
/// of a key said twice and Rust the last, so neither may be believed on any of
/// the four that decide who is written to: the "no", whose and which number it
/// closes, and the yes to offers. Whatever the row says besides: a sound site
/// has none.
macro_rules! no_going_by_in_sql {
    () => {
        concat!(
            "CASE WHEN json_valid(data) THEN json_type(data) <> 'object' OR ",
            twice_in_sql!("do_not_contact"),
            " OR ",
            twice_in_sql!("business"),
            " OR ",
            twice_in_sql!("phone"),
            " OR ",
            twice_in_sql!("offers_ok"),
            " ELSE 1 END"
        )
    };
}

/// The "no"s, or whose it is, that a contact `t` says itself, each as often as
/// it says it; none of what is no JSON.
macro_rules! said_in_t_sql {
    ($key:literal) => {
        concat!(
            "(SELECT value AS v FROM json_each(CASE WHEN json_valid(t.data)
                THEN t.data ELSE '{}' END) WHERE key = '",
            $key,
            "')"
        )
    };
}

/// Of a contact `t` nobody can read: whether it may go. The log holds the
/// business and the "no" of each write and is never shortened; so its last word
/// has to name a business that stands, and the row itself none other. Nothing
/// of that business moved lately, as for a sound contact. And either the
/// business says "no" itself, where [`keep`] wrote it, or nobody had said one:
/// not the log, and not the row, which a hand may have written: a
/// text that is no record but has the word in it, or a letter written as a
/// number, counts as a "no". Everything else stays until a person has decided.
macro_rules! may_go_unread_in_sql {
    () => {
        concat!(
            "EXISTS (SELECT 1 FROM event_log e
                JOIN crm_crm_business b
                  ON b.id = CASE WHEN json_valid(e.after)
                                 THEN json_extract(e.after, '$.business') END
              WHERE e.seq = (SELECT MAX(l.seq) FROM event_log l
                             WHERE l.entity_type = 'crm_contact' AND l.entity_id = t.id
                               AND l.after IS NOT NULL)
                AND NOT EXISTS (SELECT 1 FROM ",
            said_in_t_sql!("business"),
            " WHERE v IS NOT b.id)
                AND NOT EXISTS (SELECT 1 FROM crm_crm_opportunity o
                    WHERE json_extract(o.data, '$.business') = b.id AND o.updated_at >= ?1)
                AND NOT EXISTS (SELECT 1 FROM crm_crm_activity a
                    JOIN crm_crm_opportunity o ON +o.id = json_extract(a.data, '$.opportunity')
                    WHERE json_extract(o.data, '$.business') = b.id AND a.updated_at >= ?1)
                AND (EXISTS (SELECT 1 FROM crm_crm_business WHERE id = b.id AND CASE WHEN ",
            no_going_by_in_sql!(),
            " THEN 0 ELSE ",
            no_in_sql!(),
            " END)
                  OR (COALESCE(json_extract(e.after, '$.do_not_contact'), 0) = 0
                      AND NOT EXISTS (SELECT 1 FROM ",
            said_in_t_sql!("do_not_contact"),
            " WHERE COALESCE(v, 0) <> 0)
                      AND (CASE WHEN json_valid(t.data) THEN json_type(t.data) = 'object' END
                           OR instr(CAST(t.data AS TEXT), 'do_not_contact')
                              + instr(CAST(t.data AS TEXT), '\\u') = 0))))"
        )
    };
}

/// A contact is kept while anything about its business moves: erased when
/// the contact, every opportunity of its business and every activity on
/// those opportunities have been unchanged since the cutoff (lost or idle
/// for 24 months). Row alias `t`, `?1` = the cutoff; the sweep ANDs it
/// with `t.created_at < ?1`.
///
/// A contact nobody can read has no business to ask about. It
/// goes only when its "no" is safe without it and the business the log names
/// has been still; else it stays, and holds every message, until a person has
/// decided.
pub const CONTACT_RETENTION_WHERE: &str = concat!(
    "t.updated_at < ?1 AND CASE WHEN ",
    no_going_by_in_sql!(),
    " THEN ",
    may_go_unread_in_sql!(),
    " ELSE NOT EXISTS (SELECT 1 FROM crm_crm_opportunity o
      WHERE json_extract(o.data, '$.business') = json_extract(t.data, '$.business')
        AND o.updated_at >= ?1)
  AND NOT EXISTS (SELECT 1 FROM crm_crm_activity a
      JOIN crm_crm_opportunity o ON +o.id = json_extract(a.data, '$.opportunity')
      WHERE json_extract(o.data, '$.business') = json_extract(t.data, '$.business')
        AND a.updated_at >= ?1) END"
);

/// The indexes of [`suspect_in_sql`]: empty on a sound site.
///
/// **When the condition changes, the name changes with it** (`..._suspect_2`)
/// and the old one is dropped here: `IF NOT EXISTS` leaves an old site its old
/// index, the question no longer goes through it, and every message is slow
/// again without a word.
pub(crate) const SUSPECTS: &str = concat!(
    "CREATE INDEX IF NOT EXISTS crm_crm_business_suspect ON crm_crm_business (id) WHERE ",
    suspect_in_sql!(),
    ";
     CREATE INDEX IF NOT EXISTS crm_crm_contact_suspect ON crm_crm_contact (id) WHERE ",
    suspect_in_sql!(),
    ";"
);

/// The same of a value read into a record's type.
pub(crate) fn odd_is_no<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::Null => false,
        Value::Bool(no) => no,
        Value::Number(n) => n.as_f64() != Some(0.0),
        _ => true,
    })
}

/// A business or a contact whose stored text is no JSON, or no record to go by
/// ([`no_going_by_in_sql`]): what it said, a "no" among it, can't be known, nor
/// whose number it closed. So nobody
/// is written to until a person has written it anew or deleted it. An object
/// that lacks things is read: what is missing says nothing.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Unreadable {
    /// The record's type, to delete it by.
    pub kind: &'static str,
    pub id: String,
    pub version: i64,
    /// When it was made: the name is lost with the rest.
    pub created_at: String,
}

/// Why nothing goes out while there is an [`Unreadable`].
pub(crate) const UNREADABLE: &str = "unreadable_no";

/// Which they are, oldest first.
const WHO_IS: &str = concat!(
    "SELECT 1, id, version, created_at FROM crm_crm_business WHERE ",
    suspect_in_sql!(),
    " AND ",
    no_going_by_in_sql!(),
    " UNION ALL
             SELECT 0, id, version, created_at FROM crm_crm_contact WHERE ",
    suspect_in_sql!(),
    " AND ",
    no_going_by_in_sql!(),
    " ORDER BY 4, 2"
);

pub(crate) async fn unreadable(
    conn: &mut SqliteConnection,
) -> Result<Vec<Unreadable>, CommandError> {
    let rows: Vec<(bool, String, i64, String)> = sqlx::query_as(WHO_IS)
        .fetch_all(conn)
        .await
        .map_err(other)?;
    let row = |(business, id, version, created_at)| Unreadable {
        kind: if business {
            Business::TYPE
        } else {
            Contact::TYPE
        },
        id,
        version,
        created_at,
    };
    Ok(rows.into_iter().map(row).collect())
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

/// [`known`], or refused with [`UNREADABLE`].
pub(crate) async fn closed(conn: &mut SqliteConnection) -> Result<Closed, CommandError> {
    let why = "a record that can't be read may hold a no".to_owned();
    let no = || CommandError::Invalid(FieldErrors::root(UNREADABLE, why));
    known(conn).await?.ok_or_else(no)
}

/// What is closed to contact; `None` while there is an [`Unreadable`]: every
/// message asks here, so none goes out.
pub(crate) async fn known(conn: &mut SqliteConnection) -> Result<Option<Closed>, CommandError> {
    if !unreadable(conn).await?.is_empty() {
        return Ok(None);
    }
    let rows: Vec<(Option<String>, bool, Option<String>)> = sqlx::query_as(
        // Compared and cast in SQL, so a row with an odd value in it is still
        // read.
        concat!(
            "SELECT id, ",
            no_in_sql!(),
            ", CAST(json_extract(data, '$.phone') AS TEXT) FROM crm_crm_business
             UNION ALL
             SELECT CAST(json_extract(data, '$.business') AS TEXT), ",
            no_in_sql!(),
            ", CAST(json_extract(data, '$.phone') AS TEXT) FROM crm_crm_contact"
        ),
    )
    .fetch_all(conn)
    .await
    .map_err(other)?;
    let mut businesses: HashSet<String> = rows
        .iter()
        .filter(|r| r.1)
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
    for (business, _, phone) in &rows {
        let phone = phone.as_deref().unwrap_or_default();
        if number_keys(phone).iter().any(|k| said.contains(k)) {
            businesses.extend(business.clone());
        }
    }
    // The twins' own numbers too, without closing anyone further.
    let numbers = numbers_of(&businesses);
    Ok(Some(Closed {
        businesses,
        numbers,
    }))
}

/// Why the business with this id is closed to contact, if it is: it, or a
/// number of its, said no, or a "no" somewhere can't be read.
pub(crate) async fn business_said_no(
    conn: &mut SqliteConnection,
    business: &str,
) -> Result<Option<&'static str>, CommandError> {
    Ok(match known(conn).await? {
        None => Some(UNREADABLE),
        Some(closed) if closed.businesses.contains(business) => Some("do_not_contact"),
        Some(_) => None,
    })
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
        let mut ids: Vec<String> = closed(read.conn()).await?.businesses.into_iter().collect();
        ids.sort();
        Ok(json!({ "businesses": ids }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::sdk::sqlx::Connection;

    /// The very question asked before each message must not read every record.
    #[tokio::test]
    async fn the_question_goes_through_the_indexes() {
        let mut conn = SqliteConnection::connect("sqlite::memory:").await.unwrap();
        for table in ["crm_crm_business", "crm_crm_contact"] {
            let sql = format!(
                "CREATE TABLE {table} (id TEXT PRIMARY KEY, data TEXT, version INTEGER, created_at TEXT)"
            );
            let made = sqlx::query(sqlx::AssertSqlSafe(sql));
            made.execute(&mut conn).await.unwrap();
        }
        sqlx::raw_sql(SUSPECTS).execute(&mut conn).await.unwrap();
        let ask = sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {WHO_IS}"));
        let plan: Vec<(i64, i64, i64, String)> =
            sqlx::query_as(ask).fetch_all(&mut conn).await.unwrap();
        let reads: Vec<&str> = plan
            .iter()
            .map(|p| p.3.as_str())
            .filter(|p| p.contains("crm_crm_"))
            .collect();
        assert_eq!(reads.len(), 2, "{plan:?}");
        assert!(reads.iter().all(|r| r.contains("_suspect")), "{plan:?}");
    }
}
