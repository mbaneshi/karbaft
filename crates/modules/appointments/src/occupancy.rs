//! The occupancy grid: the overlap guarantee lives in the database. Every
//! occupying booking owns one row per 5-minute cell of each calendar it
//! uses (its provider and every resource unit), and the primary key
//! `(calendar_id, cell_start)` refuses a second owner, whatever the lengths
//! and buffers. The `Booking` hooks keep the grid in step on every write
//! path, inside the write's own transaction.

use chrono::{DateTime, Duration, DurationRound, Utc};
use karb_core::sdk::{SqliteConnection, Value, anyhow, sqlx};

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

fn cell() -> Duration {
    Duration::minutes(CELL_MIN)
}

/// karb_core's stored timestamp format: fixed width, so text order is time
/// order (`expires_at < now` compares strings).
pub fn db_time(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn parse(v: &str) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(v)?.with_timezone(&Utc))
}

fn floor(t: DateTime<Utc>) -> DateTime<Utc> {
    t.duration_trunc(cell())
        .expect("5 minutes divides any timestamp")
}

fn ceil(t: DateTime<Utc>) -> DateTime<Utc> {
    let f = floor(t);
    if f == t { f } else { f + cell() }
}

/// The 5-minute cells of `[start, end)` (`work`) and of the buffers
/// `[start − before, start)` and `[end, end + after)` (`buffer`), in time
/// order. The start is floored and the end ceiled to the grid.
pub fn cells(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    before_min: u32,
    after_min: u32,
) -> Vec<(DateTime<Utc>, &'static str)> {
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

fn buffer(data: &Value, key: &str) -> u32 {
    data.get("switches")
        .and_then(|s| s.get(key))
        .and_then(Value::as_u64)
        .map_or(0, |v| v.min(u32::MAX.into()) as u32)
}

fn str_field<'a>(data: &'a Value, key: &str) -> anyhow::Result<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("booking without {key}"))
}

/// Rewrites a booking's cells from its data. An occupying booking first
/// reclaims lapsed holds on its calendars; a cell another booking owns
/// fails the write with exactly `slot.taken`.
pub async fn sync(
    conn: &mut SqliteConnection,
    booking_id: &str,
    data: &Value,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    release(conn, booking_id).await?;
    let status = data.get("status").and_then(Value::as_str).unwrap_or("");
    if !OCCUPYING.contains(&status) {
        return Ok(());
    }
    let targets = calendars(data);
    let targets_json = serde_json_array(&targets);
    sqlx::query(
        "DELETE FROM appointments_occupancy
         WHERE calendar_id IN (SELECT value FROM json_each(?1)) AND expires_at < ?2",
    )
    .bind(&targets_json)
    .bind(db_time(now))
    .execute(&mut *conn)
    .await?;
    let start = parse(str_field(data, "start_at")?)?;
    let end = parse(str_field(data, "end_at")?)?;
    let expires_at = match (status, data.get("hold_expires_at").and_then(Value::as_str)) {
        ("held", Some(t)) => Some(db_time(parse(t)?)),
        _ => None,
    };
    let grid = cells(
        start,
        end,
        buffer(data, "buffer_before_min"),
        buffer(data, "buffer_after_min"),
    );
    for calendar in &targets {
        for (t, kind) in &grid {
            let r = sqlx::query(
                "INSERT INTO appointments_occupancy
                 (calendar_id, cell_start, booking_id, kind, expires_at)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(calendar)
            .bind(db_time(*t))
            .bind(booking_id)
            .bind(*kind)
            .bind(&expires_at)
            .execute(&mut *conn)
            .await;
            match r {
                Ok(_) => {}
                Err(e)
                    if e.as_database_error()
                        .is_some_and(|d| d.is_unique_violation()) =>
                {
                    anyhow::bail!("slot.taken")
                }
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(())
}

/// Drops every cell the booking owns.
pub async fn release(conn: &mut SqliteConnection, booking_id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM appointments_occupancy WHERE booking_id = ?")
        .bind(booking_id)
        .execute(&mut *conn)
        .await?;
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
