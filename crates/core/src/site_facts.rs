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
    /// The base language.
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

/// The operator's own billing (the wallet, plans, module purchases) and the
/// building ledger count whole rials only (ADR 0609): on a site whose
/// currency is not rial they are closed, not converted. The currency rule
/// answers before any provider is asked.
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

/// The four rows in one query. Each is read as its own reader in
/// [`crate::settings`] reads it.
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
