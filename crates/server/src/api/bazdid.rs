//! Bazdid, the visitor dashboard (analytics v2): the read API contract.
//!
//! Shapes frozen in W0 so the backend lane (C) and the UI lane (C2) build
//! against the same contract; the handlers below read the `visit_daily*`
//! aggregates (and `pageview_daily` for view counts, which reach back before
//! Bazdid) and, for `live`, memory. Spec:
//! `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`,
//! Part 3. TypeScript mirror: `web/dashboard/src/lib/api/bazdid.ts`.
//!
//! Routes (all `GET`, signed-in, relative to `/v1`; every report takes the
//! [`RangeQuery`] parameters except `live`):
//!
//! | Path | Response |
//! |---|---|
//! | `/bazdid/overview` | [`Overview`] |
//! | `/bazdid/pages` | [`Report<PageRow>`] |
//! | `/bazdid/sources` | [`Report<SourceRow>`] |
//! | `/bazdid/devices` | [`Devices`] |
//! | `/bazdid/places` | [`Report<PlaceRow>`] |
//! | `/bazdid/clicks` | [`Report<ClickRow>`] |
//! | `/bazdid/paths` | [`Paths`] |
//! | `/bazdid/live` | [`Live`] |
//!
//! Privacy rules the shapes encode: no row carries an IP address, a user
//! agent string, a visitor key or a form value; sessions appear only as
//! aggregates (paths are counted flows, never one visitor's trail).

use crate::{analytics::Analytics, bazdid::Bazdid};
use chrono::{DateTime, NaiveDate, Timelike, Utc};
use karb_core::command::{CommandError, FieldErrors};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::sync::Arc;

/// What a report reads from: the stored counts, the two buffers in memory
/// and the time of the request. The server hands it to a request that may
/// read the site's statistics, and refuses the others.
pub struct Numbers {
    pub pool: SqlitePool,
    pub analytics: Arc<Analytics>,
    pub bazdid: Arc<Bazdid>,
    pub now: DateTime<Utc>,
}

pub(crate) type Answer<T> = Result<T, CommandError>;

/// The refusal of one parameter.
pub(crate) fn refused(pointer: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

/// Days are local calendar days in the site's time zone, `YYYY-MM-DD`
/// (Gregorian; the dashboard shows them in Jalali).
pub type Day = String;

/// Query parameters of every report. `from` and `to` are inclusive; at most
/// [`MAX_RANGE_DAYS`] days. `compare` adds the previous period of the same
/// length where a response has a `previous` field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RangeQuery {
    pub from: Day,
    pub to: Day,
    #[serde(default)]
    pub compare: bool,
    /// Rows per list report, 1..=[`MAX_LIMIT`]; default [`DEFAULT_LIMIT`].
    #[serde(default)]
    pub limit: Option<u32>,
}

pub const MAX_RANGE_DAYS: u32 = 366;
pub const DEFAULT_LIMIT: u32 = 20;
pub const MAX_LIMIT: u32 = 200;
/// Session rows (daily visitor paths) are kept this long, then only their
/// aggregates remain.
pub const SESSION_RETENTION_DAYS: u32 = 30;
/// "Live" counts visitors seen within this many seconds.
pub const LIVE_WINDOW_SECS: u32 = 300;

/// The range a report covers, echoed back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub from: Day,
    pub to: Day,
}

/// Headline numbers for a range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Totals {
    /// Distinct daily visitor keys, summed over days (a person returning on
    /// another day counts again: keys never link across days).
    pub visitors: i64,
    pub views: i64,
    /// Mean seconds visible per page view that reported time.
    pub avg_seconds: f64,
    /// Share of sessions with one page view, 0.0..=1.0.
    pub bounce_rate: f64,
}

/// One day of the trend line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPoint {
    pub day: Day,
    pub visitors: i64,
    pub views: i64,
}

/// `GET /bazdid/overview`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    pub range: Range,
    pub totals: Totals,
    /// One point per day of the range, oldest first, zero-filled.
    pub trend: Vec<DayPoint>,
    /// The previous period, when `compare` was asked.
    pub previous: Option<Totals>,
}

/// A list report: rows sorted by their main count, largest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report<T> {
    pub range: Range,
    pub rows: Vec<T>,
    /// Rows beyond `limit` that were not returned.
    pub more: i64,
}

/// `GET /bazdid/pages`: one row per path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageRow {
    pub path: String,
    pub views: i64,
    pub visitors: i64,
    pub avg_seconds: f64,
    /// Sessions that started on this page.
    pub entries: i64,
    /// Sessions that ended on this page.
    pub exits: i64,
}

/// Where a visit came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// No referrer.
    Direct,
    Search,
    Social,
    /// Another site.
    Referral,
    /// The site itself (internal navigation is not counted as a source).
    Internal,
}

/// `GET /bazdid/sources`: one row per referrer host (empty for direct).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRow {
    pub host: String,
    pub kind: SourceKind,
    pub views: i64,
    pub visitors: i64,
}

/// A labelled count, for breakdowns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// A stable key: `phone`, `android`, `chrome`, `360-479`.
    pub key: String,
    pub views: i64,
    pub visitors: i64,
}

/// Device class, parsed from the user agent at request time (the string
/// itself is discarded).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    Phone,
    Tablet,
    Desktop,
    Bot,
    Unknown,
}

/// `GET /bazdid/devices`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Devices {
    pub range: Range,
    /// Keys are [`DeviceClass`] values.
    pub classes: Vec<Count>,
    /// OS families: `android`, `ios`, `windows`, `macos`, `linux`, `other`.
    pub os: Vec<Count>,
    /// Browser families: `chrome`, `safari`, `firefox`, `edge`, `samsung`, `other`.
    pub browsers: Vec<Count>,
    /// Screen-width buckets in CSS pixels, e.g. `0-359`, `360-479`, `1280-`.
    pub screens: Vec<Count>,
}

/// `GET /bazdid/places`: one row per province, or per city within it. The
/// address is looked up in memory and discarded at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRow {
    /// ISO 3166-2 code, e.g. `IR-23` (Tehran); empty when unknown or abroad.
    pub province: String,
    /// City name in Persian; `None` for the province total.
    pub city: Option<String>,
    /// ISO 3166-1 alpha-2, `IR` for most rows.
    pub country: String,
    pub views: i64,
    pub visitors: i64,
}

/// What was clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClickKind {
    Link,
    Button,
    /// An element marked `data-track="<name>"`.
    Tracked,
}

/// `GET /bazdid/clicks`: one row per page, kind and target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClickRow {
    pub path: String,
    pub kind: ClickKind,
    /// The `data-track` name, the link's target path or host, or the
    /// element's text truncated to [`CLICK_LABEL_MAX`] characters. Never a
    /// form value.
    pub target: String,
    pub clicks: i64,
}

pub const CLICK_LABEL_MAX: usize = 60;

/// One step of a flow: a path and how many sessions took it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    /// The ordered paths, entry first; at most [`FLOW_DEPTH`] steps, the last
    /// being the exit page (or the last page within the depth).
    pub steps: Vec<String>,
    pub sessions: i64,
}

pub const FLOW_DEPTH: usize = 4;

/// `GET /bazdid/paths`: entry → next → exit flows, counted over sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paths {
    pub range: Range,
    pub sessions: i64,
    /// Mean session length in seconds.
    pub avg_session_seconds: f64,
    pub flows: Vec<Flow>,
}

/// A page being read right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivePage {
    pub path: String,
    pub visitors: i64,
}

/// `GET /bazdid/live`: from memory only, never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    /// RFC 3339 time of the snapshot.
    pub at: String,
    /// Visitors seen within [`LIVE_WINDOW_SECS`].
    pub visitors: i64,
    pub pages: Vec<LivePage>,
    /// RFC 3339 time of the latest counted view (any visitor, to the
    /// minute), for "last visit 12 minutes ago"; `None` when there was none.
    #[serde(default)]
    pub last_seen: Option<String>,
}

// ------------------------------------------------------------- handlers

/// A validated range: inclusive local days, and the row limit.
struct Span {
    from: NaiveDate,
    to: NaiveDate,
    limit: i64,
}

impl Span {
    fn range(&self) -> Range {
        Range {
            from: day_str(self.from),
            to: day_str(self.to),
        }
    }
    fn bounds(&self) -> (String, String) {
        (day_str(self.from), day_str(self.to))
    }
    /// The period of the same length right before this one.
    fn previous(&self) -> Span {
        let len = self.to - self.from + chrono::Duration::days(1);
        Span {
            from: self.from - len,
            to: self.from - chrono::Duration::days(1),
            limit: self.limit,
        }
    }
}

fn day_str(d: NaiveDate) -> Day {
    d.format("%Y-%m-%d").to_string()
}

fn span(q: &RangeQuery) -> Answer<Span> {
    let parse = |v: &str, field: &str| {
        NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .map_err(|_| refused(&format!("/{field}"), "date", "expected YYYY-MM-DD"))
    };
    let from = parse(&q.from, "from")?;
    let to = parse(&q.to, "to")?;
    if to < from {
        return Err(refused("/to", "range", "to is before from"));
    }
    if (to - from).num_days() >= i64::from(MAX_RANGE_DAYS) {
        return Err(refused("/to", "range", "the range is longer than 366 days"));
    }
    let limit = q.limit.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(refused("/limit", "range", "limit must be 1..=200"));
    }
    Ok(Span {
        from,
        to,
        limit: i64::from(limit),
    })
}

pub(crate) fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

fn ratio(n: i64, d: i64) -> f64 {
    if d > 0 { n as f64 / d as f64 } else { 0.0 }
}

async fn totals(pool: &SqlitePool, s: &Span) -> Answer<Totals> {
    let (from, to) = s.bounds();
    let views: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(views), 0) FROM pageview_daily WHERE day BETWEEN ? AND ?",
    )
    .bind(&from)
    .bind(&to)
    .fetch_one(pool)
    .await
    .map_err(db)?;
    let (visitors, sessions, bounces): (i64, i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(visitors), 0), COALESCE(SUM(sessions), 0), \
         COALESCE(SUM(bounces), 0) FROM visit_daily WHERE day BETWEEN ? AND ?",
    )
    .bind(&from)
    .bind(&to)
    .fetch_one(pool)
    .await
    .map_err(db)?;
    let (seconds, timed): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(seconds), 0), COALESCE(SUM(timed), 0) \
         FROM visit_daily_page WHERE day BETWEEN ? AND ?",
    )
    .bind(&from)
    .bind(&to)
    .fetch_one(pool)
    .await
    .map_err(db)?;
    Ok(Totals {
        visitors,
        views,
        avg_seconds: ratio(seconds, timed),
        bounce_rate: ratio(bounces, sessions),
    })
}

/// Rows beyond the limit, from a `COUNT(*)` over the grouped query.
async fn count(pool: &SqlitePool, grouped: &str, s: &Span) -> Answer<i64> {
    let (from, to) = s.bounds();
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM ({grouped})"
    )))
    .bind(from)
    .bind(to)
    .fetch_one(pool)
    .await
    .map_err(db)
}

const PAGES: &str = "SELECT path, SUM(views) AS v, SUM(visitors), SUM(seconds), SUM(timed), \
     SUM(entries), SUM(exits) FROM visit_daily_page WHERE day BETWEEN ? AND ? \
     GROUP BY path HAVING SUM(views) > 0";

type PageTuple = (String, i64, i64, i64, i64, i64, i64);

fn parse_kind<T: serde::de::DeserializeOwned>(s: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(s.to_owned())).ok()
}

const SOURCES: &str = "SELECT host, MAX(kind), SUM(views) AS v, SUM(visitors) \
     FROM visit_daily_source WHERE day BETWEEN ? AND ? GROUP BY host";

const CLICKS: &str = "SELECT path, kind, target, SUM(clicks) AS c FROM visit_daily_click \
     WHERE day BETWEEN ? AND ? GROUP BY path, kind, target";

impl Numbers {
    /// Makes the last minute's counts visible before reading.
    async fn fresh(&self) {
        let _ = self.analytics.flush(&self.pool).await;
        if let Err(e) = self.bazdid.flush(&self.pool, self.now).await {
            tracing::warn!(error = %e, "bazdid flush before a report failed");
        }
    }

    pub async fn overview(self, q: RangeQuery) -> Answer<Overview> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let views: Vec<(String, i64)> = sqlx::query_as(
            "SELECT day, SUM(views) FROM pageview_daily WHERE day BETWEEN ? AND ? GROUP BY day",
        )
        .bind(&from)
        .bind(&to)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let visitors: Vec<(String, i64)> =
            sqlx::query_as("SELECT day, visitors FROM visit_daily WHERE day BETWEEN ? AND ?")
                .bind(&from)
                .bind(&to)
                .fetch_all(&self.pool)
                .await
                .map_err(db)?;
        let find =
            |rows: &[(String, i64)], d: &str| rows.iter().find(|r| r.0 == d).map_or(0, |r| r.1);
        let trend = s
            .from
            .iter_days()
            .take_while(|d| *d <= s.to)
            .map(|d| {
                let day = day_str(d);
                DayPoint {
                    visitors: find(&visitors, &day),
                    views: find(&views, &day),
                    day,
                }
            })
            .collect();
        let previous = if q.compare {
            Some(totals(&self.pool, &s.previous()).await?)
        } else {
            None
        };
        Ok(Overview {
            range: s.range(),
            totals: totals(&self.pool, &s).await?,
            trend,
            previous,
        })
    }

    pub async fn pages(self, q: RangeQuery) -> Answer<Report<PageRow>> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let rows: Vec<PageTuple> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{PAGES} ORDER BY v DESC, path LIMIT ?"
        )))
        .bind(&from)
        .bind(&to)
        .bind(s.limit)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let total = count(&self.pool, PAGES, &s).await?;
        Ok(Report {
            range: s.range(),
            more: total - rows.len() as i64,
            rows: rows
                .into_iter()
                .map(
                    |(path, views, visitors, seconds, timed, entries, exits)| PageRow {
                        path,
                        views,
                        visitors,
                        avg_seconds: ratio(seconds, timed),
                        entries,
                        exits,
                    },
                )
                .collect(),
        })
    }

    pub async fn sources(self, q: RangeQuery) -> Answer<Report<SourceRow>> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{SOURCES} ORDER BY v DESC, host LIMIT ?"
        )))
        .bind(&from)
        .bind(&to)
        .bind(s.limit)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let total = count(&self.pool, SOURCES, &s).await?;
        Ok(Report {
            range: s.range(),
            more: total - rows.len() as i64,
            rows: rows
                .into_iter()
                .map(|(host, kind, views, visitors)| SourceRow {
                    kind: parse_kind(&kind).unwrap_or(SourceKind::Referral),
                    host,
                    views,
                    visitors,
                })
                .collect(),
        })
    }

    pub async fn devices(self, q: RangeQuery) -> Answer<Devices> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
            "SELECT dim, key, SUM(views) AS v, SUM(visitors) FROM visit_daily_dim \
         WHERE day BETWEEN ? AND ? AND dim IN ('device', 'os', 'browser', 'screen') \
         GROUP BY dim, key ORDER BY v DESC, key",
        )
        .bind(&from)
        .bind(&to)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let of = |dim: &str| {
            rows.iter()
                .filter(|r| r.0 == dim)
                .map(|(_, key, views, visitors)| Count {
                    key: key.clone(),
                    views: *views,
                    visitors: *visitors,
                })
                .collect()
        };
        Ok(Devices {
            range: s.range(),
            classes: of("device"),
            os: of("os"),
            browsers: of("browser"),
            screens: of("screen"),
        })
    }

    pub async fn places(self, q: RangeQuery) -> Answer<Report<PlaceRow>> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let totals: Vec<(String, String, i64, i64)> = sqlx::query_as(
            "SELECT country, province, SUM(views), SUM(visitors) FROM visit_daily_place \
         WHERE day BETWEEN ? AND ? GROUP BY country, province",
        )
        .bind(&from)
        .bind(&to)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let cities: Vec<(String, String, String, i64, i64)> = sqlx::query_as(
            "SELECT country, province, city, SUM(views), SUM(visitors) FROM visit_daily_place \
         WHERE day BETWEEN ? AND ? AND city <> '' GROUP BY country, province, city",
        )
        .bind(&from)
        .bind(&to)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let mut rows: Vec<PlaceRow> = totals
            .into_iter()
            .map(|(country, province, views, visitors)| PlaceRow {
                province,
                city: None,
                country,
                views,
                visitors,
            })
            .chain(
                cities
                    .into_iter()
                    .map(|(country, province, city, views, visitors)| PlaceRow {
                        province,
                        city: Some(city),
                        country,
                        views,
                        visitors,
                    }),
            )
            .collect();
        // Largest first; a province total before its cities on a tie.
        rows.sort_by(|a, b| {
            b.views
                .cmp(&a.views)
                .then_with(|| a.city.is_some().cmp(&b.city.is_some()))
                .then_with(|| {
                    (&a.country, &a.province, &a.city).cmp(&(&b.country, &b.province, &b.city))
                })
        });
        let total = rows.len() as i64;
        rows.truncate(s.limit as usize);
        Ok(Report {
            range: s.range(),
            more: total - rows.len() as i64,
            rows,
        })
    }

    pub async fn clicks(self, q: RangeQuery) -> Answer<Report<ClickRow>> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let rows: Vec<(String, String, String, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(
            format!("{CLICKS} ORDER BY c DESC, path, kind, target LIMIT ?"),
        ))
        .bind(&from)
        .bind(&to)
        .bind(s.limit)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let total = count(&self.pool, CLICKS, &s).await?;
        Ok(Report {
            range: s.range(),
            more: total - rows.len() as i64,
            rows: rows
                .into_iter()
                .filter_map(|(path, kind, target, clicks)| {
                    Some(ClickRow {
                        path,
                        kind: parse_kind(&kind)?,
                        target,
                        clicks,
                    })
                })
                .collect(),
        })
    }

    pub async fn paths(self, q: RangeQuery) -> Answer<Paths> {
        let s = span(&q)?;
        self.fresh().await;
        let (from, to) = s.bounds();
        let (sessions, seconds): (i64, i64) = sqlx::query_as(
            "SELECT COALESCE(SUM(sessions), 0), COALESCE(SUM(session_seconds), 0) \
         FROM visit_daily WHERE day BETWEEN ? AND ?",
        )
        .bind(&from)
        .bind(&to)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;
        let flows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT steps, SUM(sessions) AS n FROM visit_daily_flow WHERE day BETWEEN ? AND ? \
         GROUP BY steps ORDER BY n DESC, steps LIMIT ?",
        )
        .bind(&from)
        .bind(&to)
        .bind(s.limit)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        Ok(Paths {
            range: s.range(),
            sessions,
            avg_session_seconds: ratio(seconds, sessions),
            flows: flows
                .into_iter()
                .map(|(steps, sessions)| Flow {
                    steps: serde_json::from_str(&steps).unwrap_or_default(),
                    sessions,
                })
                .collect(),
        })
    }

    pub async fn live(self) -> Live {
        let now = self.now;
        let (visitors, pages) = self.bazdid.live(now);
        let last_seen = match self.bazdid.last_view() {
            Some(t) => Some(t),
            // after a restart: the newest stored session (views of private
            // visitors have none, so this can be a little older than the truth)
            None => {
                sqlx::query_scalar::<_, Option<String>>("SELECT MAX(last_at) FROM visit_session")
                    .fetch_one(&self.pool)
                    .await
                    .ok()
                    .flatten()
                    .and_then(|t| DateTime::parse_from_rfc3339(&t).ok())
                    .map(|t| t.with_timezone(&Utc))
            }
        };
        Live {
            last_seen: last_seen.map(|t| {
                let t = t - chrono::Duration::seconds(i64::from(t.second()));
                t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
            }),
            at: now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            visitors,
            pages: pages
                .into_iter()
                .map(|(path, visitors)| LivePage { path, visitors })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The wire shape the TypeScript mirror assumes.
    #[test]
    fn shapes_match_the_typescript_mirror() {
        let o = Overview {
            range: Range {
                from: "2026-12-01".into(),
                to: "2026-12-07".into(),
            },
            totals: Totals {
                visitors: 3,
                views: 5,
                avg_seconds: 12.5,
                bounce_rate: 0.5,
            },
            trend: vec![],
            previous: None,
        };
        assert_eq!(
            serde_json::to_value(&o).unwrap(),
            json!({"range": {"from": "2026-12-01", "to": "2026-12-07"},
                   "totals": {"visitors": 3, "views": 5, "avg_seconds": 12.5, "bounce_rate": 0.5},
                   "trend": [], "previous": null})
        );
        let c = ClickRow {
            path: "/".into(),
            kind: ClickKind::Tracked,
            target: "call".into(),
            clicks: 2,
        };
        assert_eq!(serde_json::to_value(&c).unwrap()["kind"], "tracked");
        let q: RangeQuery =
            serde_json::from_value(json!({"from": "2026-12-01", "to": "2026-12-07"})).unwrap();
        assert!(!q.compare);
        assert_eq!(
            serde_json::to_value(SourceKind::Direct).unwrap(),
            json!("direct")
        );
    }

    fn q(from: &str, to: &str) -> RangeQuery {
        RangeQuery {
            from: from.into(),
            to: to.into(),
            compare: false,
            limit: None,
        }
    }

    #[test]
    fn ranges_are_checked_and_the_previous_period_abuts() {
        let s = span(&q("2026-12-01", "2026-12-07")).unwrap();
        assert_eq!(s.limit, i64::from(DEFAULT_LIMIT));
        let p = s.previous();
        assert_eq!(
            (day_str(p.from), day_str(p.to)),
            ("2026-11-24".to_owned(), "2026-11-30".to_owned())
        );
        assert!(span(&q("2026-12-07", "2026-12-01")).is_err());
        assert!(span(&q("2026-13-01", "2026-12-01")).is_err());
        assert!(span(&q("2025-01-01", "2026-12-01")).is_err());
        assert!(span(&q("2026-01-01", "2026-12-31")).is_ok());
        let mut big = q("2026-12-01", "2026-12-01");
        big.limit = Some(MAX_LIMIT + 1);
        assert!(span(&big).is_err());
    }
}
