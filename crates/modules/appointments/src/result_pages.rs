//! `/b/{slug}/{block_id}/done/{booking}` and `…/ticket/{booking}`: what became
//! of a booking, for whoever holds its address: tracking code, status, service,
//! day and time, and on the ticket, a page to print, the place and the
//! provider. Never the patient's name or mobile (K6). Both are read while the
//! module is switched off too.

use crate::counts::booking_data;
use crate::notice::missing;
use crate::rows::{BookingNames, booking_names};
use chrono::{DateTime, Datelike, NaiveDate};
use karb_core::sdk::{
    Address, Answer, Lang, ModuleBuilder, PublicPage, Read, Refuse, Request, Value, Who, anyhow,
    async_trait, jalali, json, portuguese,
};

const fn page(path: &'static str, template: &'static str) -> PublicPage {
    PublicPage {
        path,
        // Asked through `Outcome::answer` alone.
        load: |_, _| Box::pin(async { Ok(Value::Null) }),
        template,
        intake: None,
    }
}

static DONE: PublicPage = page(
    "/b/{slug}/{block_id}/done/{booking}",
    "appointments/done.html",
);
static TICKET: PublicPage = page(
    "/b/{slug}/{block_id}/ticket/{booking}",
    "appointments/ticket.html",
);

struct Outcome(&'static PublicPage);

/// The day and the time of a booking, in the words of the page's language.
fn when(lang: Lang, booking: &Value, zone: chrono_tz::Tz) -> (Option<String>, Option<String>) {
    let (fa, pt) = (lang == Lang::Fa, lang == Lang::Pt);
    let text = |key: &str| booking[key].as_str().unwrap_or_default();
    let day = NaiveDate::parse_from_str(text("local_date"), "%Y-%m-%d").ok();
    let day = day.map(|d| {
        if fa {
            jalali::day_label(d)
        } else if pt {
            format!("{} de {}", portuguese::weekday_day(d), d.year())
        } else {
            d.format("%Y-%m-%d").to_string()
        }
    });
    let time = DateTime::parse_from_rfc3339(text("start_at"))
        .ok()
        .map(|t| {
            let hm = t.with_timezone(&zone).format("%H:%M").to_string();
            if fa {
                return jalali::persian_digits(&hm);
            }
            if !pt {
                return hm;
            }
            let hm = portuguese::time(&hm);
            match portuguese::zone(zone.name()) {
                Some(zone) => format!("{hm}, {zone}"),
                None => hm,
            }
        });
    (day, time)
}

/// What a booking is for, in words: its names, its day and its time.
pub(crate) async fn in_words(
    read: &mut Read,
    req: &Request,
    booking: &Value,
) -> Result<(BookingNames, Option<String>, Option<String>), Refuse> {
    let text = |key: &str| booking[key].as_str().unwrap_or_default();
    let (service, place) = (text("service"), Some(text("location")));
    let provider = text("provider");
    let names = booking_names(&mut read.records(), service, place, provider).await?;
    let site = read.site().await?;
    let zone = names.timezone.as_deref().and_then(|z| z.parse().ok());
    let zone = match zone {
        Some(zone) => zone,
        None => site
            .zone()
            .map_err(|e: anyhow::Error| Refuse::Failed(e.to_string()))?,
    };
    let (day, time) = when(req.lang().unwrap_or(site.lang), booking, zone);
    Ok((names, day, time))
}

/// The site's page the visitor came from, in the language of this one.
pub(crate) fn page_path(req: &Request, slug: &str) -> String {
    let prefix = req
        .lang()
        .map_or_else(String::new, |l| format!("/{}", l.as_str()));
    match (slug, prefix.is_empty()) {
        ("home", true) => "/".to_owned(),
        ("home", false) => prefix,
        _ => format!("{prefix}/{slug}"),
    }
}

/// Whether the published page holds the booking block the address names.
pub(crate) async fn on_page(read: &mut Read, req: &Request) -> Result<bool, Refuse> {
    let (slug, block) = (req.param("slug"), req.param("block_id"));
    let asked = json!({"slug": slug, "block": block, "type": "booking"});
    let found = read.ask("site.block", asked).await?.unwrap_or_default();
    Ok(!found["block"].is_null())
}

#[async_trait]
impl Address for Outcome {
    fn path(&self) -> &'static str {
        self.0.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(self.0)
    }
    fn private(&self) -> bool {
        true
    }
    fn begun(&self) -> bool {
        true
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let (slug, block, id) = (
            req.param("slug"),
            req.param("block_id"),
            req.param("booking"),
        );
        let mut read = req.read().await?;
        if !on_page(&mut read, &req).await? {
            return Ok(missing("booking.closed", "closed"));
        }
        let unknown = || Ok(missing("booking.unknown", "unknown"));
        let Some(booking) = booking_data(&mut read.records(), id).await? else {
            return unknown();
        };
        let text = |key: &str| booking[key].as_str().unwrap_or_default();
        if text("status") == "held" {
            return Ok(Answer::Go(format!("/b/{slug}/{block}/code/{id}")));
        }
        if text("tracking_code").is_empty() {
            return unknown();
        }
        let (names, day, time) = in_words(&mut read, &req, &booking).await?;
        let home = page_path(&req, slug);
        let BookingNames {
            service,
            place,
            address,
            provider,
            provider_title,
            ..
        } = names;
        Ok(Answer::Published {
            template: self.0.template,
            data: json!({
                "readable_while_off": true,
                "tracking_code": text("tracking_code"),
                "status": text("status"),
                "service": service, "day": day, "time": time,
                "provider": provider, "provider_title": provider_title,
                "place": place, "address": address,
                "home": home,
                "done": format!("/b/{slug}/{block}/done/{id}"),
                "ticket": format!("/b/{slug}/{block}/ticket/{id}"),
            }),
        })
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.address(Outcome(&DONE));
    m.address(Outcome(&TICKET));
    m.templates(&[
        (DONE.template, include_str!("../templates/done.html")),
        (TICKET.template, include_str!("../templates/ticket.html")),
    ]);
}
