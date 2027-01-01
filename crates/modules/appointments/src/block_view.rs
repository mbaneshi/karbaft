//! `appointments.block`: what the booking block of a page shows for the
//! visitor's choices: `s` service, `p` who or `any`, `d` day, `w` the page of
//! days. They are passed back into the search and into links; nothing trusts
//! them. The program alone asks it, and it says nothing of a person booked.

use crate::browse::{FindSlots, FindSlotsInput};
use crate::code_page::encoded;
use crate::rows::booking_names;
use chrono::{DateTime, NaiveDate, Utc};
use karb_core::sdk::{
    CommandError, Lang, NamedRead, Read, Value, anyhow, jalali::latin_digits, json, portuguese,
};

/// The furthest page of days a link may ask for.
const MAX_PAGE: u32 = 30;

pub(crate) fn declared() -> NamedRead {
    NamedRead::new("appointments.block")
        .value("view")
        .gives(&[
            "s",
            "p",
            "d",
            "fixed",
            "no_sms",
            "empty_note",
            "service",
            "price",
            "any",
            "with",
            "day",
            "any_provider",
            "question",
            "zone",
            "change_provider",
            "change_day",
            "earlier",
            "later",
        ])
        .rows("services")
        .gives(&["id", "name"])
        .rows("providers")
        .gives(&["id", "name", "title"])
        .rows("days")
        .gives(&["date", "label", "free"])
        .rows("slots")
        .gives(&["token", "label"])
        .rows("questions")
        .gives(&["label", "required"])
        .narrow_by(&[
            "slug", "block", "lang", "now", "can_text", "s", "p", "d", "w", "service",
        ])
        .for_the_program()
        .load(|read, asked| Box::pin(view(read, asked)))
}

/// `?s=…&p=…` for a link back to the page.
fn back(chosen: &[(&str, Option<&str>)]) -> String {
    let one = |(k, v): &(&str, Option<&str>)| Some(format!("{k}={}", encoded((*v)?)));
    let words: Vec<String> = chosen.iter().filter_map(one).collect();
    format!("?{}", words.join("&"))
}

async fn view(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let text = |key: &str| asked[key].as_str();
    let now = text("now").and_then(|t| DateTime::parse_from_rfc3339(t).ok());
    let now = now.ok_or_else(|| anyhow::anyhow!("the block is told no time"))?;
    let lang: Lang = serde_json::from_value(asked["lang"].clone()).map_err(anyhow::Error::from)?;
    // The block's own service stands for the visitor's, and each step needs
    // the one before it.
    let s = text("service").or(text("s"));
    let p = s.and(text("p"));
    let is_day = |d: &&str| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok();
    let d = p.and(text("d").filter(is_day));
    let w = p.and(text("w")).and_then(|w| w.parse::<u32>().ok());
    let w = w.filter(|w| *w <= MAX_PAGE);

    let input = FindSlotsInput {
        service: s.map(str::to_owned),
        provider: p.map(str::to_owned),
        day: d.map(str::to_owned),
        page: w,
        staff: false,
    };
    let out = FindSlots::answer(read, &input, now.with_timezone(&Utc), false).await?;

    // Without a text message a service that needs the code cannot be booked
    // here: it is not offered, and a chosen one says so instead of showing a
    // form that fails at the end.
    let can_text = asked["can_text"] == true;
    let service = out.services.iter().find(|x| Some(x.id.as_str()) == s);
    let offered = || out.services.iter().filter(|x| can_text || !x.sms_code);
    let no_sms = !can_text
        && match service {
            Some(chosen) => chosen.sms_code,
            None => s.is_none() && offered().next().is_none() && !out.services.is_empty(),
        };
    let with = out.providers.iter().find(|x| Some(x.id.as_str()) == p);

    // The day names are Jalali and the times use Persian digits: another
    // language shows plain dates and Latin digits.
    let (fa, pt) = (lang == Lang::Fa, lang == Lang::Pt);
    let day_label = |date: &str, label: &str| match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        _ if fa => label.to_owned(),
        Ok(day) if pt => portuguese::weekday_day(day),
        _ => date.to_owned(),
    };
    let time_label = |label: &str| match (fa, pt) {
        (true, _) => label.to_owned(),
        (_, true) => portuguese::time(&latin_digits(label)),
        _ => latin_digits(label),
    };
    let day = out.days.iter().find(|x| Some(x.date.as_str()) == d);
    let zone = match s.filter(|_| pt) {
        Some(s) => {
            let names = booking_names(&mut read.records(), s, None, "").await?;
            names.timezone.as_deref().and_then(portuguese::zone)
        }
        None => None,
    };

    let days = |page: u32| {
        let page = Some(page).filter(|p| *p > 0).map(|p| p.to_string());
        back(&[("s", s), ("p", p), ("w", page.as_deref())])
    };
    let this_page = w.filter(|w| *w > 0).map(|w| w.to_string());
    Ok(json!({
        "view": {
            "s": s, "p": p, "d": d,
            "fixed": text("service").is_some(),
            "no_sms": no_sms,
            "empty_note": out.empty_note,
            "service": service.map(|x| &x.name),
            "price": service.map(|x| &x.price_text),
            "any": p == Some("any"),
            "with": with.map(|x| &x.name),
            "day": day.map(|x| day_label(&x.date, &x.label)),
            "any_provider": out.any_provider,
            "question": out.provider_question,
            "zone": zone,
            "change_provider": back(&[("s", s)]),
            "change_day": back(&[("s", s), ("p", p), ("w", this_page.as_deref())]),
            "earlier": out.more_before.then(|| days(out.page.saturating_sub(1))),
            "later": out.more_after.then(|| days(out.page + 1)),
        },
        "services": offered().map(|x| json!({"id": x.id, "name": x.name})).collect::<Vec<_>>(),
        "providers": out.providers.iter()
            .map(|x| json!({"id": x.id, "name": x.name, "title": x.title}))
            .collect::<Vec<_>>(),
        "days": out.days.iter()
            .map(|x| json!({"date": x.date, "label": day_label(&x.date, &x.label), "free": x.free}))
            .collect::<Vec<_>>(),
        "slots": out.slots.iter()
            .map(|x| json!({"token": x.token, "label": time_label(&x.label)}))
            .collect::<Vec<_>>(),
        "questions": service.iter().flat_map(|x| &x.questions)
            .map(|q| json!({"label": q.label, "required": q.required}))
            .collect::<Vec<_>>(),
    }))
}
