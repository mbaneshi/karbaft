//! The `visit_*` tables: the sessions, and what each day adds up to.

use crate::bazdid::write::Begins;
use crate::bazdid::{Agg, Delta, Session};
use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::SqlitePool;
use std::collections::HashMap;

type OpenRow = (String, String, String, String, String, i64, i64);

/// Sessions a previous run left open. Their key is blanked in memory: it can
/// never match again (the salt is gone), and it marks them as orphans.
pub(crate) async fn load_open(pool: &SqlitePool) -> anyhow::Result<Vec<Session>> {
    let rows: Vec<OpenRow> = sqlx::query_as(
        "SELECT id, day, entry_path, exit_path, paths, views, seconds \
         FROM visit_session WHERE closed = 0",
    )
    .fetch_all(pool)
    .await?;
    let epoch = DateTime::<Utc>::UNIX_EPOCH;
    Ok(rows
        .into_iter()
        .map(|(id, day, entry, exit, paths, views, seconds)| Session {
            id,
            key: String::new(),
            day,
            started_at: epoch,
            last_at: epoch,
            paths: serde_json::from_str(&paths).unwrap_or_default(),
            entry,
            exit,
            views,
            seconds,
            device: String::new(),
            country: String::new(),
            province: String::new(),
            city: String::new(),
            dirty: false,
        })
        .collect())
}

/// A time as every table keeps it: UTC to the millisecond, fixed width.
pub(crate) fn stored(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn kind_str<T: serde::Serialize>(k: &T) -> String {
    serde_json::to_value(k)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

pub(crate) async fn write(
    begins: Begins,
    pool: &SqlitePool,
    aggs: &HashMap<Agg, Delta>,
    closed: &HashMap<Agg, Delta>,
    open: &[Session],
    closing: &[Session],
) -> anyhow::Result<()> {
    let mut tx = begins(pool).await?;
    for (s, done) in open
        .iter()
        .map(|s| (s, false))
        .chain(closing.iter().map(|s| (s, true)))
    {
        if s.key.is_empty() {
            // An orphan from a previous run: the row has everything.
            // Why direct (`visit_session`, an orphan): the visit counter is no module; it holds a
            // pool, and a kernel table is reached only from a module's `Read` and `Tx`.
            sqlx::query("UPDATE visit_session SET closed = 1 WHERE id = ?")
                .bind(&s.id)
                .execute(tx.conn())
                .await?;
            continue;
        }
        // Why direct (`visit_session`): no module, as above; `paths` are also addresses a visitor
        // asked for, not a program's text.
        sqlx::query(
            "INSERT INTO visit_session (id, key, day, started_at, last_at, entry_path, \
             exit_path, paths, views, seconds, device, country, province, city, closed) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET last_at = excluded.last_at, \
             exit_path = excluded.exit_path, paths = excluded.paths, views = excluded.views, \
             seconds = excluded.seconds, closed = excluded.closed",
        )
        .bind(&s.id)
        .bind(&s.key)
        .bind(&s.day)
        .bind(stored(s.started_at))
        .bind(stored(s.last_at))
        .bind(&s.entry)
        .bind(&s.exit)
        .bind(serde_json::to_string(&s.paths)?)
        .bind(s.views)
        .bind(s.seconds)
        .bind(&s.device)
        .bind(&s.country)
        .bind(&s.province)
        .bind(&s.city)
        .bind(i64::from(done))
        .execute(tx.conn())
        .await?;
    }
    for (k, d) in aggs.iter().chain(closed.iter()) {
        let q = match k {
            // Why direct (a day's totals): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Daily(day) => sqlx::query(
                "INSERT INTO visit_daily (day, visitors, sessions, bounces, session_seconds) \
                 VALUES (?, ?, ?, ?, ?) ON CONFLICT(day) DO UPDATE SET \
                 visitors = visitors + excluded.visitors, sessions = sessions + excluded.sessions, \
                 bounces = bounces + excluded.bounces, \
                 session_seconds = session_seconds + excluded.session_seconds",
            )
            .bind(day)
            .bind(d.visitors)
            .bind(d.sessions)
            .bind(d.bounces)
            .bind(d.seconds),
            // Why direct (a page's day): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Page(day, path) => sqlx::query(
                "INSERT INTO visit_daily_page (day, path, views, visitors, seconds, timed, \
                 entries, exits) VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT(day, path) DO UPDATE SET views = views + excluded.views, \
                 visitors = visitors + excluded.visitors, seconds = seconds + excluded.seconds, \
                 timed = timed + excluded.timed, entries = entries + excluded.entries, \
                 exits = exits + excluded.exits",
            )
            .bind(day)
            .bind(path)
            .bind(d.views)
            .bind(d.visitors)
            .bind(d.seconds)
            .bind(d.timed)
            .bind(d.entries)
            .bind(d.exits),
            // Why direct (a source's day): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Source(day, host, kind) => sqlx::query(
                "INSERT INTO visit_daily_source (day, host, kind, views, visitors) \
                 VALUES (?, ?, ?, ?, ?) ON CONFLICT(day, host) DO UPDATE SET \
                 views = views + excluded.views, visitors = visitors + excluded.visitors",
            )
            .bind(day)
            .bind(host)
            .bind(kind_str(kind))
            .bind(d.views)
            .bind(d.visitors),
            // Why direct (a dimension's day): adds to counters already stored, in one statement;
            // the kernel sets a column and can't add to it.
            Agg::Dim(day, dim, key) => sqlx::query(
                "INSERT INTO visit_daily_dim (day, dim, key, views, visitors) \
                 VALUES (?, ?, ?, ?, ?) ON CONFLICT(day, dim, key) DO UPDATE SET \
                 views = views + excluded.views, visitors = visitors + excluded.visitors",
            )
            .bind(day)
            .bind(*dim)
            .bind(key)
            .bind(d.views)
            .bind(d.visitors),
            // Why direct (a place's day): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Place(day, country, province, city) => sqlx::query(
                "INSERT INTO visit_daily_place (day, country, province, city, views, visitors) \
                 VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(day, country, province, city) DO UPDATE \
                 SET views = views + excluded.views, visitors = visitors + excluded.visitors",
            )
            .bind(day)
            .bind(country)
            .bind(province)
            .bind(city)
            .bind(d.views)
            .bind(d.visitors),
            // Why direct (a click's day): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Click(day, path, kind, target) => sqlx::query(
                "INSERT INTO visit_daily_click (day, path, kind, target, clicks) \
                 VALUES (?, ?, ?, ?, ?) ON CONFLICT(day, path, kind, target) DO UPDATE SET \
                 clicks = clicks + excluded.clicks",
            )
            .bind(day)
            .bind(path)
            .bind(kind_str(kind))
            .bind(target)
            .bind(d.clicks),
            // Why direct (a path's day): adds to counters already stored, in one statement; the
            // kernel sets a column and can't add to it.
            Agg::Flow(day, steps) => sqlx::query(
                "INSERT INTO visit_daily_flow (day, steps, sessions) VALUES (?, ?, ?) \
                 ON CONFLICT(day, steps) DO UPDATE SET sessions = sessions + excluded.sessions",
            )
            .bind(day)
            .bind(steps)
            .bind(d.sessions),
        };
        q.execute(tx.conn()).await?;
    }
    tx.commit().await?;
    Ok(())
}
