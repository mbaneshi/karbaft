//! `/b/{slug}/{block_id}/code/{booking}`: the page that asks for the code of a
//! held time, and `…/confirm`, where its form is sent. The code is never
//! logged and never shown again; the page says the service, day and time and
//! never the patient's name or mobile (K6).

use crate::confirm::Confirm;
use crate::counts::booking_data;
use crate::notice;
use crate::result_pages::{in_words, on_page, page_path};
use chrono::{DateTime, NaiveDate, Utc};
use karb_core::sdk::{
    Address, Answer, Command, CommandError, Lang, Method, ModuleBuilder, PublicPage, Read, Refuse,
    Request, Takes, Value, Who, async_trait, jalali, json,
};
use std::time::Duration;

/// What one address sends in ten minutes, taking a time and confirming it:
/// generous, because one visitor may retry a typo or a code, and many share
/// one address (spec §5.5).
pub const SENDS: &str = "sends";
/// Wrong codes from one address in fifteen minutes.
pub const WRONG_CODES: &str = "wrong_codes";

/// Statuses the done page shows a booking for.
const DONE: [&str; 3] = ["booked", "confirmed", "pending_approval"];

const CODE: &str = "appointments/code.html";
const EXPIRED: &str = "appointments/expired.html";

const fn page(path: &'static str) -> PublicPage {
    PublicPage {
        path,
        // Asked through the address's `answer` alone.
        load: |_, _| Box::pin(async { Ok(Value::Null) }),
        template: CODE,
        intake: None,
    }
}

static ASKS: PublicPage = page("/b/{slug}/{block_id}/code/{booking}");
static CONFIRMS: PublicPage = page("/b/{slug}/{block_id}/confirm");

/// The address of `step` for this block, without a language before it.
fn step(req: &Request, step: &str) -> String {
    format!("/b/{}/{}/{step}", req.param("slug"), req.param("block_id"))
}

fn closed() -> Answer {
    notice::missing("booking.closed", "closed")
}

fn shown(status: u16, template: &'static str, data: Value) -> Answer {
    Answer::Page {
        status,
        template,
        data,
        path: "/b",
    }
}

/// The page with the form; `error` is what it says at the field.
async fn asks_for_code(
    read: &mut Read,
    req: &Request,
    (id, booking): (&str, Option<Value>),
    (status, error): (u16, Value),
) -> Result<Answer, Refuse> {
    let (service, day, time) = match booking {
        Some(booking) => {
            let (names, day, time) = in_words(read, req, &booking).await?;
            (names.service, day, time)
        }
        None => (None, None, None),
    };
    let prefix = req.lang().map(|l| format!("/{}", l.as_str()));
    let action = prefix.unwrap_or_default() + &step(req, "confirm");
    let data = json!({
        "action": action, "booking": id, "error": error,
        "service": service, "day": day, "time": time,
    });
    Ok(shown(status, CODE, data))
}

/// The time is free again: a link back to the page with what was chosen.
fn expired(req: &Request, booking: &Value) -> Answer {
    let chosen = |key: &str| {
        let value = booking[key].as_str().map(str::trim);
        value.filter(|v| !v.is_empty() && v.len() <= 100)
    };
    let day = |d: &&str| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok();
    let (s, p) = (chosen("service"), chosen("provider"));
    let p = s.and(p);
    let d = p.and(chosen("local_date").filter(day));
    let words = [("s", s), ("p", p), ("d", d)];
    let words = words
        .iter()
        .filter_map(|(k, v)| Some(format!("{k}={}", encoded((*v)?))));
    let words = words.collect::<Vec<_>>().join("&");
    let ask = if words.is_empty() { "" } else { "?" };
    let page = page_path(req, req.param("slug"));
    let back = format!("{page}{ask}{words}#{}", req.param("block_id"));
    shown(410, EXPIRED, json!({"back": back}))
}

/// `text` as a value in an address.
pub(crate) fn encoded(text: &str) -> String {
    let one = |b: u8| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => {
            char::from(b).to_string()
        }
        b' ' => "+".to_owned(),
        b => format!("%{b:02X}"),
    };
    text.bytes().map(one).collect()
}

fn is_done(booking: &Value) -> bool {
    booking["status"]
        .as_str()
        .is_some_and(|s| DONE.contains(&s))
}

struct AsksForCode;

#[async_trait]
impl Address for AsksForCode {
    fn path(&self) -> &'static str {
        ASKS.path
    }
    fn who(&self) -> Who {
        Who::Visitor(Confirm::PERMISSION)
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&ASKS)
    }
    fn private(&self) -> bool {
        true
    }
    fn begun(&self) -> bool {
        true
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        if req.switched_off() || !on_page(&mut read, &req).await? {
            return Ok(closed());
        }
        let id = req.param("booking");
        let Some(booking) = booking_data(&mut read.records(), id).await? else {
            return Ok(notice::missing("booking.unknown", "unknown"));
        };
        if is_done(&booking) {
            return Ok(Answer::Go(step(&req, &format!("done/{id}"))));
        }
        let until = booking["hold_expires_at"].as_str();
        let until = until.and_then(|t| DateTime::parse_from_rfc3339(t).ok());
        let held =
            booking["status"] == "held" && until.is_some_and(|t| t.with_timezone(&Utc) > req.now());
        if !held {
            return Ok(expired(&req, &booking));
        }
        let asked = (id, Some(booking));
        asks_for_code(&mut read, &req, asked, (200, Value::Null)).await
    }
}

struct Confirms;

/// First value of a form's field, trimmed.
fn first<'a>(sent: &'a [(String, String)], name: &str) -> &'a str {
    let found = sent.iter().find(|(k, _)| k == name);
    found.map_or("", |(_, v)| v.trim())
}

#[async_trait]
impl Address for Confirms {
    fn path(&self) -> &'static str {
        CONFIRMS.path
    }
    fn who(&self) -> Who {
        Who::Visitor(Confirm::PERMISSION)
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        Takes::Form(16 * 1024)
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&CONFIRMS)
    }
    fn private(&self) -> bool {
        true
    }
    fn begun(&self) -> bool {
        true
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let sent: Vec<(String, String)> = req.body()?;
        let mut read = req.read().await?;
        if req.switched_off() || !on_page(&mut read, &req).await? {
            return Ok(closed());
        }
        let base = read.site().await?.address.unwrap_or_default();
        // What the page shows is read after the command.
        drop(read);
        // `said`: the words, where they are not those of the title.
        let many = |code: &'static str, said: &'static str| {
            move |no: Refuse| match no {
                Refuse::Full(wait) => {
                    let mut data = notice::data(code, "many");
                    data["said"] = json!(said);
                    let template = notice::TEMPLATE;
                    Refuse::FullPage {
                        wait,
                        template,
                        data,
                    }
                }
                no => no,
            }
        };
        let _ = req
            .limit(&[(SENDS, req.caller())])
            .map_err(many("intake.rate_limited", "many"))?;
        // Taken first and given back unless the code was wrong: of many sent
        // at once none passes uncounted.
        let wrong = req
            .limit(&[(WRONG_CODES, req.caller())])
            .map_err(many("booking.wrong_limited", "wrongmany"))?;

        let id = first(&sent, "booking");
        let input = json!({"booking": id, "code": first(&sent, "code"), "cancel_base": base});
        let done = req.run(Confirm::NAME, input).await;
        let refused = match &done {
            Err(CommandError::Invalid(e)) => e.codes.get("").cloned().unwrap_or_default(),
            _ => String::new(),
        };
        let refused = refused.as_str();
        if !matches!(refused, "code.wrong" | "code.burnt") {
            wrong.give_back();
        }
        let e = match done {
            Ok(_) => return Ok(Answer::Go(step(&req, &format!("done/{id}")))),
            Err(e) => e,
        };
        let mut read = req.read().await?;
        let booking = booking_data(&mut read.records(), id).await?;
        match (e, refused) {
            (_, "hold.unknown") => match booking.as_ref().is_some_and(is_done) {
                // Sent twice: the first one booked it.
                true => Ok(Answer::Go(step(&req, &format!("done/{id}")))),
                false => Ok(notice::missing("booking.unknown", "unknown")),
            },
            (_, "hold.expired" | "code.burnt") => Ok(expired(&req, &booking.unwrap_or_default())),
            (CommandError::Invalid(e), "code.wrong") => {
                // The message is ours (`left=<n>`), not the visitor's.
                let left = e.messages.get("").and_then(|m| m.strip_prefix("left="));
                let left = left.and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
                let mut left = left.to_string();
                let fa = req.lang().unwrap_or(read.site().await?.lang) == Lang::Fa;
                if fa {
                    left = jalali::persian_digits(&left);
                }
                let said = (200, json!({"left": left}));
                asks_for_code(&mut read, &req, (id, booking), said).await
            }
            (CommandError::Busy, _) => {
                let said = (503, json!({"busy": true}));
                asks_for_code(&mut read, &req, (id, booking), said).await
            }
            (
                CommandError::Invalid(_)
                | CommandError::Forbidden { .. }
                | CommandError::NotFound(_)
                | CommandError::ModuleDisabled
                | CommandError::ModuleUnknown,
                _,
            ) => Ok(closed()),
            (e, _) => Err(e.into()),
        }
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.limit(SENDS, 30, Duration::from_secs(10 * 60));
    m.limit(WRONG_CODES, 20, Duration::from_secs(15 * 60));
    m.address(AsksForCode);
    m.address(Confirms);
    m.templates(&[
        (CODE, include_str!("../templates/code.html")),
        (EXPIRED, include_str!("../templates/expired.html")),
    ]);
}
