//! What the program knows about the site: read once, then asked without the
//! database. Its own file, so that `settings` can use it and stay a leaf of it.

use crate::command::{CommandError, FieldErrors};
use crate::money::Currency;
use crate::text::Lang;
use crate::types::phone::{Country, local_mobile};
use anyhow::{Context, anyhow};
use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    country: Option<Country>,
    pub currency: Currency,
    zone: Option<chrono_tz::Tz>,
    pub lang: Lang,
    /// Whether a confirmation or reminder is worth queueing.
    pub messages: bool,
    /// The name the owner wrote; `None` until one is written.
    pub name: Option<String>,
    /// The id of the picture that is the site's logo; `None` without one.
    pub logo: Option<String>,
    /// The site's full address, the config's `base_url`; `None` where no
    /// server handed it over (a command line, a test).
    pub address: Option<String>,
    /// Whether the site is a sample, as the server found it at start.
    pub sample: bool,
    /// The second languages a visitor can read a whole site in; [`Self::lang`]
    /// is not among them.
    pub languages: Vec<Lang>,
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
const OLD_GROUPS: [(&str, &str); 7] = [
    ("fleet", "control_room"),
    ("work", "task_rules"),
    ("pages", "theme"),
    ("pages", "header"),
    ("pages", "site"),
    ("pages", "chrome"),
    ("pages", "phone"),
];

/// Whether `group` is `module`'s to declare; what it declares, it reads.
pub(crate) fn group_is_of(module: &str, group: &str) -> bool {
    let rest = group.strip_prefix(module);
    let own = !module.is_empty() && rest.is_some_and(|r| r.is_empty() || r.starts_with('_'));
    own || OLD_GROUPS.contains(&(module, group))
}

/// The name a site shows while its owner has written none.
pub(crate) const UNWRITTEN_NAME: &str = "سایت من";

/// What the host knows of a site and its database does not, by database file.
static HOSTS: Mutex<BTreeMap<String, (String, bool)>> = Mutex::new(BTreeMap::new());

const FILE: &str = "SELECT file FROM pragma_database_list WHERE name = 'main'";

/// The server says at start where this site is and whether it is a sample.
pub async fn hand_over(pool: &SqlitePool, address: &str, sample: bool) -> anyhow::Result<()> {
    let file: String = sqlx::query_scalar(FILE).fetch_one(pool).await?;
    let facts = (address.to_owned(), sample);
    HOSTS
        .lock()
        .map_err(|_| anyhow!("host facts"))?
        .insert(file, facts);
    Ok(())
}

/// The rows and the file's name, each read as its own reader reads it.
macro_rules! facts {
    ($ready:literal) => {
        concat!(
            r#"
    SELECT "group", value FROM settings
    WHERE "group" IN ('country', 'currency', 'timezone', 'languages', 'site')
    UNION ALL"#,
            $ready,
            r#"
    SELECT 'file', file FROM pragma_database_list WHERE name = 'main'"#
        )
    };
}

/// With the ready languages, in one query. A language is ready when the home
/// page, the site's name and the menu and footer are published in it.
const FACTS: &str = facts!(
    r#"
    SELECT 'ready', t.lang FROM translation t JOIN site_page p ON p.id = t.target_id
    WHERE t.target_type = 'page' AND t.published = 1
      AND CASE WHEN json_valid(p.data)
          THEN json_extract(p.data, '$.slug') = 'home' AND json_extract(p.data, '$.published') = 1 END
      AND (SELECT count(*) FROM translation s WHERE s.lang = t.lang AND s.published = 1
           AND s.target_type = 'settings' AND s.target_id IN ('site', 'chrome')) = 2
    UNION ALL"#
);

/// The same without them, for a site whose translations cannot be read.
const FACTS_ALONE: &str = facts!("");

pub(crate) async fn site_in(conn: &mut SqliteConnection) -> anyhow::Result<Site> {
    let rows: Vec<(String, String)> = match sqlx::query_as(FACTS).fetch_all(&mut *conn).await {
        Ok(rows) => rows,
        Err(e) => {
            // What fails there leaves the site without a second language, as
            // the pages do; what fails here too is the caller's to know.
            let alone = sqlx::query_as(FACTS_ALONE).fetch_all(conn).await?;
            tracing::warn!(error = %e, "the ready languages could not be read; none is");
            alone
        }
    };
    let row = |group: &str| rows.iter().find(|(g, _)| g == group).map(|(_, v)| v);
    let json = |group: &str| row(group).and_then(|v| serde_json::from_str::<Value>(v).ok());
    let country = json("country").unwrap_or_default();
    let zone = row("timezone").map(|v| serde_json::from_str::<Value>(v));
    let languages = json("languages").unwrap_or_default();
    let ready = |lang: &Lang| rows.iter().any(|(g, v)| g == "ready" && v == lang.as_str());
    let written = json("site").unwrap_or_default();
    let name = written["name"].as_str().map(|n| n.trim().to_owned());
    let logo = written["logo_file"].as_str().filter(|id| !id.is_empty());
    let host = match row("file") {
        Some(file) => {
            let all = HOSTS.lock().map_err(|_| anyhow!("host facts"))?;
            all.get(file).cloned()
        }
        None => None,
    };
    // With a base it does not know the site has no other language either.
    let base = match &languages["base"] {
        Value::Null => Some(Lang::default()),
        base => serde_json::from_value(base.clone()).ok(),
    };
    let enabled: Vec<Lang> = match base {
        Some(_) => serde_json::from_value(languages["enabled"].clone()).unwrap_or_default(),
        None => Vec::new(),
    };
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
        lang: base.unwrap_or_default(),
        messages: row("country").is_none() || country["sms"] == true,
        name: name.filter(|n| !n.is_empty() && n != UNWRITTEN_NAME),
        logo: logo.map(str::to_owned),
        sample: host.as_ref().is_some_and(|h| h.1),
        address: host.map(|h| h.0),
        languages: enabled.into_iter().filter(ready).collect(),
    })
}
