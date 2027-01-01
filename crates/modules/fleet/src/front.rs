//! The rules a demo's front page must keep to be ready. Ready means all of:
//!
//! - a whole 200 answer in time;
//! - a do-not-index signal and the sample line;
//! - no telephone link;
//! - the answer says it keeps no visitor data;
//! - every link on the same host answers 200, or redirects once to an address
//!   on the same host that answers 200. At most [`MAX_LINKS`] links, within a
//!   total time limit. No other host is asked.

use crate::demo::code;
use karb_fleet_net::{Answer, DemoProbe, ProbeFailed};
use std::collections::BTreeMap;
use std::time::Duration;
use url::Url;

/// What a sample site says of itself; the server writes it, so it names it.
#[derive(Clone, Copy)]
pub struct Sample<'a> {
    /// The sample line, one of these.
    pub lines: &'a [&'a str],
    /// The intake header's value of a site that keeps no visitor data.
    pub intake_discarded: &'a str,
}

/// The most different same-host links a ready front page holds.
pub const MAX_LINKS: usize = 60;
/// The time all of a page's links have together.
const LINKS_TIMEOUT: Duration = Duration::from_secs(20);

/// What one check found wrong; no codes means ready.
#[derive(Default)]
pub(crate) struct Verdict {
    pub codes: Vec<&'static str>,
    /// Down at once, without waiting for three in a row.
    pub at_once: bool,
}

impl Verdict {
    fn note(&mut self, code: &'static str) {
        if !self.codes.contains(&code) {
            self.codes.push(code);
        }
    }

    /// Something a visitor must not be sent to.
    /// What broke a rule without a page being asked.
    pub(crate) fn broken(code: &'static str) -> Verdict {
        let mut verdict = Verdict::default();
        verdict.broke(code);
        verdict
    }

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

/// The `href` of every tag that has one, quoted or not.
fn hrefs(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    for tag in page.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or_default();
        let lower = tag.to_ascii_lowercase();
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
                out.push(unescape(value).trim().to_owned());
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
pub(crate) async fn inspect(probe: &dyn DemoProbe, host: &str, sample: &Sample<'_>) -> Verdict {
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
    if !sample.lines.iter().any(|line| answer.body.contains(line)) {
        verdict.broke(code::STRIP);
    }
    let found = hrefs(&answer.body);
    if found
        .iter()
        .any(|href| href.to_ascii_lowercase().starts_with("tel:"))
    {
        verdict.broke(code::PHONE);
    }
    let mut links: Vec<Url> = Vec::new();
    for href in &found {
        let Some(url) = same_host(&front, href) else {
            continue;
        };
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
    if !answer
        .intake
        .trim()
        .eq_ignore_ascii_case(sample.intake_discarded)
    {
        verdict.broke(code::INTAKE);
    }
    verdict
}
