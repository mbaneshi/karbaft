//! The occupancy grid: the overlap guarantee lives in the database. Every
//! occupying booking owns one row per 5-minute cell of each calendar it
//! uses (its provider and every resource unit), and the primary key
//! `(calendar_id, cell_start)` refuses a second owner, whatever the lengths
//! and buffers. The `Booking` hooks keep the grid in step on every write
//! path, inside the write's own transaction.

use chrono::{DateTime, Duration, DurationRound, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    Column, CommandError, FieldErrors, Find, RecordHook, SideTable, SqliteConnection, Value,
    anyhow, json, sqlx,
};

/// Idempotent DDL run at every boot (`ModuleBuilder::setup`).
pub const SETUP: &str = "
CREATE TABLE IF NOT EXISTS appointments_occupancy (
    calendar_id TEXT NOT NULL,
    cell_start TEXT NOT NULL,
    booking_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('work','buffer')),
    expires_at TEXT,
    PRIMARY KEY (calendar_id, cell_start)
);
CREATE INDEX IF NOT EXISTS appointments_occupancy_booking
    ON appointments_occupancy (booking_id);
CREATE UNIQUE INDEX IF NOT EXISTS appointments_booking_idem
    ON appointments_booking (json_extract(data,'$.idempotency_key'))
    WHERE json_extract(data,'$.idempotency_key') IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS appointments_booking_tracking
    ON appointments_booking (json_extract(data,'$.tracking_code'))
    WHERE json_extract(data,'$.tracking_code') <> '';
CREATE UNIQUE INDEX IF NOT EXISTS appointments_booking_settings_one
    ON appointments_booking_settings (json_extract(data,'$.key'));
CREATE TABLE IF NOT EXISTS appointments_hold_code (
    booking_id TEXT PRIMARY KEY,
    code_hash TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0
);
";

/// The statuses whose bookings hold their cells.
pub const OCCUPYING: &[&str] = &[
    "held",
    "booked",
    "confirmed",
    "pending_approval",
    "pending_payment",
];

const CELL_MIN: i64 = 5;

/// The longest booking (`end_at − start_at`), in minutes: one day. Bounds
/// the rows one write inserts while it holds the site's write lock.
pub const MAX_SPAN_MIN: i64 = 24 * 60;

/// The longest buffer on either side, in minutes.
pub const MAX_BUFFER_MIN: u32 = 240;

fn cell() -> Duration {
    Duration::minutes(CELL_MIN)
}

/// karb_core's stored timestamp format: fixed width, so text order is time
/// order (`expires_at < now` compares strings).
pub fn db_time(t: DateTime<Utc>) -> String {
    to_db(t)
}

fn parse(v: &str) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(v)?.with_timezone(&Utc))
}

/// Whether the grid can count a booking at `t`, with whatever is kept free
/// around it: a day to both sides.
pub(crate) fn in_reach(t: DateTime<Utc>) -> bool {
    let day = Duration::days(1);
    [t - day, t + day]
        .iter()
        .all(|t| t.duration_trunc(cell()).is_ok())
}

fn floor(t: DateTime<Utc>) -> DateTime<Utc> {
    t.duration_trunc(cell())
        .expect("`Booking::check` refuses a time out of reach")
}

fn ceil(t: DateTime<Utc>) -> DateTime<Utc> {
    let f = floor(t);
    if f == t { f } else { f + cell() }
}

/// The 5-minute cells of `[start, end)` (`work`) and of the buffers
/// `[start − before, start)` and `[end, end + after)` (`buffer`), in time
/// order. The start is floored and the end ceiled to the grid.
///
/// Callers keep the span within [`MAX_SPAN_MIN`] and the buffers within
/// [`MAX_BUFFER_MIN`] (`sync` refuses anything larger); a larger input
/// yields an empty grid rather than millions of cells.
pub fn cells(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    before_min: u32,
    after_min: u32,
) -> Vec<(DateTime<Utc>, &'static str)> {
    if end - start > Duration::minutes(MAX_SPAN_MIN)
        || before_min > MAX_BUFFER_MIN
        || after_min > MAX_BUFFER_MIN
    {
        return vec![];
    }
    let (work_start, work_end) = (floor(start), ceil(end));
    let first = floor(start - Duration::minutes(before_min.into()));
    let last = ceil(end + Duration::minutes(after_min.into()));
    let mut out = vec![];
    let mut t = first;
    while t < last {
        let kind = if t >= work_start && t < work_end {
            "work"
        } else {
            "buffer"
        };
        out.push((t, kind));
        t += cell();
    }
    out
}

/// The calendars a booking occupies: its provider and every resource unit.
fn calendars(data: &Value) -> Vec<String> {
    let mut out: Vec<String> = data
        .get("provider")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .into_iter()
        .collect();
    if let Some(units) = data.get("unit_ids").and_then(Value::as_array) {
        out.extend(units.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    out.sort();
    out.dedup();
    out
}

/// The `(before, after)` buffer minutes of `data.switches`: absent means
/// 0; anything but an integer in `0..=MAX_BUFFER_MIN` is an error.
pub fn buffers(data: &Value) -> anyhow::Result<(u32, u32)> {
    let one = |key: &str| -> anyhow::Result<u32> {
        match data.get("switches").and_then(|s| s.get(key)) {
            None | Some(Value::Null) => Ok(0),
            Some(v) => v
                .as_u64()
                .filter(|m| *m <= MAX_BUFFER_MIN.into())
                .map(|m| m as u32)
                .ok_or_else(|| anyhow::anyhow!("booking {key} out of range: {v}")),
        }
    };
    Ok((one("buffer_before_min")?, one("buffer_after_min")?))
}

fn str_field<'a>(data: &'a Value, key: &str) -> anyhow::Result<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("booking without {key}"))
}

/// A provider or a room. Our commands write their ids; but a booking's
/// `unit_ids` is free text in the generic form, of any length, and one such
/// row must not stop a write that went through before.
const CALENDAR: Column = Column::Machine {
    max: usize::MAX,
    made_by: "an id of a provider or a room, as the booking holds it",
};

/// The grid, declared: what the hooks write it by. [`SETUP`] makes it first,
/// with the index on the booking that a declaration can't say.
pub(crate) fn grid() -> SideTable {
    SideTable::new("appointments_occupancy")
        .key("calendar_id", CALENDAR)
        .key("cell_start", Column::Moment)
        .required("booking_id", Column::Id)
        .required("kind", Column::Word(&["work", "buffer"]))
        .optional("expires_at", Column::Moment)
        .kept_for_ever(
            "not for ever: a booking's cells go with it, by its hooks, which name them \
             by `booking_id`; `goes_with` knows only a key",
        )
}

/// Rewrites a booking's cells from its data. An occupying booking first
/// reclaims lapsed holds on its calendars; a cell another booking owns
/// fails the write with exactly `slot.taken`.
pub(crate) async fn sync(
    hook: &mut RecordHook<'_>,
    booking_id: &str,
    data: &Value,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    release(hook, booking_id).await?;
    let status = data.get("status").and_then(Value::as_str).unwrap_or("");
    if !OCCUPYING.contains(&status) {
        return Ok(());
    }
    let targets = calendars(data);
    let now = db_time(now);
    for calendar in &targets {
        let lapsed = Find::all().eq("calendar_id", calendar.as_str());
        let lapsed = lapsed.lt("expires_at", now.as_str());
        hook.drop_rows(&grid(), &lapsed).await?;
    }
    let start = parse(str_field(data, "start_at")?)?;
    let end = parse(str_field(data, "end_at")?)?;
    if end <= start || end - start > Duration::minutes(MAX_SPAN_MIN) {
        anyhow::bail!("booking span out of range: {start} – {end}");
    }
    let (before, after) = buffers(data)?;
    let expires_at = match (status, data.get("hold_expires_at").and_then(Value::as_str)) {
        ("held", Some(t)) => Some(db_time(parse(t)?)),
        ("held", None) => anyhow::bail!("held booking without hold_expires_at"),
        _ => None,
    };
    let cells = cells(start, end, before, after);
    let mut rows = Vec::with_capacity(targets.len() * cells.len());
    for calendar in &targets {
        for (t, kind) in &cells {
            let cell = vec![
                ("cell_start", json!(db_time(*t))),
                ("booking_id", json!(booking_id)),
                ("kind", json!(kind)),
                ("expires_at", json!(expires_at)),
            ];
            rows.push((calendar.as_str(), cell));
        }
    }
    // Fewer than asked: a cell is another booking's. The error takes back
    // the cells that were written, with the whole write.
    if hook.add_rows(&grid(), &rows).await? != rows.len() as u64 {
        let why = "this time was just taken".to_owned();
        let no = CommandError::Invalid(FieldErrors::root("slot.taken", why));
        return Err(anyhow::Error::new(no));
    }
    Ok(())
}

/// Drops every cell the booking owns.
pub(crate) async fn release(hook: &mut RecordHook<'_>, booking_id: &str) -> anyhow::Result<()> {
    let own = Find::all().eq("booking_id", booking_id);
    hook.drop_rows(&grid(), &own).await?;
    Ok(())
}

/// `true` when no live cell (permanent, or a hold not yet lapsed at `now`)
/// of `calendars` sits on any of `cells`.
pub async fn is_free(
    conn: &mut SqliteConnection,
    calendars: &[String],
    cells: &[(DateTime<Utc>, &str)],
    now: DateTime<Utc>,
) -> anyhow::Result<bool> {
    // An empty probe (e.g. an oversize request `cells` refused) is never free.
    anyhow::ensure!(!cells.is_empty(), "is_free: no cells to check");
    let starts: Vec<String> = cells.iter().map(|(t, _)| db_time(*t)).collect();
    let taken: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM appointments_occupancy
         WHERE calendar_id IN (SELECT value FROM json_each(?1))
           AND cell_start IN (SELECT value FROM json_each(?2))
           AND (expires_at IS NULL OR expires_at >= ?3)
         LIMIT 1",
    )
    .bind(serde_json_array(calendars))
    .bind(serde_json_array(&starts))
    .bind(db_time(now))
    .fetch_optional(&mut *conn)
    .await?;
    Ok(taken.is_none())
}

fn serde_json_array(items: &[String]) -> String {
    Value::from(items.to_vec()).to_string()
}
