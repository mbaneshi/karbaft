//! The ledger of public demos: one [`Demo`] per trade, written by the
//! operator. A demo's address is one of our own hosts, `<name>.<zone>` under
//! the control room's `control_room.provision_zone`, over https. A site the
//! demo-request flow made for a prospect is never listed.
//!
//! The control room's check (in the server) writes its result through
//! `fleet_demo.update` with cause [`CHECK_CAUSE`]; only those writes reach
//! `fleet_demo_check`, the side table the public door reads. Every other
//! write has its result fields replaced by the check's last ones. A result
//! belongs to the address it was taken from, so a new address clears it.

use karb_core::sdk::{Ctx, Entity, FieldErrors, SqliteConnection, Value, anyhow, sqlx, sqlx::Row};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `event_log.cause` of the check's writes.
pub const CHECK_CAUSE: &str = "fleet:demo-check";

/// The check's last word on a listed demo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["بررسی نشده", "سالم", "از کار افتاده"]))]
pub enum CheckResult {
    #[default]
    Never,
    Up,
    Down,
}

/// Why the last check did not pass, as written in [`Demo::failed`].
pub mod code {
    /// The address is not one of our own hosts.
    pub const ADDRESS: &str = "address";
    /// The site was made for a prospect or a customer.
    pub const PROSPECT: &str = "prospect";
    pub const UNREACHABLE: &str = "unreachable";
    /// Not answered within the time limit.
    pub const SLOW: &str = "slow";
    /// The front page answered other than 200.
    pub const STATUS: &str = "status";
    /// More than the check reads, so not all of it was seen.
    pub const TOO_LARGE: &str = "too_large";
    /// No do-not-index signal.
    pub const NOINDEX: &str = "noindex";
    /// No sample line.
    pub const STRIP: &str = "strip";
    /// A telephone link on the page.
    pub const PHONE: &str = "phone";
    /// Neither says it keeps no visitor data nor links a working privacy page.
    pub const PRIVACY: &str = "privacy";
    /// A link on the same host that does not work, or more links than are read.
    pub const LINKS: &str = "links";

    pub const ALL: [&str; 11] = [
        ADDRESS,
        PROSPECT,
        UNREACHABLE,
        SLOW,
        STATUS,
        TOO_LARGE,
        NOINDEX,
        STRIP,
        PHONE,
        PRIVACY,
        LINKS,
    ];

    /// What the operator is told for a code: what is wrong and what to do.
    pub fn advice(code: &str) -> &'static str {
        match code {
            ADDRESS => "نشانی بیرون از دامنهٔ ماست؛ نشانی نمونه را درست کنید.",
            PROSPECT => "این سایت برای مشتری ساخته شده است؛ نشانی یک سایت نمونه را بدهید.",
            UNREACHABLE => "سایت پاسخ نداد؛ روشن بودن سایت و درستی نشانی را بررسی کنید.",
            SLOW => "سایت دیر پاسخ داد؛ وضعیت سرور آن را بررسی کنید.",
            STATUS => "صفحهٔ اول سایت خطا داد؛ سایت را باز کنید و خطا را برطرف کنید.",
            TOO_LARGE => "صفحهٔ اول بیش از اندازه بزرگ است؛ آن را سبک‌تر کنید.",
            NOINDEX => {
                "جلوی نمایه‌شدن سایت در موتورهای جست‌وجو گرفته نشده است؛ «نمونه» بودن سایت را بررسی کنید."
            }
            STRIP => "نوار «نمونه» در صفحهٔ اول نیست؛ «نمونه» بودن سایت را بررسی کنید.",
            PHONE => "صفحهٔ اول پیوند تلفن دارد؛ آن را بردارید.",
            PRIVACY => {
                "در تنظیمات همان سایت «نمونهٔ عمومی» را روشن کنید، یا صفحهٔ حریم خصوصی بسازید و در صفحهٔ اول پیوند دهید."
            }
            LINKS => {
                "پیوندی در صفحهٔ اول کار نمی‌کند یا پیوندها بیش از اندازه‌اند؛ آن‌ها را بررسی کنید."
            }
            _ => "",
        }
    }
}

/// One public demo of a trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["trade", "title", "address", "still", "listed", "check_result", "advice", "checked_at"],
    "x-icon" = "database",
    "x-section" = "audience",
    "x-description" = "نمونه‌سایت‌های همگانی هر صنف، در نشانی /demo/<صنف>."
))]
pub struct Demo {
    #[schemars(
        length(min = 1, max = 40),
        extend("x-label" = "کلید صنف", "x-widget" = "text", "x-hint" = "حروف کوچک انگلیسی و خط تیره؛ مثلاً dental")
    )]
    pub trade: String,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[schemars(
        length(min = 1, max = 270),
        extend("x-label" = "نشانی نمونه", "x-widget" = "text", "x-hint" = "مثلاً https://dental.karbaft.ir")
    )]
    pub address: String,
    #[serde(default)]
    #[schemars(
        regex(pattern = "^[0-9A-Za-z-]{1,64}$"),
        extend("x-label" = "تصویر ثابت", "x-widget" = "image_file", "x-hint" = "وقتی نمونه در دسترس نیست نشان داده می‌شود.")
    )]
    pub still: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "نمایش همگانی"))]
    pub listed: bool,
    #[serde(default)]
    #[schemars(extend("readOnly" = true, "x-label" = "نتیجهٔ آخرین بررسی", "x-hint" = "خودکار پر می‌شود."))]
    pub check_result: CheckResult,
    /// Codes of [`code`], space separated; empty after a passed check.
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "کدهای رد", "x-hidden" = true))]
    pub failed: String,
    /// [`code::advice`] of each code in `failed`, one per line.
    #[serde(default)]
    #[schemars(
        length(max = 2000),
        extend("x-label" = "دلیل رد و کار لازم", "x-widget" = "textarea", "readOnly" = true, "x-hint" = "خودکار پر می‌شود؛ خالی یعنی ایرادی پیدا نشده است.")
    )]
    pub advice: String,
    #[serde(default)]
    #[schemars(length(max = 40), extend("readOnly" = true, "x-label" = "زمان آخرین بررسی", "x-widget" = "datetime"))]
    pub checked_at: Option<String>,
    /// Checks failed in a row.
    #[serde(default)]
    #[schemars(extend("x-label" = "خطاهای پیاپی", "x-hidden" = true))]
    pub failures: u32,
}

/// A write of a demo that names a host this site may not list.
#[derive(Debug)]
pub struct DemoRefused(pub FieldErrors);

impl std::fmt::Display for DemoRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "demo refused: {:?}", self.0)
    }
}

impl std::error::Error for DemoRefused {}

fn refused(field: &str, code: &str, message: &str) -> anyhow::Error {
    let mut e = FieldErrors::default();
    e.insert(
        format!("/data/{field}"),
        code.to_owned(),
        message.to_owned(),
    );
    anyhow::Error::new(DemoRefused(e))
}

/// One DNS label: `[a-z0-9-]`, 1 to 63, no `-` at either end.
fn label_ok(l: &str) -> bool {
    !l.is_empty()
        && l.len() <= 63
        && !l.starts_with('-')
        && !l.ends_with('-')
        && l.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The host of `address` when it is exactly `https://<dns name>` (one final
/// `/` allowed). Read as text, not parsed: userinfo, a port, a path, a query,
/// an escape or a capital letter each fail the label rule.
fn https_host(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("https://")?;
    let host = rest.strip_suffix('/').unwrap_or(rest);
    (host.len() <= 253 && host.split('.').count() >= 3 && host.split('.').all(label_ok))
        .then_some(host)
}

/// The host of `address` when it is one of our own: `<one label>.<zone>`.
pub fn own_host<'a>(address: &'a str, zone: &str) -> Option<&'a str> {
    let host = https_host(address)?;
    let name = host.strip_suffix(zone)?.strip_suffix('.')?;
    label_ok(name).then_some(host)
}

/// The control room's `control_room.provision_zone`, as saved.
pub async fn provision_zone(conn: &mut SqliteConnection) -> anyhow::Result<Option<String>> {
    let zone: Option<Option<String>> = sqlx::query_scalar(
        "SELECT json_extract(value, '$.provision_zone') FROM settings WHERE \"group\" = 'control_room'",
    )
    .fetch_optional(conn)
    .await?;
    Ok(zone.flatten())
}

/// Whether `host` is a site of the demo-request flow or a customer's: any
/// site request of that name, or any customer site of that id or domain.
pub async fn made_for_a_prospect(conn: &mut SqliteConnection, host: &str) -> anyhow::Result<bool> {
    let name = host.split('.').next().unwrap_or_default();
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM fleet_fleet_site_request
                        WHERE json_extract(data, '$.site') = ?1)
             OR EXISTS(SELECT 1 FROM fleet_fleet_customer_site
                        WHERE lower(json_extract(data, '$.site_id')) = ?1
                           OR rtrim(lower(trim(json_extract(data, '$.domain'))), './')
                              IN (?2, 'https://' || ?2))",
    )
    .bind(name)
    .bind(host)
    .fetch_one(conn)
    .await?;
    Ok(found)
}

/// The rules that need the database. A listed demo needs a set zone and a
/// host that is nobody's prospect; a set zone binds unlisted rows too.
async fn allowed(conn: &mut SqliteConnection, data: &Value) -> anyhow::Result<()> {
    let address = data["address"].as_str().unwrap_or_default();
    let listed = data["listed"] == true;
    let Some(zone) = provision_zone(conn).await? else {
        return if listed {
            Err(refused(
                "listed",
                "zone",
                "set control_room.provision_zone before listing a demo",
            ))
        } else {
            Ok(())
        };
    };
    let Some(host) = own_host(address, &zone) else {
        return Err(refused(
            "address",
            "zone",
            "the address must be https://<name>.<provision zone>",
        ));
    };
    if listed && made_for_a_prospect(conn, host).await? {
        return Err(refused(
            "address",
            "prospect",
            "a site made for a prospect or a customer is not listed",
        ));
    }
    Ok(())
}

/// Copies the check's result to the table the door reads.
async fn keep_result(conn: &mut SqliteConnection, id: &str, data: &Value) -> anyhow::Result<()> {
    let s = |k: &str| data[k].as_str().unwrap_or_default();
    sqlx::query(
        "INSERT INTO fleet_demo_check
           (demo_id, address, result, failed, advice, failures, checked_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(demo_id) DO UPDATE SET address = excluded.address,
           result = excluded.result, failed = excluded.failed, advice = excluded.advice,
           failures = excluded.failures, checked_at = excluded.checked_at",
    )
    .bind(id)
    .bind(s("address"))
    .bind(s("check_result"))
    .bind(s("failed"))
    .bind(s("advice"))
    .bind(data["failures"].as_i64().unwrap_or_default())
    .bind(s("checked_at"))
    .execute(conn)
    .await?;
    Ok(())
}

/// Only the check writes its fields: after any other write the row holds the
/// last result of its address, or none. A result of another address is
/// dropped, so going back to it does not bring it back.
async fn restore_result(conn: &mut SqliteConnection, id: &str, data: &Value) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM fleet_demo_check WHERE demo_id = ?1 AND address <> ?2")
        .bind(id)
        .bind(data["address"].as_str().unwrap_or_default())
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE fleet_fleet_demo SET data = json_set(data,
           '$.check_result', COALESCE(c.result, 'never'),
           '$.failed', COALESCE(c.failed, ''),
           '$.advice', COALESCE(c.advice, ''),
           '$.checked_at', c.checked_at,
           '$.failures', COALESCE(c.failures, 0))
         FROM (SELECT 1) LEFT JOIN fleet_demo_check c ON c.demo_id = ?1
         WHERE id = ?1",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

impl Entity for Demo {
    const TYPE: &'static str = "fleet_demo";
    const LABEL: &'static str = "نمونه‌سایت";
    const LABEL_PLURAL: &'static str = "نمونه‌سایت‌ها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "trade",
        "title",
        "address",
        "still",
        "listed",
        "check_result",
        "failed",
        "advice",
        "checked_at",
        "failures",
    ];

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        allowed(tx, data).await?;
        restore_result(tx, id, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        if ctx.cause.as_deref() == Some(CHECK_CAUSE) {
            keep_result(tx, id, data).await
        } else {
            allowed(tx, data).await?;
            restore_result(tx, id, data).await
        }
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM fleet_demo_check WHERE demo_id = ?")
            .bind(id)
            .execute(tx)
            .await?;
        Ok(())
    }

    fn check(data: &Value) -> Vec<(String, String)> {
        let s = |k: &str| data[k].as_str().unwrap_or_default();
        let trade = s("trade");
        let mut errors = Vec::new();
        if !(trade.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            && !trade.starts_with('-')
            && !trade.ends_with('-'))
        {
            errors.push(("/trade".to_owned(), "pattern".to_owned()));
        }
        if https_host(s("address")).is_none() {
            errors.push(("/address".to_owned(), "pattern".to_owned()));
        }
        if !s("failed")
            .split_whitespace()
            .all(|c| code::ALL.contains(&c))
        {
            errors.push(("/failed".to_owned(), "pattern".to_owned()));
        }
        errors
    }
}

/// Unique trade keys, and the check's results.
pub(crate) const SETUP: &str = "
CREATE UNIQUE INDEX IF NOT EXISTS fleet_fleet_demo_trade_uq
    ON fleet_fleet_demo (json_extract(data, '$.trade'));
CREATE TABLE IF NOT EXISTS fleet_demo_check (
    demo_id TEXT PRIMARY KEY,
    address TEXT NOT NULL,
    result TEXT NOT NULL,
    failed TEXT NOT NULL,
    advice TEXT NOT NULL,
    failures INTEGER NOT NULL,
    checked_at TEXT NOT NULL
);
";

/// What the check last found.
#[derive(Debug, Clone, PartialEq)]
pub struct LastCheck {
    pub address: String,
    pub up: bool,
    pub failures: u32,
    pub checked_at: String,
}

/// A demo with its last check.
#[derive(Debug, Clone, PartialEq)]
pub struct DemoRow {
    pub id: String,
    pub version: i64,
    pub data: Demo,
    pub last: Option<LastCheck>,
}

impl DemoRow {
    /// The last check of the address the row has now.
    pub fn current_check(&self) -> Option<&LastCheck> {
        self.last
            .as_ref()
            .filter(|c| c.address == self.data.address)
    }
}

const SELECT: &str = "SELECT d.id, d.version, d.data, c.address, c.result, c.failures, c.checked_at
    FROM fleet_fleet_demo d LEFT JOIN fleet_demo_check c ON c.demo_id = d.id";

/// A row that does not parse is `None`, never half-read.
fn demo_row(r: &sqlx::sqlite::SqliteRow) -> anyhow::Result<Option<DemoRow>> {
    let Ok(data) = serde_json::from_str(r.try_get("data")?) else {
        return Ok(None);
    };
    let last = match r.try_get::<Option<String>, _>("address")? {
        Some(address) => Some(LastCheck {
            address,
            up: r.try_get::<String, _>("result")? == "up",
            failures: r.try_get::<i64, _>("failures")?.try_into().unwrap_or(0),
            checked_at: r.try_get("checked_at")?,
        }),
        None => None,
    };
    Ok(Some(DemoRow {
        id: r.try_get("id")?,
        version: r.try_get("version")?,
        data,
        last,
    }))
}

/// The demo of one trade.
pub async fn demo_of(conn: &mut SqliteConnection, trade: &str) -> anyhow::Result<Option<DemoRow>> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE json_extract(d.data, '$.trade') = ?"
    )))
    .bind(trade)
    .fetch_optional(conn)
    .await?;
    match row {
        Some(r) => demo_row(&r),
        None => Ok(None),
    }
}

/// Every listed demo, by trade.
pub async fn listed_demos(conn: &mut SqliteConnection) -> anyhow::Result<Vec<DemoRow>> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE json_extract(d.data, '$.listed') = 1
         ORDER BY json_extract(d.data, '$.trade')"
    )))
    .fetch_all(conn)
    .await?;
    let mut out = Vec::new();
    for r in &rows {
        out.extend(demo_row(r)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::own_host;

    #[test]
    fn only_our_own_hosts() {
        for ok in ["https://dental.karbaft.ir", "https://dental.karbaft.ir/"] {
            assert_eq!(
                own_host(ok, "karbaft.ir"),
                Some("dental.karbaft.ir"),
                "{ok}"
            );
        }
        for bad in [
            "http://dental.karbaft.ir",
            "//dental.karbaft.ir",
            "dental.karbaft.ir",
            "HTTPS://dental.karbaft.ir",
            "https://karbaft.ir",
            "https://example.com",
            "https://dental.karbaft.ir.evil.com",
            "https://dentalkarbaft.ir",
            "https://dental.evilkarbaft.ir",
            "https://a.b.karbaft.ir",
            "https://dental.karbaft.ir:443",
            "https://dental.karbaft.ir:8443",
            "https://user@dental.karbaft.ir",
            "https://dental.karbaft.ir@evil.com",
            "https://evil.com/dental.karbaft.ir",
            "https://evil.com#.karbaft.ir",
            "https://evil.com?.karbaft.ir",
            "https://evil.com\\.karbaft.ir",
            "https://evil.com%2f.karbaft.ir",
            "https://dental.karbaft.ir/path",
            "https://dental.karbaft.ir?next=x",
            "https://dental.karbaft.ir.",
            "https://dental.karbaft.ir//",
            "https://-dental.karbaft.ir",
            "https://Dental.karbaft.ir",
            "https://dental。karbaft.ir",
            " https://dental.karbaft.ir",
            "https://dental.karbaft.ir\n",
        ] {
            assert_eq!(own_host(bad, "karbaft.ir"), None, "{bad:?}");
        }
    }
}
