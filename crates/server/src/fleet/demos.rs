//! Public demos: the door `GET /demo/{trade}` and the control room's check.
//!
//! The door sends a visitor to a demo only while the row is listed, its
//! address is one of our own hosts (tested again here), the site is nobody's
//! prospect and a check of that address, no older than half an hour, found
//! it ready. A listed demo that is not ready gets a page in this site's frame
//! that says so, with its still picture and a link to the home page, where
//! the request form is. Everything else is 404.
//!
//! The check asks each listed demo for its front page every ten minutes: a
//! GET with a short time limit, no redirect followed, a bounded read. Ready
//! means all of:
//!
//! - a whole 200 answer in time;
//! - a do-not-index signal and the sample line;
//! - no telephone link;
//! - the answer says it keeps no visitor data
//!   ([`crate::sample_site::INTAKE_HEADER`]), or the page links a privacy page
//!   on the same host that answers 200;
//! - every link on the same host answers 200, or redirects once to an address
//!   on the same host that answers 200. At most [`MAX_LINKS`] links, within a
//!   total time limit. No other host is asked.
//!
//! A page that breaks one of these rules puts the demo down at once, as does
//! an address that may no longer be listed (without any request). No answer,
//! a slow one or a front page of another status counts towards three in a
//! row. The row records the codes of what failed
//! ([`karb_module_fleet::demo_code`]).

use crate::app::AppState;
use crate::public::{base_ctx, fallback, not_found, server_error};
use crate::sample_site::{INTAKE_DISCARDED, INTAKE_HEADER, LINE_AR, LINE_EN, LINE_FA};
use crate::supervise::supervise_on;
use async_trait::async_trait;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, Method, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use karb_core::auth::Actor;
use karb_core::clock::to_db;
use karb_core::ctx::Ctx;
use karb_module_fleet::{
    CHECK_CAUSE, CheckResult, DemoRow, demo_code as code, demo_of, listed_demos,
    made_for_a_prospect, own_host, provision_zone,
};
use minijinja::context;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::MissedTickBehavior;
use url::Url;

const DEMO_TASK: &str = "fleet-demos";
/// How often a listed demo is asked.
pub const CHECK_EVERY_SECS: i64 = 600;
/// How often the task looks for a demo that is due (a new row waits no longer).
const TICK: Duration = Duration::from_secs(60);
const DOWN_AFTER: u32 = 3;
/// A passed check older than this opens no door.
const STALE_AFTER_SECS: i64 = 3 * CHECK_EVERY_SECS;
/// The most different same-host links a ready front page holds.
pub const MAX_LINKS: usize = 60;
/// The time all of a page's links have together.
const LINKS_TIMEOUT: Duration = Duration::from_secs(20);
/// The most of a demo's answer that is read.
pub const PROBE_BODY_LIMIT: usize = 512 * 1024;
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// What a demo answered.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    pub status: u16,
    /// Every `X-Robots-Tag` value, joined.
    pub robots: String,
    /// At most [`PROBE_BODY_LIMIT`] bytes.
    pub body: String,
    /// The answer was longer than what was read.
    pub truncated: bool,
    /// The [`INTAKE_HEADER`] value, if any.
    pub intake: String,
    /// The `Location` header, if any.
    pub location: Option<String>,
}

/// No whole answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeFailed {
    /// Not within the time limit.
    Slow,
    /// Refused or broken.
    Unreachable,
}

impl From<reqwest::Error> for ProbeFailed {
    fn from(e: reqwest::Error) -> ProbeFailed {
        if e.is_timeout() {
            ProbeFailed::Slow
        } else {
            ProbeFailed::Unreachable
        }
    }
}

/// How the check reaches a demo.
#[async_trait]
pub trait DemoProbe: Send + Sync {
    /// One GET of `url`, redirects not followed. The caller has already
    /// checked that `url` is one of our own hosts.
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed>;
}

pub struct HttpProbe {
    client: reqwest::Client,
}

impl HttpProbe {
    pub fn new() -> anyhow::Result<HttpProbe> {
        HttpProbe::with_timeout(PROBE_TIMEOUT)
    }

    /// `limit` covers each whole request, the body included.
    pub fn with_timeout(limit: Duration) -> anyhow::Result<HttpProbe> {
        let client = reqwest::Client::builder()
            .timeout(limit)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(HttpProbe { client })
    }
}

#[async_trait]
impl DemoProbe for HttpProbe {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        let mut res = self.client.get(url).send().await?;
        let status = res.status().as_u16();
        let header = |name: &str| {
            res.headers()
                .get_all(name)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .collect::<Vec<_>>()
                .join(",")
        };
        let (robots, intake) = (header("x-robots-tag"), header(INTAKE_HEADER));
        let location = res
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let mut body = Vec::new();
        let mut truncated = false;
        while let Some(chunk) = res.chunk().await? {
            let room = PROBE_BODY_LIMIT - body.len();
            body.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if chunk.len() > room {
                truncated = true;
                break;
            }
        }
        Ok(Answer {
            status,
            robots,
            body: String::from_utf8_lossy(&body).into_owned(),
            truncated,
            intake,
            location,
        })
    }
}

/// What one check found wrong; no codes means ready.
#[derive(Default)]
struct Verdict {
    codes: Vec<&'static str>,
    /// Down at once, without waiting for three in a row.
    at_once: bool,
}

impl Verdict {
    fn note(&mut self, code: &'static str) {
        if !self.codes.contains(&code) {
            self.codes.push(code);
        }
    }

    /// Something a visitor must not be sent to.
    fn broke(&mut self, code: &'static str) {
        self.note(code);
        self.at_once = true;
    }

    /// The demo did not give a usable answer.
    fn missed(code: &'static str) -> Verdict {
        Verdict {
            codes: vec![code],
            at_once: false,
        }
    }
}

fn no_answer(e: ProbeFailed) -> &'static str {
    match e {
        ProbeFailed::Slow => code::SLOW,
        ProbeFailed::Unreachable => code::UNREACHABLE,
    }
}

/// The character references a page may write an address with; anything else
/// stays as written.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let read = rest.find(';').filter(|end| *end <= 10).and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "colon" => ':',
                "sol" => '/',
                _ => {
                    let number = name.strip_prefix('#')?;
                    let value = match number.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => number.parse().ok()?,
                    };
                    char::from_u32(value)?
                }
            };
            Some((c, end + 1))
        });
        let (c, used) = read.unwrap_or(('&', 1));
        out.push(c);
        rest = &rest[used..];
    }
    out.push_str(rest);
    out
}

/// `(tag name, href)` of every tag that has one, quoted or not.
fn hrefs(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for tag in page.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or_default();
        let lower = tag.to_ascii_lowercase();
        let name = lower
            .split(|c: char| c.is_ascii_whitespace() || c == '/')
            .next()
            .unwrap_or_default();
        for (at, word) in lower.match_indices("href") {
            // An attribute of its own, not the tail of another's name.
            if !lower[..at].ends_with(|c: char| c.is_ascii_whitespace() || "\"'/".contains(c)) {
                continue;
            }
            let Some(value) = tag[at + word.len()..].trim_start().strip_prefix('=') else {
                continue;
            };
            let value = value.trim_start();
            let value = match value.chars().next() {
                Some(q @ ('"' | '\'')) => value[1..].split(q).next(),
                _ => value.split(|c: char| c.is_ascii_whitespace()).next(),
            };
            if let Some(value) = value {
                out.push((name.to_owned(), unescape(value).trim().to_owned()));
            }
        }
    }
    out
}

/// `href` as seen from `from`, when it stays on `from`'s own host: the
/// address to ask, always https, without the fragment.
fn same_host(from: &Url, href: &str) -> Option<Url> {
    let mut to = from.join(href).ok()?;
    let ours = matches!(to.scheme(), "http" | "https")
        && to.host_str() == from.host_str()
        && to.port().is_none()
        && to.username().is_empty()
        && to.password().is_none();
    if !ours {
        return None;
    }
    to.set_scheme("https").ok()?;
    to.set_fragment(None);
    Some(to)
}

fn says_noindex(a: &Answer) -> bool {
    a.robots.to_ascii_lowercase().contains("noindex")
        || a.body.to_ascii_lowercase().split('<').any(|tag| {
            let tag = tag.split('>').next().unwrap_or_default();
            tag.starts_with("meta ") && tag.contains("name=\"robots\"") && tag.contains("noindex")
        })
}

/// Whether `url` answers 200, itself or after one redirect on its own host.
async fn link_works(probe: &dyn DemoProbe, url: &Url) -> Result<bool, ProbeFailed> {
    let answer = probe.get(url.as_str()).await?;
    let to = match answer.status {
        200 => return Ok(true),
        301 | 302 | 303 | 307 | 308 => answer.location.and_then(|to| same_host(url, &to)),
        _ => None,
    };
    match to {
        Some(to) => Ok(probe.get(to.as_str()).await?.status == 200),
        None => Ok(false),
    }
}

/// Asks every link once; each result is kept in `seen`.
async fn ask_links(
    probe: &dyn DemoProbe,
    links: &[Url],
    seen: &mut BTreeMap<Url, Result<bool, ProbeFailed>>,
) {
    for url in links {
        let works = link_works(probe, url).await;
        seen.insert(url.clone(), works);
    }
}

/// Every rule of a ready demo, on the host the caller has validated.
async fn inspect(probe: &dyn DemoProbe, host: &str) -> Verdict {
    let Ok(front) = Url::parse(&format!("https://{host}/")) else {
        return Verdict::missed(code::UNREACHABLE);
    };
    let answer = match probe.get(front.as_str()).await {
        Ok(a) if a.status == 200 => a,
        Ok(_) => return Verdict::missed(code::STATUS),
        Err(e) => return Verdict::missed(no_answer(e)),
    };
    let mut verdict = Verdict::default();
    if answer.truncated {
        verdict.broke(code::TOO_LARGE);
    }
    if !says_noindex(&answer) {
        verdict.broke(code::NOINDEX);
    }
    if ![LINE_FA, LINE_AR, LINE_EN]
        .iter()
        .any(|line| answer.body.contains(line))
    {
        verdict.broke(code::STRIP);
    }
    let found = hrefs(&answer.body);
    if found
        .iter()
        .any(|(_, href)| href.to_ascii_lowercase().starts_with("tel:"))
    {
        verdict.broke(code::PHONE);
    }
    let mut links: Vec<Url> = Vec::new();
    let mut notices: Vec<Url> = Vec::new();
    for (tag, href) in &found {
        let Some(url) = same_host(&front, href) else {
            continue;
        };
        let last = url.path().rsplit('/').next();
        if tag == "a" && last == Some("privacy") {
            notices.push(url.clone());
        }
        // The front page itself has just answered.
        if url != front && !links.contains(&url) {
            links.push(url);
        }
    }
    if links.len() > MAX_LINKS {
        verdict.broke(code::LINKS);
        links.truncate(MAX_LINKS);
    }
    let mut seen = BTreeMap::new();
    let in_time = tokio::time::timeout(LINKS_TIMEOUT, ask_links(probe, &links, &mut seen))
        .await
        .is_ok();
    if !in_time {
        verdict.note(code::LINKS);
        verdict.note(code::SLOW);
    }
    for works in seen.values() {
        match works {
            Ok(true) => {}
            Ok(false) => verdict.broke(code::LINKS),
            // Not seen to be broken: it counts towards three in a row.
            Err(e) => {
                verdict.note(code::LINKS);
                verdict.note(no_answer(*e));
            }
        }
    }
    let keeps_nothing = answer.intake.trim().eq_ignore_ascii_case(INTAKE_DISCARDED);
    if !keeps_nothing && !notices.iter().any(|u| seen.get(u) == Some(&Ok(true))) {
        // Down at once unless a notice was simply not reached.
        let unreached = notices.iter().any(|u| !matches!(seen.get(u), Some(Ok(_))));
        if unreached {
            verdict.note(code::PRIVACY);
        } else {
            verdict.broke(code::PRIVACY);
        }
    }
    verdict
}

/// The host a listed row may send a visitor to, by today's rules, or the
/// code of the rule that says no.
async fn listable_host<'a>(
    state: &AppState,
    row: &'a DemoRow,
) -> anyhow::Result<Result<&'a str, &'static str>> {
    let mut conn = state.read_pool.acquire().await?;
    let Some(zone) = provision_zone(&mut conn).await? else {
        return Ok(Err(code::ADDRESS));
    };
    let Some(host) = own_host(&row.data.address, &zone) else {
        return Ok(Err(code::ADDRESS));
    };
    Ok(if made_for_a_prospect(&mut conn, host).await? {
        Err(code::PROSPECT)
    } else {
        Ok(host)
    })
}

fn due(row: &DemoRow, now: DateTime<Utc>) -> bool {
    row.current_check().is_none_or(|c| {
        DateTime::parse_from_rfc3339(&c.checked_at).map_or(true, |at| {
            (now - at.to_utc()).num_seconds() >= CHECK_EVERY_SECS
        })
    })
}

/// One round: every listed demo that is due at `now`. Errors are logged per
/// row and never stop the others.
pub async fn check_demos(state: &AppState, probe: &dyn DemoProbe, now: DateTime<Utc>) {
    if !state.modules.is_enabled("fleet") {
        return;
    }
    let rows = async {
        let mut conn = state.read_pool.acquire().await?;
        listed_demos(&mut conn).await
    };
    let rows = match rows.await {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "demo check: rows not read");
            return;
        }
    };
    for row in rows.iter().filter(|r| due(r, now)) {
        let host = match listable_host(state, row).await {
            Ok(h) => h,
            Err(e) => {
                tracing::warn!(demo = %row.id, error = %e, "demo check: rules not read");
                continue;
            }
        };
        let verdict = match host {
            Ok(host) => inspect(probe, host).await,
            Err(code) => {
                let mut verdict = Verdict::default();
                verdict.broke(code);
                verdict
            }
        };
        save(state, row, verdict, now).await;
    }
}

/// `fleet_demo.update` as the system actor, cause [`CHECK_CAUSE`].
async fn save(state: &AppState, row: &DemoRow, verdict: Verdict, now: DateTime<Utc>) {
    let last = row.current_check();
    let mut next = row.data.clone();
    next.failed = verdict.codes.join(" ");
    next.advice = verdict
        .codes
        .iter()
        .map(|c| code::advice(c))
        .collect::<Vec<_>>()
        .join("\n");
    (next.check_result, next.failures) = if verdict.codes.is_empty() {
        (CheckResult::Up, 0)
    } else if verdict.at_once {
        (CheckResult::Down, DOWN_AFTER)
    } else {
        let failures = last.map_or(0, |c| c.failures).saturating_add(1);
        let result = if failures >= DOWN_AFTER {
            CheckResult::Down
        } else {
            match last {
                Some(c) if c.up => CheckResult::Up,
                // Not up before: what it was, unless the address is new.
                Some(_) => row.data.check_result,
                None => CheckResult::Never,
            }
        };
        (result, failures)
    };
    next.checked_at = Some(to_db(now));
    let mut actor = Actor::system();
    actor.perms = vec!["fleet_demo:write".to_owned()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some(CHECK_CAUSE.to_owned()),
    };
    let input = json!({"id": row.id, "data": next, "version": row.version});
    if let Err(e) = state.commands.run(&ctx, "fleet_demo.update", input).await {
        tracing::warn!(demo = %row.id, error = %e.code(), "demo check: result not saved");
    }
}

/// Starts `fleet-demos` on the state's task board.
pub fn spawn_demo_checker(state: &AppState, probe: Arc<dyn DemoProbe>) {
    let app = state.clone();
    supervise_on(&state.tasks, DEMO_TASK, move || {
        let (app, probe) = (app.clone(), probe.clone());
        async move {
            let mut tick = tokio::time::interval(TICK);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                check_demos(&app, probe.as_ref(), app.clock.now()).await;
            }
        }
    });
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/demo/{trade}", get(door))
}

fn trade_shape_ok(trade: &str) -> bool {
    (1..=40).contains(&trade.len()) && trade.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

fn private(mut res: Response) -> Response {
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

async fn door(
    State(state): State<AppState>,
    Path(trade): Path<String>,
    method: Method,
    uri: Uri,
) -> Response {
    // Without the module the address is like any other the site does not have.
    if !state.modules.is_enabled("fleet") {
        return fallback(State(state), method, uri).await;
    }
    if !trade_shape_ok(&trade) {
        return private(not_found(&state).await);
    }
    let found = async {
        let row = {
            let mut conn = state.read_pool.acquire().await?;
            demo_of(&mut conn, &trade).await?
        };
        let Some(row) = row.filter(|r| r.data.listed) else {
            return Ok(None);
        };
        let host = listable_host(&state, &row).await?.ok().map(str::to_owned);
        anyhow::Ok(host.map(|h| (row, h)))
    };
    let (row, host) = match found.await {
        Ok(Some(found)) => found,
        Ok(None) => return private(not_found(&state).await),
        Err(e) => return server_error(&state, "demo door", &e),
    };
    let now = state.clock.now();
    let ready = row.current_check().is_some_and(|c| {
        c.up && DateTime::parse_from_rfc3339(&c.checked_at)
            .is_ok_and(|at| (now - at.to_utc()).num_seconds() <= STALE_AFTER_SECS)
    });
    if ready {
        // Built from the validated host: nothing from the request is in it.
        return private(match HeaderValue::try_from(format!("https://{host}/")) {
            Ok(to) => (StatusCode::FOUND, [(header::LOCATION, to)]).into_response(),
            Err(e) => server_error(&state, "demo redirect", &e),
        });
    }
    let (site, theme) = base_ctx(&state).await;
    let ctx = context! { site, theme, title => row.data.title, still => row.data.still };
    private(match state.renderer.render("demo_down.html", ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => server_error(&state, "demo_down.html", &e),
    })
}
