//! Bazdid, the visitor dashboard (analytics v2): the read API contract.
//!
//! Types only, frozen in W0 so the backend lane (C) and the UI lane (C2)
//! build against the same shapes. No route is mounted yet; lane C adds the
//! handlers to [`routes`] in this file. Spec:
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

use crate::app::AppState;
use axum::Router;
use serde::{Deserialize, Serialize};

/// No routes yet: lane C mounts the table above here.
pub fn routes() -> Router<AppState> {
    Router::new()
}

/// Routes outside `/v1`, merged at the root by `app.rs`: the beacon
/// (`POST /a/e`, same origin, no sign-in). Empty until lane C.
pub fn public_routes() -> Router<AppState> {
    Router::new()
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
}
