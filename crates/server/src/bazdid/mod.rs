//! Bazdid, visitor analytics v2 (spec `2026-12-08-three-boxes-dashboard-kit-design.md`,
//! Part 3, rulings 6–8).
//!
//! What is kept, and how:
//! - every public page view (counted server-side by [`crate::analytics::count`],
//!   so it works without JavaScript) adds to daily aggregates per path, source,
//!   device class, OS, browser and place;
//! - the beacon (`POST /a/e`, [`beacon`]) adds visible seconds, the screen-width
//!   bucket and clicks;
//! - a **daily visitor key** = HMAC-SHA256(daily salt, site ∥ address ∥ user
//!   agent). The salt is random, lives only in this struct, and is replaced at
//!   local midnight (the site's time zone) and on every restart, so a key can
//!   neither be linked across days nor recomputed later. The key groups one
//!   visitor's views into `visit_session` rows (a daily path), kept 30 days by
//!   the retention sweep; after that only the `visit_daily*` aggregates remain;
//! - live visitors (keys seen in the last 5 minutes) are memory only;
//! - `Sec-GPC: 1` or `DNT: 1`: counts only — no key, no session, not live.
//!
//! The address and user agent are read at request time and dropped: neither
//! is ever written, logged or kept in memory beyond the call.

pub mod beacon;
pub mod geo;
pub mod ua;

use crate::api::bazdid::{CLICK_LABEL_MAX, ClickKind, FLOW_DEPTH, LIVE_WINDOW_SECS, SourceKind};
use crate::app::AppState;
use crate::supervise::supervise_on;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::clock::to_db;
use rand::Rng;
use sha2::Sha256;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::net::IpAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use tokio::time::MissedTickBehavior;

/// A session ends after this much inactivity.
pub const SESSION_IDLE_MINUTES: i64 = 30;
/// Paths kept per session, in order (consecutive repeats are one step).
pub const MAX_SESSION_PATHS: usize = 50;
/// Distinct aggregate keys held between flushes.
pub const MAX_AGG_KEYS: usize = 20_000;
/// Open sessions (and live entries) held at once.
pub const MAX_OPEN: usize = 20_000;
/// "First time today" markers held per day, for distinct-visitor counts.
pub const MAX_SEEN: usize = 300_000;
/// Longest visible time one beacon may report, in seconds.
pub const MAX_BEACON_SECONDS: u32 = 3_600;

const FLUSH_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// One counted page view, as read from the request (nothing is kept).
pub struct View<'a> {
    /// Normalised path.
    pub path: &'a str,
    /// The referrer host and its kind; `None` for internal navigation.
    pub source: Option<(String, SourceKind)>,
    pub user_agent: Option<&'a str>,
    /// The client address key (trusted-proxy rule, IPv6 by /64).
    pub client: &'a str,
    pub ip: Option<IpAddr>,
    /// `Sec-GPC: 1` or `DNT: 1`.
    pub private: bool,
}

/// One beacon, already validated.
#[derive(Debug, Clone, Default)]
pub struct Beacon {
    pub path: String,
    pub seconds: u32,
    /// The first beacon of a page view: it carries the screen width and
    /// counts the view as timed.
    pub first: bool,
    pub width: Option<u32>,
    pub clicks: Vec<(ClickKind, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Agg {
    Daily(String),
    Page(String, String),
    Source(String, String, SourceKind),
    Dim(String, &'static str, String),
    Place(String, String, String, String),
    Click(String, String, ClickKind, String),
    Flow(String, String),
}

#[derive(Debug, Clone, Copy, Default)]
struct Delta {
    views: i64,
    visitors: i64,
    seconds: i64,
    timed: i64,
    entries: i64,
    exits: i64,
    sessions: i64,
    bounces: i64,
    clicks: i64,
}

impl Delta {
    fn add(&mut self, o: &Delta) {
        self.views += o.views;
        self.visitors += o.visitors;
        self.seconds += o.seconds;
        self.timed += o.timed;
        self.entries += o.entries;
        self.exits += o.exits;
        self.sessions += o.sessions;
        self.bounces += o.bounces;
        self.clicks += o.clicks;
    }
}

#[derive(Debug, Clone)]
struct Session {
    id: String,
    key: String,
    day: String,
    started_at: DateTime<Utc>,
    last_at: DateTime<Utc>,
    paths: Vec<String>,
    entry: String,
    exit: String,
    views: i64,
    seconds: i64,
    device: String,
    country: String,
    province: String,
    city: String,
    dirty: bool,
}

struct Inner {
    day: String,
    salt: [u8; 32],
    /// Hashes of (key, dimension, value) first seen today.
    seen: HashSet<u64>,
    open: HashMap<String, Session>,
    closing: Vec<Session>,
    aggs: HashMap<Agg, Delta>,
    /// key → (last seen, current path).
    live: HashMap<String, (DateTime<Utc>, String)>,
}

/// The in-memory half of Bazdid: salt, open sessions, live map and the
/// aggregate buffer, flushed to the database every 60 s.
pub struct Bazdid {
    site: String,
    tz: chrono_tz::Tz,
    hasher: RandomState,
    inner: Mutex<Inner>,
    dropped: AtomicU64,
    /// Unix seconds of the latest counted view (0: none since start). A
    /// site-wide time only, never tied to a visitor.
    last_view: AtomicI64,
    orphans_closed: AtomicBool,
    /// Beacons per client address.
    pub limiter: crate::forms::RateLimiter,
    /// One flush at a time (the tick and a dashboard read may race).
    flushing: tokio::sync::Mutex<()>,
}

fn random_salt() -> [u8; 32] {
    let mut s = [0u8; 32];
    rand::rng().fill_bytes(&mut s);
    s
}

fn random_id() -> String {
    let mut b = [0u8; 16];
    rand::rng().fill_bytes(&mut b);
    hex(&b)
}

fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}

/// Text cleaned for a label: control characters dropped, whitespace
/// collapsed, at most `max` characters.
pub fn label(s: &str, max: usize) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect()
}

impl Bazdid {
    /// `site` is the site's own host (part of the key, so two sites on one
    /// server never share keys); `tz` decides when a day ends.
    pub fn new(site: &str, tz: chrono_tz::Tz) -> Bazdid {
        Bazdid {
            site: site.to_ascii_lowercase(),
            tz,
            hasher: RandomState::new(),
            inner: Mutex::new(Inner {
                day: String::new(),
                salt: random_salt(),
                seen: HashSet::new(),
                open: HashMap::new(),
                closing: Vec::new(),
                aggs: HashMap::new(),
                live: HashMap::new(),
            }),
            dropped: AtomicU64::new(0),
            last_view: AtomicI64::new(0),
            orphans_closed: AtomicBool::new(false),
            limiter: beacon::limiter(),
            flushing: tokio::sync::Mutex::new(()),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The site-local day of `now`.
    pub fn day_of(&self, now: DateTime<Utc>) -> String {
        now.with_timezone(&self.tz).format("%Y-%m-%d").to_string()
    }

    /// Replaces the salt (and forgets today's markers) when the local day
    /// changed. The first call after start-up keeps the random salt made by
    /// [`Bazdid::new`].
    fn rotate(&self, g: &mut Inner, now: DateTime<Utc>) {
        let day = self.day_of(now);
        if g.day != day {
            if !g.day.is_empty() {
                g.salt = random_salt();
            }
            g.day = day;
            g.seen.clear();
        }
    }

    fn key(&self, salt: &[u8; 32], client: &str, ua: &str) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(salt).expect("any key length");
        for part in [self.site.as_str(), client, ua] {
            mac.update(&(part.len() as u64).to_be_bytes());
            mac.update(part.as_bytes());
        }
        hex(&mac.finalize().into_bytes()[..16])
    }

    /// Today's key for a client, for tests: what a view at `now` would use.
    pub fn key_for(&self, client: &str, ua: &str, now: DateTime<Utc>) -> String {
        let mut g = self.lock();
        self.rotate(&mut g, now);
        let salt = g.salt;
        drop(g);
        self.key(&salt, client, ua)
    }

    /// 1 when `key` sees `(dim, value)` for the first time today.
    fn first(&self, g: &mut Inner, key: Option<&str>, dim: &str, value: &str) -> i64 {
        let Some(key) = key else { return 0 };
        let h = self.hasher.hash_one((key, dim, value));
        if g.seen.contains(&h) {
            return 0;
        }
        if g.seen.len() >= MAX_SEEN {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return 0;
        }
        g.seen.insert(h);
        1
    }

    fn bump(&self, g: &mut Inner, k: Agg, d: Delta) {
        if g.aggs.len() >= MAX_AGG_KEYS && !g.aggs.contains_key(&k) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        g.aggs.entry(k).or_default().add(&d);
    }

    /// Counts one page view. Bots are ignored.
    pub fn view(&self, v: &View<'_>, now: DateTime<Utc>) {
        let (device, os, browser) = ua::classify(v.user_agent);
        if device == "bot" {
            return;
        }
        self.last_view.fetch_max(now.timestamp(), Ordering::Relaxed);
        let place = v.ip.map(geo::lookup).unwrap_or_default();
        let mut g = self.lock();
        self.rotate(&mut g, now);
        let day = g.day.clone();
        let key = (!v.private).then(|| self.key(&g.salt, v.client, v.user_agent.unwrap_or("")));
        let k = key.as_deref();
        let path = v.path.to_owned();

        let visitors = self.first(&mut g, k, "all", "");
        self.bump(
            &mut g,
            Agg::Daily(day.clone()),
            Delta {
                visitors,
                ..Delta::default()
            },
        );
        let visitors = self.first(&mut g, k, "page", &path);
        self.bump(
            &mut g,
            Agg::Page(day.clone(), path.clone()),
            Delta {
                views: 1,
                visitors,
                ..Delta::default()
            },
        );
        if let Some((host, kind)) = &v.source {
            let visitors = self.first(&mut g, k, "source", host);
            self.bump(
                &mut g,
                Agg::Source(day.clone(), host.clone(), *kind),
                Delta {
                    views: 1,
                    visitors,
                    ..Delta::default()
                },
            );
        }
        for (dim, value) in [("device", device), ("os", os), ("browser", browser)] {
            let visitors = self.first(&mut g, k, dim, value);
            self.bump(
                &mut g,
                Agg::Dim(day.clone(), dim, value.to_owned()),
                Delta {
                    views: 1,
                    visitors,
                    ..Delta::default()
                },
            );
        }
        let place_id = format!("{}/{}/{}", place.country, place.province, place.city);
        let visitors = self.first(&mut g, k, "place", &place_id);
        self.bump(
            &mut g,
            Agg::Place(
                day.clone(),
                place.country.to_owned(),
                place.province.to_owned(),
                place.city.to_owned(),
            ),
            Delta {
                views: 1,
                visitors,
                ..Delta::default()
            },
        );

        let Some(key) = key else { return };
        let idle = Duration::minutes(SESSION_IDLE_MINUTES);
        if g.live.len() < MAX_OPEN || g.live.contains_key(&key) {
            g.live.insert(key.clone(), (now, path.clone()));
        }
        match g.open.get_mut(&key) {
            Some(s) if s.day == day && now - s.last_at < idle => {
                s.views += 1;
                if s.paths.last() != Some(&path) && s.paths.len() < MAX_SESSION_PATHS {
                    s.paths.push(path.clone());
                }
                s.exit = path;
                s.last_at = now;
                s.dirty = true;
            }
            _ => {
                if let Some(old) = g.open.remove(&key) {
                    g.closing.push(old);
                }
                if g.open.len() >= MAX_OPEN {
                    self.dropped.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                g.open.insert(
                    key.clone(),
                    Session {
                        id: random_id(),
                        key,
                        day,
                        started_at: now,
                        last_at: now,
                        paths: vec![path.clone()],
                        entry: path.clone(),
                        exit: path,
                        views: 1,
                        seconds: 0,
                        device: device.to_owned(),
                        country: place.country.to_owned(),
                        province: place.province.to_owned(),
                        city: place.city.to_owned(),
                        dirty: true,
                    },
                );
            }
        }
    }

    /// Adds one beacon: visible seconds, screen bucket and clicks. Bots are
    /// ignored; a private visitor's beacon counts but touches no session.
    pub fn beacon(
        &self,
        b: &Beacon,
        user_agent: Option<&str>,
        client: &str,
        private: bool,
        now: DateTime<Utc>,
    ) {
        if ua::classify(user_agent).0 == "bot" {
            return;
        }
        let mut g = self.lock();
        self.rotate(&mut g, now);
        let day = g.day.clone();
        let key = (!private).then(|| self.key(&g.salt, client, user_agent.unwrap_or("")));
        let k = key.as_deref();
        let seconds = b.seconds.min(MAX_BEACON_SECONDS);

        if seconds > 0 || b.first {
            self.bump(
                &mut g,
                Agg::Page(day.clone(), b.path.clone()),
                Delta {
                    seconds: i64::from(seconds),
                    timed: i64::from(b.first),
                    ..Delta::default()
                },
            );
        }
        if b.first {
            self.bump(
                &mut g,
                Agg::Dim(day.clone(), "time", ua::time_bucket(seconds).to_owned()),
                Delta {
                    views: 1,
                    ..Delta::default()
                },
            );
            if let Some(w) = b.width {
                let bucket = ua::screen_bucket(w);
                let visitors = self.first(&mut g, k, "screen", bucket);
                self.bump(
                    &mut g,
                    Agg::Dim(day.clone(), "screen", bucket.to_owned()),
                    Delta {
                        views: 1,
                        visitors,
                        ..Delta::default()
                    },
                );
            }
        }
        for (kind, target) in &b.clicks {
            self.bump(
                &mut g,
                Agg::Click(
                    day.clone(),
                    b.path.clone(),
                    *kind,
                    label(target, CLICK_LABEL_MAX),
                ),
                Delta {
                    clicks: 1,
                    ..Delta::default()
                },
            );
        }

        let Some(key) = key else { return };
        if let Some(l) = g.live.get_mut(&key) {
            l.0 = now;
        }
        let idle = Duration::minutes(SESSION_IDLE_MINUTES);
        if let Some(s) = g.open.get_mut(&key)
            && now - s.last_at < idle
        {
            s.seconds += i64::from(seconds);
            s.last_at = now;
            s.dirty = true;
        }
    }

    /// Visitors seen in the last [`LIVE_WINDOW_SECS`], and per current page.
    pub fn live(&self, now: DateTime<Utc>) -> (i64, Vec<(String, i64)>) {
        let mut g = self.lock();
        let cutoff = now - Duration::seconds(i64::from(LIVE_WINDOW_SECS));
        g.live.retain(|_, (at, _)| *at > cutoff);
        let mut pages: HashMap<&str, i64> = HashMap::new();
        for (_, p) in g.live.values() {
            *pages.entry(p.as_str()).or_default() += 1;
        }
        let mut pages: Vec<(String, i64)> =
            pages.into_iter().map(|(p, n)| (p.to_owned(), n)).collect();
        pages.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        (g.live.len() as i64, pages)
    }

    /// When the latest view was counted since this process started, if any.
    pub fn last_view(&self) -> Option<DateTime<Utc>> {
        match self.last_view.load(Ordering::Relaxed) {
            0 => None,
            t => DateTime::from_timestamp(t, 0),
        }
    }

    /// Counts dropped because a bound was reached (a gauge).
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Writes the buffer, open sessions and sessions idle for 30 minutes
    /// (closed: their entry, exit, bounce and flow join the aggregates) in
    /// one transaction. Also rotates the salt when the day changed, so the
    /// old salt is gone within a minute of midnight even on a quiet site.
    /// Sessions left open by a previous run are closed on the first flush.
    /// On a database error the counts and closings go back for the next try.
    pub async fn flush(&self, pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<()> {
        let _one = self.flushing.lock().await;
        let mut orphans = Vec::new();
        if !self.orphans_closed.load(Ordering::SeqCst) {
            orphans = load_open(pool).await?;
        }
        let idle = Duration::minutes(SESSION_IDLE_MINUTES);
        let (aggs, open, mut closing) = {
            let mut g = self.lock();
            self.rotate(&mut g, now);
            let cutoff = now - Duration::seconds(i64::from(LIVE_WINDOW_SECS));
            g.live.retain(|_, (at, _)| *at > cutoff);
            let gone: Vec<String> = g
                .open
                .iter()
                .filter(|(_, s)| now - s.last_at >= idle)
                .map(|(k, _)| k.clone())
                .collect();
            for k in gone {
                if let Some(s) = g.open.remove(&k) {
                    g.closing.push(s);
                }
            }
            let open: Vec<Session> = g
                .open
                .values_mut()
                .filter(|s| s.dirty)
                .map(|s| {
                    s.dirty = false;
                    s.clone()
                })
                .collect();
            (
                std::mem::take(&mut g.aggs),
                open,
                std::mem::take(&mut g.closing),
            )
        };
        let had_orphans = !orphans.is_empty();
        closing.extend(orphans);
        if aggs.is_empty() && open.is_empty() && closing.is_empty() {
            self.orphans_closed.store(true, Ordering::SeqCst);
            return Ok(());
        }
        let mut closed_aggs: HashMap<Agg, Delta> = HashMap::new();
        for s in &closing {
            close_into(&mut closed_aggs, s);
        }
        match write(pool, &aggs, &closed_aggs, &open, &closing).await {
            Ok(()) => {
                self.orphans_closed.store(true, Ordering::SeqCst);
                Ok(())
            }
            Err(e) => {
                let mut g = self.lock();
                for (k, d) in aggs {
                    self.bump(&mut g, k, d);
                }
                for s in &open {
                    if let Some(o) = g.open.get_mut(&s.key) {
                        o.dirty = true;
                    }
                }
                // Orphans are reloaded from the database next time.
                let keep = if had_orphans {
                    closing.into_iter().filter(|s| !s.key.is_empty()).collect()
                } else {
                    closing
                };
                g.closing.extend(keep);
                Err(e)
            }
        }
    }
}

/// What closing one session adds to the aggregates.
fn close_into(m: &mut HashMap<Agg, Delta>, s: &Session) {
    let day = &s.day;
    m.entry(Agg::Daily(day.clone())).or_default().add(&Delta {
        sessions: 1,
        bounces: i64::from(s.views <= 1),
        seconds: s.seconds,
        ..Delta::default()
    });
    m.entry(Agg::Page(day.clone(), s.entry.clone()))
        .or_default()
        .add(&Delta {
            entries: 1,
            ..Delta::default()
        });
    m.entry(Agg::Page(day.clone(), s.exit.clone()))
        .or_default()
        .add(&Delta {
            exits: 1,
            ..Delta::default()
        });
    let steps: Vec<&String> = s.paths.iter().take(FLOW_DEPTH).collect();
    let steps = serde_json::to_string(&steps).unwrap_or_else(|_| "[]".into());
    m.entry(Agg::Flow(day.clone(), steps))
        .or_default()
        .add(&Delta {
            sessions: 1,
            ..Delta::default()
        });
}

type OpenRow = (String, String, String, String, String, i64, i64);

/// Sessions a previous run left open. Their key is blanked in memory: it can
/// never match again (the salt is gone), and it marks them as orphans.
async fn load_open(pool: &SqlitePool) -> anyhow::Result<Vec<Session>> {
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

fn kind_str<T: serde::Serialize>(k: &T) -> String {
    serde_json::to_value(k)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

async fn write(
    pool: &SqlitePool,
    aggs: &HashMap<Agg, Delta>,
    closed: &HashMap<Agg, Delta>,
    open: &[Session],
    closing: &[Session],
) -> anyhow::Result<()> {
    let mut tx = karb_core::db::begin_write_in(&pool).await?;
    for (s, done) in open
        .iter()
        .map(|s| (s, false))
        .chain(closing.iter().map(|s| (s, true)))
    {
        if s.key.is_empty() {
            // An orphan from a previous run: the row has everything.
            sqlx::query("UPDATE visit_session SET closed = 1 WHERE id = ?")
                .bind(&s.id)
                .execute(&mut *tx)
                .await?;
            continue;
        }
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
        .bind(to_db(s.started_at))
        .bind(to_db(s.last_at))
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
        .execute(&mut *tx)
        .await?;
    }
    for (k, d) in aggs.iter().chain(closed.iter()) {
        let q = match k {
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
            Agg::Flow(day, steps) => sqlx::query(
                "INSERT INTO visit_daily_flow (day, steps, sessions) VALUES (?, ?, ?) \
                 ON CONFLICT(day, steps) DO UPDATE SET sessions = sessions + excluded.sessions",
            )
            .bind(day)
            .bind(steps)
            .bind(d.sessions),
        };
        q.execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Flushes every 60 s; a failed flush keeps its counts for the next tick,
/// a panic restarts the task (H0-5).
pub fn spawn(state: AppState) {
    let tasks = state.tasks.clone();
    supervise_on(&tasks, "bazdid-flush", move || {
        let state = state.clone();
        async move {
            let mut tick = tokio::time::interval(FLUSH_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                state.maintenance.open().await;
                if let Err(e) = state.bazdid.flush(&state.pool, state.clock.now()).await {
                    tracing::warn!(error = %e, "bazdid flush failed; will retry");
                }
            }
        }
    });
}

/// Classifies a referrer host. `None` means internal (the site itself).
pub fn source_of(
    referrer_host: Option<String>,
    own_hosts: &[&str],
) -> Option<(String, SourceKind)> {
    let Some(host) = referrer_host.filter(|h| !h.is_empty()) else {
        return Some((String::new(), SourceKind::Direct));
    };
    if own_hosts.iter().any(|o| o.eq_ignore_ascii_case(&host)) {
        return None;
    }
    let bare = host.strip_prefix("www.").unwrap_or(&host);
    let is = |list: &[&str]| {
        list.iter().any(|d| {
            bare == *d || bare.ends_with(&format!(".{d}")) || bare.starts_with(&format!("{d}."))
        })
    };
    let kind = if is(&[
        "google",
        "bing.com",
        "yandex",
        "duckduckgo.com",
        "yahoo.com",
        "ecosia.org",
        "parsijoo.ir",
        "yooz.ir",
        "zarebin.ir",
        "search.brave.com",
        "baidu.com",
    ]) {
        SourceKind::Search
    } else if is(&[
        "t.me",
        "telegram.org",
        "telegram.me",
        "instagram.com",
        "facebook.com",
        "fb.com",
        "twitter.com",
        "x.com",
        "t.co",
        "linkedin.com",
        "lnkd.in",
        "eitaa.com",
        "rubika.ir",
        "ble.ir",
        "bale.ai",
        "aparat.com",
        "youtube.com",
        "youtu.be",
        "whatsapp.com",
        "wa.me",
        "virasty.com",
        "pinterest.com",
        "reddit.com",
        "threads.net",
    ]) {
        SourceKind::Social
    } else {
        SourceKind::Referral
    };
    Some((host, kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(y: i32, m: u32, d: u32, h: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, 0, 0).unwrap()
    }

    #[test]
    fn the_key_changes_at_local_midnight_and_on_restart() {
        let b = Bazdid::new("example.ir", chrono_tz::Asia::Tehran);
        let ua = "Mozilla/5.0 (X11; Linux x86_64) Firefox/130.0";
        // 2026-12-08 10:00 and 20:00 UTC are both 2026-12-08 in Tehran (UTC+3:30)…
        let a = b.key_for("5.6.7.8", ua, at(2026, 12, 8, 10));
        assert_eq!(a, b.key_for("5.6.7.8", ua, at(2026, 12, 8, 20)));
        assert_ne!(a, b.key_for("5.6.7.9", ua, at(2026, 12, 8, 10)));
        assert_ne!(a, b.key_for("5.6.7.8", "other", at(2026, 12, 8, 10)));
        // …20:30 UTC is past midnight in Tehran: a new day, a new salt.
        let next = Utc.with_ymd_and_hms(2026, 12, 8, 20, 31, 0).unwrap();
        let c = b.key_for("5.6.7.8", ua, next);
        assert_ne!(a, c);
        // Going "back" does not restore the old salt either.
        assert_ne!(a, b.key_for("5.6.7.8", ua, at(2026, 12, 8, 10)));
        // A restart (a new instance) never reproduces a key.
        let restarted = Bazdid::new("example.ir", chrono_tz::Asia::Tehran);
        assert_ne!(c, restarted.key_for("5.6.7.8", ua, next));
        assert_eq!(c.len(), 32);
    }

    #[test]
    fn sites_never_share_keys() {
        let now = at(2026, 12, 8, 10);
        let b = Bazdid::new("a.example.ir", chrono_tz::Asia::Tehran);
        let mut g = b.lock();
        b.rotate(&mut g, now);
        let salt = g.salt;
        drop(g);
        let other = Bazdid::new("b.example.ir", chrono_tz::Asia::Tehran);
        assert_ne!(
            b.key(&salt, "1.2.3.4", "ua"),
            other.key(&salt, "1.2.3.4", "ua")
        );
    }

    #[test]
    fn sources_are_classified() {
        let own = ["example.ir"];
        let s = |h: &str| source_of(Some(h.into()), &own).map(|x| x.1);
        assert_eq!(
            source_of(None, &own).unwrap(),
            (String::new(), SourceKind::Direct)
        );
        assert_eq!(s("example.ir"), None);
        assert_eq!(s("www.google.com"), Some(SourceKind::Search));
        assert_eq!(s("google.co.uk"), Some(SourceKind::Search));
        assert_eq!(s("t.me"), Some(SourceKind::Social));
        assert_eq!(s("l.instagram.com"), Some(SourceKind::Social));
        assert_eq!(s("news.example.com"), Some(SourceKind::Referral));
    }

    #[test]
    fn labels_are_cleaned_and_capped() {
        assert_eq!(label("  تماس \n با   ما\u{7} ", 60), "تماس با ما");
        assert_eq!(
            label(&"x".repeat(100), CLICK_LABEL_MAX).len(),
            CLICK_LABEL_MAX
        );
    }
}
