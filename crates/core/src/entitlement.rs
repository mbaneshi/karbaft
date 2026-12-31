//! What a site is entitled to (`site_entitlement`), and the gate the module
//! registry asks ([`crate::module::Entitlements`]).
//!
//! A feature is a key such as `module:shop` or `shop.checkout`
//! ([`is_feature_key`]); a module's is `module:<id>`. A gate is built with
//! the keys something asks it about ([`crate::module::module_features`]), and
//! only those are sold or granted. A feature is gated only where the
//! operator's price list holds the unit `feature:<key>`: capability = that
//! name, unit = the period (`30d` or `365d`), `rial_per_unit` = the amount for
//! the period; one period per feature. Every other feature is free. A feature is entitled while one of its rows has started, has not
//! ended and is not revoked. A row seen past its end is closed (`ended_at`)
//! and never counts again, whatever the clock says later. A clock set back
//! does not move the gate's time back ([`Floor`]). No entitlement ending
//! deletes any data.

use crate::auth::{Actor, ActorKind};
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::ids::IdGen;
use crate::module::{Entitled, Entitlements, ModuleRegistry, module_feature};
use crate::notify;
use crate::wallet::{self, PriceList, WalletError};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::Instant;

/// The owner is told this long before an entitlement ends, and from then on
/// may pay for the next period.
pub const ALERT_DAYS: i64 = 3;
/// The command the daily job runs.
pub const EXPIRE_COMMAND: &str = "entitlement.expire";
/// The permission that job holds.
pub const SYSTEM_PERMISSION: &str = "entitlement:system";
/// The permission of `entitlement.grant`; only the System actor may use it.
pub const GRANT_PERMISSION: &str = "entitlement:grant";

/// A feature key: two or more lowercase words joined by `.` or `:`.
pub fn is_feature_key(key: &str) -> bool {
    let word = |w: &str| {
        w.starts_with(|c: char| c.is_ascii_lowercase())
            && w.bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
    };
    key.len() <= 64 && key.contains(['.', ':']) && key.split(['.', ':']).all(word)
}

/// One feature on sale: the price list's unit and amount for it.
struct Offer {
    unit: String,
    rial: i64,
}

impl Offer {
    fn days(&self) -> Option<i64> {
        crate::wallet::period_days(&self.unit)
    }
}

fn unit_name(feature: &str) -> String {
    format!("feature:{feature}")
}

/// The list's `feature:` lines that name none of `known`.
pub fn unsold(list: &PriceList, known: &BTreeSet<String>) -> Vec<String> {
    let names = list.units.iter().map(|u| &u.capability);
    names
        .filter(|c| {
            c.strip_prefix("feature:")
                .is_some_and(|f| !known.contains(f))
        })
        .cloned()
        .collect()
}

/// Every feature the list sells is one of `known`.
pub fn check_sold(list: &PriceList, known: &BTreeSet<String>) -> anyhow::Result<()> {
    if let Some(name) = unsold(list, known).first() {
        anyhow::bail!("units: {name}: this build has no such feature to sell");
    }
    Ok(())
}

/// The `ref` of the revoked rows that record something without entitling the
/// site: the upgrade's marks of modules that were off (`off-unchecked` until
/// looked at), and the operator's word that such a module is to be sold.
/// Only `was-here`, a module that held rows, also lets the owner read.
const OFF_UNCHECKED: &str = "off-unchecked";
const OFF_AT_UPGRADE: &str = "off-at-upgrade";
const WAS_HERE: &str = "was-here";
const SELL_CHOSEN: &str = "sell-chosen";

/// Settles the upgrade's marks, once each: a module whose tables hold a row
/// was here.
pub(crate) async fn settle_marks(pool: &SqlitePool) -> sqlx::Result<()> {
    let marks: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, feature FROM site_entitlement WHERE ref = ?")
            .bind(OFF_UNCHECKED)
            .fetch_all(pool)
            .await?;
    for (id, feature) in marks {
        let prefix = format!("{}_", feature.trim_start_matches("module:"));
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'table'
             AND substr(name, 1, length(?1)) = ?1",
        )
        .bind(&prefix)
        .fetch_all(pool)
        .await?;
        let mut mark = OFF_AT_UPGRADE;
        for table in tables {
            let sql = format!(
                "SELECT EXISTS (SELECT 1 FROM \"{}\")",
                table.replace('"', "\"\"")
            );
            let held: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .fetch_one(pool)
                .await?;
            if held {
                mark = WAS_HERE;
                break;
            }
        }
        sqlx::query("UPDATE site_entitlement SET ref = ? WHERE id = ?")
            .bind(mark)
            .bind(id)
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Modules that were off at the upgrade and that nobody has given to the site
/// or said to sell: a price from the config file does not apply to them.
pub async fn held_back(pool: &SqlitePool) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT DISTINCT substr(m.feature, 8) FROM site_entitlement m
         WHERE m.ref IN (?1, ?2, ?3) AND NOT EXISTS
           (SELECT 1 FROM site_entitlement e WHERE e.feature = m.feature
              AND e.ref NOT IN (?1, ?2, ?3))
         ORDER BY 1",
    )
    .bind(OFF_UNCHECKED)
    .bind(OFF_AT_UPGRADE)
    .bind(WAS_HERE)
    .fetch_all(pool)
    .await
}

/// Modules that are off on this site and that it was never given and never
/// had sold to it, the owner's own switch or the upgrade's mark.
pub async fn off_undecided(pool: &SqlitePool) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT module FROM site_modules WHERE enabled = 0 AND NOT EXISTS
           (SELECT 1 FROM site_entitlement WHERE feature = 'module:' || module
              AND ref NOT IN (?1, ?2, ?3))
         ORDER BY module",
    )
    .bind(OFF_UNCHECKED)
    .bind(OFF_AT_UPGRADE)
    .bind(WAS_HERE)
    .fetch_all(pool)
    .await
}

/// Records that `module` is to be sold to this site (`--off-modules sell`).
pub async fn choose_to_sell(pool: &SqlitePool, module: &str, now: &str) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO site_entitlement (feature, source, ref, starts_at, revoked_at)
         VALUES (?1, 'grant', ?2, ?3, ?3)",
    )
    .bind(module_feature(module))
    .bind(SELL_CHOSEN)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

/// `(feature, starts_at, expires_at, ended_at)` of every row not revoked.
type Held = Vec<(String, String, Option<String>, Option<String>)>;

/// When the last of `feature`'s open rows ends; no end is the far future.
fn last_end(held: &Held, feature: &str) -> Result<Option<DateTime<Utc>>, chrono::ParseError> {
    let mut last = None;
    for (_, _, expires, _) in held.iter().filter(|h| h.0 == feature && h.3.is_none()) {
        let end = match expires {
            Some(e) => DateTime::parse_from_rfc3339(e)?.with_timezone(&Utc),
            None => DateTime::<Utc>::MAX_UTC,
        };
        last = last.max(Some(end));
    }
    Ok(last)
}

async fn held(conn: &mut SqliteConnection) -> sqlx::Result<Held> {
    sqlx::query_as(
        "SELECT feature, starts_at, expires_at, ended_at FROM site_entitlement
         WHERE revoked_at IS NULL",
    )
    .fetch_all(conn)
    .await
}

#[derive(Default)]
struct Snapshot {
    /// By feature key.
    offers: BTreeMap<String, Offer>,
    held: Held,
    /// Every feature any row names.
    ever: BTreeSet<String>,
    /// By feature key: when the operator last took a row back.
    taken: BTreeMap<String, String>,
}

impl Snapshot {
    fn entitled(&self, feature: &str, now: &str) -> Entitled {
        if !self.offers.contains_key(feature) {
            return Entitled::Free;
        }
        let mut expired = false;
        for (_, starts, expires, ended) in self.held.iter().filter(|h| h.0 == feature) {
            if ended.is_some() {
                expired = true;
                continue;
            }
            if starts.as_str() > now {
                continue;
            }
            if expires.as_deref().is_none_or(|e| e > now) {
                return Entitled::Yes;
            }
            expired = true;
        }
        Entitled::No {
            unit: unit_name(feature),
            expired,
        }
    }
}

/// The latest time the gate has seen. A clock set back reads as that time
/// plus what has passed since it was seen, so access neither ends early nor
/// runs longer.
#[derive(Default)]
struct Floor(Option<(DateTime<Utc>, Instant)>);

impl Floor {
    fn read(&mut self, wall: DateTime<Utc>, tick: Instant) -> DateTime<Utc> {
        match self.0 {
            Some((at, since)) if wall < at => {
                at + Duration::from_std(tick - since).unwrap_or_default()
            }
            _ => {
                self.0 = Some((wall, tick));
                wall
            }
        }
    }
}

/// The gate: the price list and the site's rows, read into memory.
/// Why a feature has nothing to sell yet, as the sentence its buyer reads;
/// `None` when it can be sold. The host answers: the kernel does not know
/// what a module's data is.
pub type Unsellable = Box<
    dyn Fn(String) -> Pin<Box<dyn Future<Output = anyhow::Result<Option<String>>> + Send>>
        + Send
        + Sync,
>;

pub struct Gate {
    unsellable: OnceLock<Unsellable>,
    /// The feature keys something asks about.
    known: BTreeSet<String>,
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    /// `[wallet.prices]` of the site config, which wins over the stored list.
    prices: Option<PriceList>,
    snapshot: RwLock<Snapshot>,
    floor: Mutex<Floor>,
}

impl Gate {
    pub fn new(
        pool: SqlitePool,
        clock: Arc<dyn Clock>,
        prices: Option<PriceList>,
        known: BTreeSet<String>,
    ) -> Gate {
        Gate {
            unsellable: OnceLock::new(),
            known,
            pool,
            clock,
            prices,
            snapshot: RwLock::default(),
            floor: Mutex::default(),
        }
    }

    /// Buying, granting and expiring a feature: the gate's own commands.
    pub fn register_commands(gate: &Arc<Gate>, registry: &ModuleRegistry, commands: &mut Commands) {
        let (registry, gate) = (registry.clone(), gate.clone());
        let desk = Desk { registry, gate };
        commands.register(Purchase(desk.clone()));
        commands.register(Grant(desk.clone()));
        commands.register(Expire(desk));
    }

    /// Asked by every purchase. Set once, at start.
    pub fn refuse_sale_when(&self, check: Unsellable) {
        let _ = self.unsellable.set(check);
    }

    /// The time every entitlement is judged at.
    fn now(&self) -> DateTime<Utc> {
        let wall = self.clock.now();
        let mut floor = self.floor.lock().expect("gate floor");
        floor.read(wall, Instant::now())
    }

    /// Raises the floor to the latest event of the log, which outlives a
    /// restart.
    async fn observe(&self) -> anyhow::Result<()> {
        let last: Option<String> = sqlx::query_scalar("SELECT MAX(at) FROM event_log")
            .fetch_one(&self.pool)
            .await?;
        if let Some(last) = last {
            let last = DateTime::parse_from_rfc3339(&last)?.with_timezone(&Utc);
            let mut floor = self.floor.lock().expect("gate floor");
            floor.read(last, Instant::now());
        }
        Ok(())
    }

    /// Closes the rows past their end, on the server's start. The daily
    /// command does the same on its own transaction.
    pub async fn close_ended(&self, ids: Arc<dyn IdGen>) -> anyhow::Result<()> {
        let ctx = Ctx {
            lang: None,
            actor: Actor::system(),
            clock: self.clock.clone(),
            ids,
            cause: None,
        };
        self.observe().await?;
        let now = to_db(self.now());
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        close(&mut tx, &ctx, None, &now)
            .await
            .map_err(anyhow::Error::from)?;
        tx.commit().await?;
        Ok(())
    }

    async fn offers(&self) -> anyhow::Result<BTreeMap<String, Offer>> {
        let (mut list, _) = wallet::prices(&self.pool, self.prices.as_ref()).await?;
        // A line outliving its feature (a rename, a smaller build) sells
        // nothing and does not stop the site.
        let unsold = unsold(&list, &self.known);
        for name in &unsold {
            tracing::warn!(capability = ?name, "price line ignored: no such feature in this build");
        }
        list.units.retain(|u| !unsold.contains(&u.capability));
        // The config file cannot ask; what it may not take stays free.
        if self.prices.is_some() {
            let held: BTreeSet<String> = held_back(&self.pool)
                .await?
                .iter()
                .map(|m| unit_name(&module_feature(m)))
                .collect();
            list.units.retain(|u| !held.contains(&u.capability));
        }
        list.validate()?;
        let units = list.units.into_iter();
        Ok(units
            .filter_map(|u| {
                let feature = u.capability.strip_prefix("feature:")?;
                let offer = Offer {
                    unit: u.unit,
                    rial: u.rial_per_unit,
                };
                Some((feature.to_owned(), offer))
            })
            .collect())
    }
}

#[async_trait]
impl Entitlements for Gate {
    fn config_prices(&self) -> Option<PriceList> {
        self.prices.clone()
    }

    fn ever_held(&self, feature: &str) -> bool {
        let s = self.snapshot.read().expect("gate lock");
        s.ever.contains(feature)
    }

    fn entitled(&self, feature: &str) -> Entitled {
        let now = to_db(self.now());
        let s = self.snapshot.read().expect("gate lock");
        s.entitled(feature, &now)
    }

    fn ended_at(&self, feature: &str) -> Option<String> {
        let now = to_db(self.now());
        let s = self.snapshot.read().expect("gate lock");
        if !matches!(
            s.entitled(feature, &now),
            Entitled::No { expired: true, .. }
        ) {
            return None;
        }
        let rows = s.held.iter().filter(|h| h.0 == feature);
        let end = rows.filter_map(|h| h.2.as_ref()).max()?;
        let taken_since = s.taken.get(feature).is_some_and(|t| t >= end);
        (!taken_since).then(|| end.clone())
    }

    fn paid_until(&self, feature: &str) -> Option<String> {
        let now = to_db(self.now());
        let s = self.snapshot.read().expect("gate lock");
        if s.entitled(feature, &now) != Entitled::Yes {
            return None;
        }
        let end = last_end(&s.held, feature).ok()??;
        (end < DateTime::<Utc>::MAX_UTC).then(|| to_db(end))
    }

    fn renewal(&self, feature: &str) -> Option<(String, String)> {
        let now = self.now();
        let s = self.snapshot.read().expect("gate lock");
        if s.entitled(feature, &to_db(now)) != Entitled::Yes {
            return None;
        }
        // The same window `entitlement.purchase` accepts.
        let end = last_end(&s.held, feature).ok()??;
        (end <= now + Duration::days(ALERT_DAYS)).then(|| (unit_name(feature), to_db(end)))
    }

    async fn refresh(&self) -> anyhow::Result<()> {
        self.observe().await?;
        let offers = self.offers().await?;
        let held = held(&mut *self.pool.acquire().await?).await?;
        let ever: Vec<String> =
            sqlx::query_scalar("SELECT feature FROM site_entitlement WHERE ref NOT IN (?, ?, ?)")
                .bind(OFF_UNCHECKED)
                .bind(OFF_AT_UPGRADE)
                .bind(SELL_CHOSEN)
                .fetch_all(&self.pool)
                .await?;
        let ever = ever.into_iter().collect();
        let taken: Vec<(String, String)> = sqlx::query_as(
            "SELECT feature, MAX(revoked_at) FROM site_entitlement
             WHERE revoked_at IS NOT NULL AND ref NOT IN (?, ?, ?, ?) GROUP BY feature",
        )
        .bind(OFF_UNCHECKED)
        .bind(OFF_AT_UPGRADE)
        .bind(SELL_CHOSEN)
        .bind(WAS_HERE)
        .fetch_all(&self.pool)
        .await?;
        let taken = taken.into_iter().collect();
        *self.snapshot.write().expect("gate lock") = Snapshot {
            offers,
            held,
            ever,
            taken,
        };
        Ok(())
    }
}

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// Marks every row past its end, once, with an event.
async fn close(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: Option<&str>,
    now: &str,
) -> Result<(), CommandError> {
    let ended: Vec<(i64, String, String)> = sqlx::query_as(
        "UPDATE site_entitlement SET ended_at = ?1
         WHERE ended_at IS NULL AND revoked_at IS NULL AND expires_at <= ?1
         RETURNING id, feature, expires_at",
    )
    .bind(now)
    .fetch_all(&mut *tx)
    .await
    .map_err(db)?;
    for (id, feature, expires) in ended {
        let after = json!({"feature": feature, "expires_at": expires});
        event(tx, ctx, command, id, "entitlement.ended", after).await?;
    }
    Ok(())
}

fn invalid(path: &str, code: &str, message: &str) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(path.into(), code.into(), message.into());
    CommandError::Invalid(e)
}

/// The module `feature` switches, or `None` for a finer feature. A key the
/// gate is never asked about is refused.
fn module_of<'a>(gate: &Gate, feature: &'a str) -> Result<Option<&'a str>, CommandError> {
    if gate.known.contains(feature) {
        Ok(feature.strip_prefix("module:"))
    } else {
        Err(invalid("/feature", "unknown", "این امکان شناخته نشد."))
    }
}

/// What the three commands work with.
#[derive(Clone)]
struct Desk {
    registry: ModuleRegistry,
    gate: Arc<Gate>,
}

/// Sets the switch of the feature's module, when it has one.
async fn switch(
    registry: &ModuleRegistry,
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: &str,
    module: Option<&str>,
    turn_on: bool,
) -> Result<Option<(bool, Option<String>)>, CommandError> {
    let Some(module) = module else {
        return Ok(None);
    };
    let entitled = Entitled::Yes;
    let state = registry
        .settle_tx(tx, ctx, command, module, &entitled, turn_on)
        .await?;
    Ok(Some(state))
}

struct NewRow<'a> {
    feature: &'a str,
    source: &'a str,
    reference: String,
    starts: DateTime<Utc>,
    expires: Option<DateTime<Utc>>,
    note: Option<&'a str>,
}

/// Writes one row and its event (the note never enters the log).
async fn insert(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: &str,
    r: NewRow<'_>,
) -> Result<(), CommandError> {
    let expires = r.expires.map(to_db);
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO site_entitlement (feature, source, ref, starts_at, expires_at, note)
         VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(r.feature)
    .bind(r.source)
    .bind(&r.reference)
    .bind(to_db(r.starts))
    .bind(&expires)
    .bind(r.note)
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;
    let after = json!({"feature": r.feature, "source": r.source, "expires_at": expires});
    event(tx, ctx, Some(command), id, "entitlement.added", after).await
}

async fn event(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: Option<&str>,
    id: i64,
    name: &str,
    after: Value,
) -> Result<(), CommandError> {
    eventlog::append(
        tx,
        ctx,
        command,
        NewEvent {
            entity_type: "entitlement",
            entity_id: &id.to_string(),
            event: name,
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await?;
    Ok(())
}

/// `entitlement.purchase`: the wallet capture, the row and the switch, all
/// in one transaction.
pub struct Purchase(Desk);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PurchaseInput {
    /// A feature key, e.g. `module:shop`.
    pub feature: String,
    /// The period the buyer was shown: `30d` or `365d`.
    pub unit: String,
    /// The amount the buyer was shown for it.
    pub amount_rial: i64,
}

#[async_trait]
impl Command for Purchase {
    const NAME: &'static str = "entitlement.purchase";
    const DESCRIPTION: &'static str = "Unlock a feature for one period, paid from the wallet.";
    const PERMISSION: &'static str = "entitlement:purchase";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PurchaseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PurchaseInput) -> Result<Value, CommandError> {
        crate::settings::ensure_rial_site(&self.0.gate.pool).await?;
        let feature = input.feature.as_str();
        let module = module_of(&self.0.gate, feature)?;
        if let Some(cap) = module.and_then(|m| self.0.registry.missing_capability(m)) {
            return Err(CommandError::CapabilityMissing(cap.to_owned()));
        }
        self.0.gate.observe().await?;
        let offers = self.0.gate.offers().await?;
        let Some((offer, days)) = offers.get(feature).and_then(|o| Some((o, o.days()?))) else {
            return Err(invalid("/feature", "not_sold", "این امکان فروشی نیست."));
        };
        // Charged only as shown.
        if (input.unit.as_str(), input.amount_rial) != (offer.unit.as_str(), offer.rial) {
            let message = "قیمت تغییر کرده است؛ دوباره نگاه کنید.";
            return Err(invalid("/amount_rial", "price_changed", message));
        }
        if let Some(check) = self.0.gate.unsellable.get()
            && let Some(why) = check(feature.to_owned()).await?
        {
            return Err(invalid("/feature", "nothing_to_sell", &why));
        }
        if let Some(label) = module.and_then(|m| self.0.registry.locked_read(m)) {
            let why = format!("این امکان داده‌های «{label}» را نشان می‌دهد؛ اول آن را فعال کنید.");
            return Err(invalid("/feature", "nothing_to_sell", &why));
        }
        let now = self.0.gate.now();
        let mut tx = crate::db::begin_write_in(&self.0.gate.pool)
            .await
            .map_err(db)?;
        // Never paid twice: a feature held past the renewal window is
        // refused, and a renewal inside it starts where the last one ends.
        let rows = held(&mut tx).await.map_err(db)?;
        let end = last_end(&rows, feature).map_err(|e| CommandError::Other(e.into()))?;
        let from = end.map_or(now, |end| end.max(now));
        if from > now + Duration::days(ALERT_DAYS) {
            let message = "این امکان همین حالا فعال است.";
            return Err(invalid("/feature", "already_held", message));
        }
        let unit = unit_name(feature);
        let entry = wallet::spend_tx(&mut tx, ctx, offer.rial, &unit, &offer.unit)
            .await
            .map_err(|e| match e {
                WalletError::InsufficientFunds { .. } => invalid(
                    "/feature",
                    "insufficient_funds",
                    "موجودی کیف پول کافی نیست.",
                ),
                e => CommandError::Other(e.into()),
            })?;
        let expires = from + Duration::days(days);
        let row = NewRow {
            feature,
            source: "purchase",
            reference: format!("ledger:{entry}"),
            starts: from,
            expires: Some(expires),
            note: None,
        };
        insert(&mut tx, ctx, Self::NAME, row).await?;
        // A renewal keeps the switch as the owner left it.
        let first = from == now;
        let state = switch(&self.0.registry, &mut tx, ctx, Self::NAME, module, first).await?;
        tx.commit().await.map_err(db)?;
        let enabled = state.as_ref().map(|s| s.0);
        if let (Some(module), Some(state)) = (module, state) {
            self.0.registry.remember(module, state);
        }
        self.0.gate.refresh().await?;
        Ok(json!({"feature": feature, "expires_at": to_db(expires), "enabled": enabled}))
    }
}

/// `entitlement.grant`: the operator's entitlement, with no charge. The
/// site's own users hold every permission of the site, so the actor kind is
/// what keeps this the operator's: System only (`karb entitlement grant`).
struct Grant(Desk);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GrantInput {
    /// A feature key, e.g. `module:shop`.
    pub feature: String,
    /// RFC 3339; no value: no end.
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub note: String,
}

#[async_trait]
impl Command for Grant {
    const NAME: &'static str = "entitlement.grant";
    const DESCRIPTION: &'static str = "Give this site a feature without a charge (operator).";
    const PERMISSION: &'static str = GRANT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = GrantInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: GrantInput) -> Result<Value, CommandError> {
        if ctx.actor.kind != ActorKind::System {
            return Err(CommandError::Forbidden {
                reason: "only the operator may grant a feature".into(),
            });
        }
        let feature = input.feature.as_str();
        let module = module_of(&self.0.gate, feature)?;
        self.0.gate.observe().await?;
        let now = self.0.gate.now();
        let until = match input.until.as_deref() {
            None => None,
            Some(u) => Some(
                DateTime::parse_from_rfc3339(u)
                    .ok()
                    .map(|t| t.with_timezone(&Utc))
                    .filter(|t| *t > now)
                    .ok_or_else(|| invalid("/until", "invalid", "a future RFC 3339 time"))?,
            ),
        };
        if input.note.chars().count() > 300 {
            return Err(invalid("/note", "maxLength", "at most 300 characters"));
        }
        let mut tx = crate::db::begin_write_in(&self.0.gate.pool)
            .await
            .map_err(db)?;
        let row = NewRow {
            feature,
            source: "grant",
            reference: ctx.actor.sub.clone(),
            starts: now,
            expires: until,
            note: Some(&input.note)
                .filter(|n| !n.is_empty())
                .map(String::as_str),
        };
        insert(&mut tx, ctx, Self::NAME, row).await?;
        let state = switch(&self.0.registry, &mut tx, ctx, Self::NAME, module, false).await?;
        tx.commit().await.map_err(db)?;
        let enabled = state.as_ref().map(|s| s.0);
        if let (Some(module), Some(state)) = (module, state) {
            self.0.registry.remember(module, state);
        }
        self.0.gate.refresh().await?;
        Ok(json!({"feature": feature, "expires_at": until.map(to_db), "enabled": enabled}))
    }
}

/// `entitlement.expire`, run daily: tells the owner of an entitlement about
/// to end, and sets every switch by what is held now.
struct Expire(Desk);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpireInput {}

#[async_trait]
impl Command for Expire {
    const NAME: &'static str = "entitlement.expire";
    const CALLERS: &'static [crate::command::Caller] = crate::command::Caller::JOBS;
    const DESCRIPTION: &'static str = "Apply ended entitlements and announce the ones ending soon.";
    const PERMISSION: &'static str = SYSTEM_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ExpireInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ExpireInput) -> Result<Value, CommandError> {
        self.0.gate.observe().await?;
        let offers = self.0.gate.offers().await?;
        let mut tx = crate::db::begin_write_in(&self.0.gate.pool)
            .await
            .map_err(db)?;
        // Read under the lock: a payment this pass waited for has begun by
        // now, and is not to be switched off as one that has not.
        let time = self.0.gate.now();
        let now = to_db(time);
        let soon = to_db(time + Duration::days(ALERT_DAYS));
        // Ending soon, with nothing held that lasts longer, and not yet told.
        let ending: Vec<(i64, String, String)> = sqlx::query_as(
            "SELECT e.id, e.feature, e.expires_at FROM site_entitlement e
             WHERE e.revoked_at IS NULL AND e.alerted_at IS NULL AND e.ended_at IS NULL
               AND e.expires_at > ?1 AND e.expires_at <= ?2
               AND NOT EXISTS (SELECT 1 FROM site_entitlement l
                 WHERE l.feature = e.feature AND l.revoked_at IS NULL
                   AND (l.expires_at IS NULL OR l.expires_at > e.expires_at))",
        )
        .bind(&now)
        .bind(&soon)
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
        let mut alerted = 0;
        for (id, feature, expires) in ending {
            if !offers.contains_key(&feature) {
                continue;
            }
            let module = feature.strip_prefix("module:");
            let label = module.and_then(|m| self.0.registry.label(m));
            let label = label.unwrap_or("یکی از امکانات سایت");
            let text = format!(
                "دسترسی به «{label}» به‌زودی تمام می‌شود؛ برای ادامه، آن را از صفحهٔ \
                 «امکانات سایت» تمدید کنید. داده‌هایتان می‌ماند."
            );
            // With no channel set up nothing is marked: the next run tries again.
            if notify::owner(&mut tx, ctx, &text).await? {
                sqlx::query("UPDATE site_entitlement SET alerted_at = ? WHERE id = ?")
                    .bind(&now)
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                let after = json!({"feature": feature, "expires_at": expires});
                let command = Some(Self::NAME);
                event(&mut tx, ctx, command, id, "entitlement.ending", after).await?;
                alerted += 1;
            }
        }
        close(&mut tx, ctx, Some(Self::NAME), &now).await?;
        let snapshot = Snapshot {
            offers,
            held: held(&mut tx).await.map_err(db)?,
            ..Snapshot::default()
        };
        let mut states = Vec::new();
        for module in self.0.registry.ids() {
            let entitled = snapshot.entitled(&module_feature(module), &now);
            let state = self
                .0
                .registry
                .settle_tx(&mut tx, ctx, Self::NAME, module, &entitled, false)
                .await?;
            states.push((module, state));
        }
        tx.commit().await.map_err(db)?;
        let mut off = 0;
        for (module, state) in states {
            off += usize::from(!state.0);
            self.0.registry.remember(module, state);
        }
        self.0.gate.refresh().await?;
        Ok(json!({"alerted": alerted, "off": off}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_set_back_reads_as_the_time_seen_plus_what_passed_since() {
        let wall: DateTime<Utc> = "2026-12-22T08:00:00Z".parse().expect("a time");
        let tick = Instant::now();
        let hour = std::time::Duration::from_secs(3600);
        let mut floor = Floor::default();
        assert_eq!(floor.read(wall, tick), wall);
        let back = wall - Duration::days(40);
        assert_eq!(floor.read(back, tick), wall, "it does not go back");
        let later = floor.read(back + Duration::hours(1), tick + hour);
        assert_eq!(later, wall + Duration::hours(1), "and it keeps going");
        let ahead = wall + Duration::days(1);
        assert_eq!(floor.read(ahead, tick + hour), ahead);
    }
}
