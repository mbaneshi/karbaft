//! What the program knows about the site: read once, then asked without the
//! database. Its own file, so that `settings` can use it and stay a leaf of it.

use crate::command::{CommandError, FieldErrors};
use crate::money::Currency;
use crate::text::Lang;
use crate::types::phone::{Country, local_mobile};
use anyhow::Context;
use serde_json::Value;
use sqlx::SqliteConnection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    country: Option<Country>,
    pub currency: Currency,
    zone: Option<chrono_tz::Tz>,
    pub lang: Lang,
    /// Whether a confirmation or reminder is worth queueing.
    pub messages: bool,
}

impl Site {
    /// A broken stored fact fails only whoever asks for it.
    pub fn country(&self) -> anyhow::Result<Country> {
        self.country.context("unknown stored country")
    }

    pub fn zone(&self) -> anyhow::Result<chrono_tz::Tz> {
        self.zone.context("the stored zone")
    }

    /// [`local_mobile`] under the site's country.
    pub fn mobile(&self, s: &str) -> anyhow::Result<Option<String>> {
        Ok(local_mobile(s, self.country()?))
    }

    pub fn ensure_rial(&self) -> Result<(), CommandError> {
        rial_only(self.currency)
    }
}

/// The operator's own billing and the building ledger count whole rials only
/// (ADR 0609): elsewhere they are closed, before any provider is asked.
pub(crate) fn rial_only(currency: Currency) -> Result<(), CommandError> {
    if currency == Currency::IRR {
        return Ok(());
    }
    Err(CommandError::Invalid(FieldErrors::root(
        "currency_closed",
        "this is open only on a site that counts in rial: the wallet, plans, \
         module purchases and building charges are closed on any other currency"
            .to_owned(),
    )))
}

/// The site's time zone: what a record that names none of its own is read in.
pub async fn zone_in(conn: &mut SqliteConnection) -> anyhow::Result<chrono_tz::Tz> {
    let row: Option<String> = sqlx::query_scalar(
        r#"SELECT json_extract(value, '$.name') FROM settings WHERE "group" = 'timezone'"#,
    )
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row
        .and_then(|z| z.parse().ok())
        .unwrap_or(chrono_tz::Asia::Tehran))
}

pub(crate) async fn country_row(conn: &mut SqliteConnection) -> anyhow::Result<Option<Value>> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'country'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.map(|v| serde_json::from_str(&v).unwrap_or_default()))
}

pub async fn country_in(conn: &mut SqliteConnection) -> anyhow::Result<Country> {
    Ok(match country_row(conn).await? {
        Some(v) => serde_json::from_value(v["code"].clone()).context("unknown stored country")?,
        None => Country::Ir,
    })
}

pub(crate) async fn stored_currency(
    conn: &mut SqliteConnection,
) -> anyhow::Result<Option<Currency>> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'currency'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<Value>(&v).ok())
        .and_then(|v| v["code"].as_str()?.parse().ok()))
}

/// The site's currency: the stored one, rial while there is no row.
pub async fn currency_in(conn: &mut SqliteConnection) -> anyhow::Result<Currency> {
    Ok(stored_currency(conn).await?.unwrap_or(Currency::IRR))
}

/// [`local_mobile`] under the site's country.
pub async fn mobile_in(conn: &mut SqliteConnection, s: &str) -> anyhow::Result<Option<String>> {
    Ok(local_mobile(s, country_in(conn).await?))
}

/// Whether a confirmation or reminder is worth queueing: an Iranian site always
/// queues; elsewhere a site without a provider queues nothing.
pub async fn messages_go_out(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    Ok(country_row(conn).await?.is_none_or(|v| v["sms"] == true))
}

/// Stored names that are not their module's id: a live site's name never changes.
const OLD_GROUPS: [(&str, &str); 1] = [("work", "task_rules")];

/// Whether `group` is `module`'s to declare and read.
pub(crate) fn group_is_of(module: &str, group: &str) -> bool {
    let rest = group.strip_prefix(module);
    let own = !module.is_empty() && rest.is_some_and(|r| r.is_empty() || r.starts_with('_'));
    own || OLD_GROUPS.contains(&(module, group))
}

/// Leaves out, and names in the log, the top-level keys of `v` that `schema`
/// does not know.
pub(crate) fn leave_out_unknown(group: &str, schema: &Value, v: &mut Value) {
    if let (Some(known), Value::Object(o)) = (schema["properties"].as_object(), v) {
        o.retain(|k, _| known.contains_key(k) || warn_left_out(group, k));
    }
}

fn warn_left_out(group: &str, key: &str) -> bool {
    tracing::warn!(group, key, "unknown stored setting left out");
    false
}

/// The four rows in one query, each read as its reader in [`crate::settings`].
pub(crate) async fn site_in(conn: &mut SqliteConnection) -> anyhow::Result<Site> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        r#"SELECT "group", value FROM settings
           WHERE "group" IN ('country', 'currency', 'timezone', 'languages')"#,
    )
    .fetch_all(conn)
    .await?;
    let row = |group: &str| rows.iter().find(|(g, _)| g == group).map(|(_, v)| v);
    let json = |group: &str| row(group).and_then(|v| serde_json::from_str::<Value>(v).ok());
    let country = json("country").unwrap_or_default();
    let zone = row("timezone").map(|v| serde_json::from_str::<Value>(v));
    Ok(Site {
        country: match row("country") {
            Some(_) => serde_json::from_value(country["code"].clone()).ok(),
            None => Some(Country::Ir),
        },
        currency: json("currency")
            .and_then(|v| v["code"].as_str()?.parse().ok())
            .unwrap_or(Currency::IRR),
        zone: match zone {
            Some(Err(_)) => None,
            v => Some(
                (v.and_then(Result::ok))
                    .and_then(|v| v["name"].as_str()?.parse().ok())
                    .unwrap_or(chrono_tz::Asia::Tehran),
            ),
        },
        lang: json("languages")
            .and_then(|v| serde_json::from_value(v.get("base")?.clone()).ok())
            .unwrap_or_default(),
        messages: row("country").is_none() || country["sms"] == true,
    })
}
