//! The sales numbers (#377): counts from the CRM's own deals, activities,
//! payments and recorded stage changes. The same counts the dashboard's page
//! works out in the browser (`routes/sales/numbers/logic.ts`), here where the
//! data is. Today one door serves them, `GET /v1/reads/{name}`, to a signed-in
//! person; an assistant and an app have none yet.
//! `sales_numbers_cases.json` holds made-up data with the answers both give.

use crate::{AcquisitionSource, CUSTOMER_STAGES, LEGACY_STAGES, Stage};
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use karb_core::sdk::{
    CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The pioneer goal of #377: ten paying clinics.
const GOAL_WON: u64 = 10;
const DAYS: u64 = 14;
const WEEKS: u64 = 8;

/// The deal's stages in the order of the funnel, the two legacy ones included.
const STAGES: [&str; 16] = [
    "discovered",
    "qualified",
    "demo_prepared",
    "ready_for_contact",
    "contacted",
    "responded",
    "meeting",
    "demo",
    "proposal",
    "negotiation",
    "won",
    "payment_received",
    "onboarding",
    "delivered",
    "active",
    "lost",
];

/// The steps of the funnel whose conversion is shown.
const STEPS: [(&str, &str); 5] = [
    ("qualified", "contacted"),
    ("contacted", "responded"),
    ("responded", "meeting"),
    ("meeting", "proposal"),
    ("proposal", "payment_received"),
];

/// A record: its id and data.
struct Row {
    id: String,
    data: Value,
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

/// The day of a stored instant in `tz`; `None` when it is not a date.
fn day_of(at: &str, tz: chrono_tz::Tz) -> Option<NaiveDate> {
    if let Ok(t) = DateTime::parse_from_rfc3339(at) {
        return Some(t.with_timezone(&tz).date_naive());
    }
    // A bare date is its midnight in UTC, as the browser reads it.
    let day = NaiveDate::parse_from_str(at, "%Y-%m-%d").ok()?;
    let midnight = day.and_hms_opt(0, 0, 0)?.and_utc();
    Some(midnight.with_timezone(&tz).date_naive())
}

/// The Saturday that starts the week of `day` (the Iranian week).
fn week_start(day: NaiveDate) -> NaiveDate {
    let back = (day.weekday().num_days_from_sunday() + 1) % 7;
    day - Days::new(u64::from(back))
}

#[derive(Default, Clone, Copy)]
struct Counts {
    calls: u64,
    messages: u64,
    replies: u64,
    demos: u64,
}

impl Counts {
    /// A note, a meeting and an opened link add to none.
    fn bump(&mut self, kind: &str) {
        match kind {
            "call" => self.calls += 1,
            "message" | "outreach_sent" => self.messages += 1,
            "reply" => self.replies += 1,
            "demo" => self.demos += 1,
            _ => {}
        }
    }
}

struct Payment {
    opportunity: String,
    business: String,
    amount_rial: i64,
}

impl Payment {
    /// The deal's own business when a payment names none.
    fn payer(&self) -> &str {
        if self.business.is_empty() {
            &self.opportunity
        } else {
            &self.business
        }
    }
}

struct Facts {
    deals: Vec<Row>,
    /// `None`: the caller may not read activities, so what needs them is unknown.
    activities: Option<Vec<Row>>,
    payments: Vec<Payment>,
    /// `(deal, stage moved to)`, oldest first.
    changes: Vec<(String, String)>,
}

fn stage_of(deal: &Row) -> &str {
    let stage = text(&deal.data, "stage");
    if STAGES.contains(&stage) {
        stage
    } else {
        "discovered"
    }
}

fn at(stage: &str) -> usize {
    STAGES.iter().position(|s| *s == stage).unwrap_or(0)
}

fn daily(facts: &Facts, today: NaiveDate, tz: chrono_tz::Tz) -> Vec<(NaiveDate, Counts)> {
    let mut days: Vec<(NaiveDate, Counts)> = (0..DAYS)
        .rev()
        .map(|n| (today - Days::new(n), Counts::default()))
        .collect();
    for a in facts.activities.iter().flatten() {
        if let Some(day) = day_of(text(&a.data, "occurred_at"), tz)
            && let Some((_, c)) = days.iter_mut().find(|(d, _)| *d == day)
        {
            c.bump(text(&a.data, "kind"));
        }
    }
    days
}

fn weekly(facts: &Facts, today: NaiveDate, tz: chrono_tz::Tz) -> Vec<(NaiveDate, Counts, u64)> {
    let current = week_start(today);
    let mut weeks: Vec<(NaiveDate, Counts, u64)> = (0..WEEKS)
        .rev()
        .map(|n| (current - Days::new(n * 7), Counts::default(), 0))
        .collect();
    for a in facts.activities.iter().flatten() {
        if let Some(day) = day_of(text(&a.data, "occurred_at"), tz)
            && let Some(row) = weeks.iter_mut().find(|w| w.0 == week_start(day))
        {
            row.1.bump(text(&a.data, "kind"));
        }
    }
    // A won deal counts in the week it was closed.
    for o in &facts.deals {
        if CUSTOMER_STAGES.contains(&text(&o.data, "stage"))
            && let Some(day) = day_of(text(&o.data, "won_at"), tz)
            && let Some(row) = weeks.iter_mut().find(|w| w.0 == week_start(day))
        {
            row.2 += 1;
        }
    }
    weeks
}

/// The deals as they stand now, and the contacts over `days`.
fn totals(facts: &Facts, days: &[(NaiveDate, Counts)]) -> Value {
    let (mut open, mut with_demo, mut won, mut value, mut lost) = (0u64, 0u64, 0u64, 0i64, 0u64);
    for o in &facts.deals {
        let stage = text(&o.data, "stage");
        if CUSTOMER_STAGES.contains(&stage) {
            won += 1;
            value = value.saturating_add(o.data["won_value_rial"].as_i64().unwrap_or(0));
        } else if stage == "lost" {
            lost += 1;
        } else {
            open += 1;
        }
        if !text(&o.data, "demo_url").is_empty() {
            with_demo += 1;
        }
    }
    let sum = |f: fn(&Counts) -> u64| days.iter().map(|(_, c)| f(c)).sum::<u64>();
    let (calls, messages, replies) = (sum(|c| c.calls), sum(|c| c.messages), sum(|c| c.replies));
    let read = facts.activities.is_some();
    // Replies per hundred messages, rounded half up as the page rounds.
    let rate = (read && messages > 0)
        .then(|| (replies as f64 / messages as f64 * 100.0 + 0.5).floor() as u64);
    json!({
        "open": open, "with_demo": with_demo, "won": won, "won_value_rial": value,
        "lost": lost, "goal": GOAL_WON,
        "contacts": read.then_some(calls + messages),
        "replies": read.then_some(replies),
        "reply_rate": rate,
    })
}

/// The founder's commercial counts: each comes from a deal's present stage, a
/// recorded activity or a recorded payment; a lost deal counts only as lost.
fn commercial(facts: &Facts) -> Value {
    let with_kind = |kind: &str| -> HashSet<&str> {
        let of_kind = facts.activities.iter().flatten();
        of_kind
            .filter(|a| text(&a.data, "kind") == kind)
            .map(|a| text(&a.data, "opportunity"))
            .collect()
    };
    let (replied, shown) = (with_kind("reply"), with_kind("demo"));
    let read = facts.activities.is_some();
    let paid: HashSet<&str> = facts
        .payments
        .iter()
        .map(|p| p.opportunity.as_str())
        .collect();
    let (mut qualified, mut conversations, mut prepared, mut presented) = (0u64, 0u64, 0u64, 0u64);
    let (mut proposals, mut negotiations, mut unverified, mut lost) = (0u64, 0u64, 0u64, 0u64);
    let mut legacy: HashMap<&str, u64> = HashMap::new();
    let mut reasons: BTreeMap<String, u64> = BTreeMap::new();
    for o in &facts.deals {
        let stage = stage_of(o);
        let id = o.id.as_str();
        if LEGACY_STAGES.contains(&stage) {
            *legacy.entry(stage).or_default() += 1;
        }
        prepared += u64::from(!text(&o.data, "demo_url").is_empty());
        presented += u64::from(shown.contains(id));
        if stage == "lost" {
            lost += 1;
            let reason = text(&o.data, "lost_reason").trim().to_owned();
            *reasons.entry(reason).or_default() += 1;
            conversations += u64::from(replied.contains(id));
            continue;
        }
        qualified += u64::from(at(stage) >= at("qualified"));
        conversations += u64::from(replied.contains(id) || at(stage) >= at("responded"));
        proposals += u64::from(at(stage) >= at("proposal"));
        negotiations += u64::from(stage == "negotiation");
        unverified += u64::from(CUSTOMER_STAGES.contains(&stage) && !paid.contains(id));
    }
    let legacy: Vec<Value> = LEGACY_STAGES
        .iter()
        .filter_map(|s| legacy.get(s).map(|n| json!({"stage": s, "count": n})))
        .collect();
    // Most frequent first; equal counts keep the order of the text, which a
    // screen may re-order by its language's alphabet.
    let mut reasons: Vec<(String, u64)> = reasons.into_iter().collect();
    reasons.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let reasons: Vec<Value> = reasons
        .into_iter()
        .map(|(reason, count)| json!({"reason": reason, "count": count}))
        .collect();
    let payers: HashSet<&str> = facts.payments.iter().map(Payment::payer).collect();
    let collected = facts
        .payments
        .iter()
        .fold(0i64, |sum, p| sum.saturating_add(p.amount_rial));
    json!({
        "qualified": qualified,
        "conversations": read.then_some(conversations),
        "demos_prepared": prepared,
        "demos_presented": read.then_some(presented),
        "proposals": proposals,
        "negotiations": negotiations,
        "paying": payers.len(),
        "unverified": unverified,
        "collected_rial": collected,
        "goal": GOAL_WON,
        "lost": lost,
        "legacy": legacy,
        "lost_reasons": reasons,
    })
}

/// From recorded changes only: a deal that skipped a stage, or reached it
/// before recording began, is not taken to have passed it.
fn conversions(changes: &[(String, String)]) -> Vec<Value> {
    let mut paths: HashMap<&str, Vec<&str>> = HashMap::new();
    for (deal, to) in changes {
        paths.entry(deal).or_default().push(to);
    }
    STEPS
        .iter()
        .map(|(from, to)| {
            let (mut entered, mut moved) = (0u64, 0u64);
            for path in paths.values() {
                if let Some(start) = path.iter().position(|s| s == from) {
                    entered += 1;
                    moved += u64::from(path[start + 1..].contains(to));
                }
            }
            json!({"from": from, "to": to, "entered": entered, "moved": moved})
        })
        .collect()
}

fn stages(deals: &[Row]) -> Value {
    let mut out: BTreeMap<&str, u64> = STAGES.iter().map(|s| (*s, 0)).collect();
    for o in deals {
        *out.entry(stage_of(o)).or_default() += 1;
    }
    json!(out)
}

/// Deals and paying businesses by acquisition source, most deals first.
fn by_source(facts: &Facts) -> Vec<Value> {
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for o in &facts.deals {
        let source = text(&o.data, "acquisition_source");
        let source = if source.is_empty() { "unknown" } else { source };
        groups.entry(source).or_default().push(&o.id);
    }
    let mut groups: Vec<(&str, Vec<&str>)> = groups.into_iter().collect();
    groups.sort_by_key(|(_, deals)| std::cmp::Reverse(deals.len()));
    groups
        .into_iter()
        .map(|(source, deals)| {
            let paying: HashSet<&str> = facts
                .payments
                .iter()
                .filter(|p| deals.contains(&p.opportunity.as_str()))
                .map(Payment::payer)
                .collect();
            json!({"source": source, "deals": deals.len(), "paying": paying.len()})
        })
        .collect()
}

/// The whole answer for `facts` as of `now`, in the site's zone.
fn numbers(facts: &Facts, now: DateTime<Utc>, tz: chrono_tz::Tz) -> Value {
    let today = now.with_timezone(&tz).date_naive();
    let days = daily(facts, today, tz);
    let counts = |day: &NaiveDate, c: &Counts| {
        json!({"day": day.to_string(), "calls": c.calls, "messages": c.messages,
               "replies": c.replies, "demos": c.demos})
    };
    let weeks: Vec<Value> = weekly(facts, today, tz)
        .iter()
        .map(|(week, c, won)| {
            json!({"week": week.to_string(), "calls": c.calls, "messages": c.messages,
                   "replies": c.replies, "demos": c.demos, "won": won})
        })
        .collect();
    json!({
        "activities_read": facts.activities.is_some(),
        "commercial": commercial(facts),
        "stages": stages(&facts.deals),
        "conversion": conversions(&facts.changes),
        "sources": by_source(facts),
        "totals": totals(facts, &days),
        "days": days.iter().map(|(d, c)| counts(d, c)).collect::<Vec<_>>(),
        "weeks": weeks,
    })
}

/// The deals as they stand now.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Numbers {
    #[schemars(extend("x-label" = "ثبت تغییر مرحله از", "x-widget" = "datetime"))]
    since: String,
    #[schemars(extend("x-label" = "مشتری بالقوهٔ مناسب"))]
    qualified: u64,
    #[schemars(extend("x-label" = "گفت‌وگو"))]
    conversations: Option<u64>,
    #[schemars(extend("x-label" = "دموی آماده"))]
    demos_prepared: u64,
    #[schemars(extend("x-label" = "پیشنهاد فرستاده‌شده"))]
    proposals: u64,
    #[schemars(extend("x-label" = "در مذاکره"))]
    negotiations: u64,
    #[schemars(extend("x-label" = "مشتری پرداخت‌کرده"))]
    paying: u64,
    #[schemars(extend("x-label" = "در مرحلهٔ پرداخت یا بعد از آن، بدون پرداخت ثبت‌شده"))]
    unverified: u64,
    #[schemars(extend("x-label" = "مبلغ دریافت‌شده", "x-money" = true))]
    collected_rial: i64,
    #[schemars(extend("x-label" = "هدف مشتری"))]
    goal: u64,
    #[schemars(extend("x-label" = "از دست رفته"))]
    lost: u64,
    #[schemars(extend("x-label" = "فرصت باز"))]
    open: u64,
    #[schemars(extend("x-label" = "فرصت با دمو"))]
    with_demo: u64,
    #[schemars(extend("x-label" = "فرصت در مرحلهٔ مشتری"))]
    won: u64,
    #[schemars(extend("x-label" = "ارزش قراردادها", "x-money" = true))]
    won_value_rial: i64,
}

/// How many deals stand at a stage.
#[derive(Serialize, Deserialize, JsonSchema)]
struct AtStage {
    #[schemars(with = "Stage", extend("x-label" = "مرحله"))]
    stage: String,
    #[schemars(extend("x-label" = "تعداد"))]
    count: u64,
}

/// How many deals were lost for a reason; empty: none was written.
#[derive(Serialize, Deserialize, JsonSchema)]
struct LostReason {
    #[schemars(extend("x-label" = "چرا از دست رفت"))]
    reason: String,
    #[schemars(extend("x-label" = "تعداد"))]
    count: u64,
}

/// From one stage to a later one, by recorded changes.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Conversion {
    #[schemars(with = "Stage", extend("x-label" = "از مرحله"))]
    from: String,
    #[schemars(with = "Stage", extend("x-label" = "به مرحله"))]
    to: String,
    #[schemars(extend("x-label" = "رسیده به مرحلهٔ اول"))]
    entered: u64,
    #[schemars(extend("x-label" = "رفته به مرحلهٔ دوم"))]
    moved: u64,
}

/// Deals and paying businesses by how they came.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Source {
    #[schemars(with = "AcquisitionSource", extend("x-label" = "از چه راهی آمد"))]
    source: String,
    #[schemars(extend("x-label" = "فرصت"))]
    deals: u64,
    #[schemars(extend("x-label" = "پرداخت‌کرده"))]
    paying: u64,
}

/// Deals won in a week, by its Saturday.
#[derive(Serialize, Deserialize, JsonSchema)]
struct WonWeek {
    #[schemars(extend("x-label" = "هفته (از شنبه)", "x-widget" = "date"))]
    week: String,
    #[schemars(extend("x-label" = "به مشتری رسید"))]
    won: u64,
}

/// What was done over the last days; no rate when no message went out.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Activity {
    #[schemars(extend("x-label" = "دموی نمایش‌داده"))]
    demos_presented: Option<u64>,
    #[schemars(extend("x-label" = "تماس و پیام"))]
    contacts: Option<u64>,
    #[schemars(extend("x-label" = "پاسخ"))]
    replies: Option<u64>,
    #[schemars(extend("x-label" = "نرخ پاسخ (درصد)"))]
    reply_rate: Option<u64>,
}

/// One day's activities.
#[derive(Serialize, Deserialize, JsonSchema)]
struct ActiveDay {
    #[schemars(extend("x-label" = "روز", "x-widget" = "date"))]
    day: String,
    #[schemars(extend("x-label" = "تماس"))]
    calls: u64,
    #[schemars(extend("x-label" = "پیام"))]
    messages: u64,
    #[schemars(extend("x-label" = "پاسخ"))]
    replies: u64,
    #[schemars(extend("x-label" = "نمایش محصول"))]
    demos: u64,
}

/// One week's activities, by its Saturday.
#[derive(Serialize, Deserialize, JsonSchema)]
struct ActiveWeek {
    #[schemars(extend("x-label" = "هفته (از شنبه)", "x-widget" = "date"))]
    week: String,
    #[schemars(extend("x-label" = "تماس"))]
    calls: u64,
    #[schemars(extend("x-label" = "پیام"))]
    messages: u64,
    #[schemars(extend("x-label" = "پاسخ"))]
    replies: u64,
    #[schemars(extend("x-label" = "نمایش محصول"))]
    demos: u64,
}

/// What the deals' read answers: of all that is counted, these and no more.
#[derive(Serialize, Deserialize)]
struct Deals {
    numbers: Numbers,
    stages: Vec<AtStage>,
    legacy: Vec<AtStage>,
    lost_reasons: Vec<LostReason>,
    conversion: Vec<Conversion>,
    sources: Vec<Source>,
    weeks: Vec<WonWeek>,
}

/// What the activities' read answers.
#[derive(Serialize, Deserialize)]
struct Activities {
    activity: Activity,
    days: Vec<ActiveDay>,
    weeks: Vec<ActiveWeek>,
}

/// The two dashboard reads. Each asks one right, so what needs activities is
/// its own read: a person without them still gets the deals' numbers.
pub(crate) fn register(m: &mut ModuleBuilder) {
    // `conversations` counts deals that answered, by a reply activity or by
    // their stage: it names nobody, so the deals right gives it. The page still
    // says unknown to whoever may not read activities; that is no mistake.
    m.named_read(
        NamedRead::new("crm.sales_numbers")
            .value("numbers")
            .of::<Numbers>()
            .rows("stages")
            .of::<AtStage>()
            .rows("legacy")
            .of::<AtStage>()
            .rows("lost_reasons")
            .of::<LostReason>()
            .rows("conversion")
            .of::<Conversion>()
            .rows("sources")
            .of::<Source>()
            .rows("weeks")
            .of::<WonWeek>()
            .screen("عددهای فروش", "crm_opportunity:read")
            .load(|read, _| Box::pin(deal_numbers(read))),
    );
    m.named_read(
        NamedRead::new("crm.sales_activity")
            .value("activity")
            .of::<Activity>()
            .rows("days")
            .of::<ActiveDay>()
            .rows("weeks")
            .of::<ActiveWeek>()
            .screen("فعالیت‌های فروش", "crm_activity:read")
            .load(|read, _| Box::pin(activity_numbers(read))),
    );
}

async fn rows(read: &mut Read, ty: &str) -> Result<Vec<Row>, CommandError> {
    let rows = read.records().find(ty, &Find::all()).await?;
    Ok(rows
        .into_iter()
        .map(|mut r| Row {
            id: r["id"].as_str().unwrap_or_default().to_owned(),
            data: r["data"].take(),
        })
        .collect())
}

/// Everything counted as of now, in the site's zone, and when stage changes
/// began to be recorded. What of it a person gets, each read says.
async fn counted(read: &mut Read) -> Result<Value, CommandError> {
    let paid = crate::payments::verified(read).await?;
    let (since, changes) = crate::history::recorded(read).await?;
    let facts = Facts {
        deals: rows(read, "crm_opportunity").await?,
        activities: Some(rows(read, "crm_activity").await?),
        payments: paid
            .iter()
            .map(|p| Payment {
                opportunity: text(p, "opportunity").to_owned(),
                business: text(p, "business").to_owned(),
                amount_rial: p["amount_rial"].as_i64().unwrap_or(0),
            })
            .collect(),
        changes: changes
            .iter()
            .map(|c| (text(c, "opportunity").to_owned(), text(c, "to").to_owned()))
            .collect(),
    };
    let tz = zone_in(read.conn()).await?;
    let mut out = numbers(&facts, Utc::now(), tz);
    out["since"] = json!(since);
    Ok(out)
}

/// `counts` as the type a read is declared `of`: what that lacks is left out,
/// what it has must be there.
fn filled<T: Serialize + DeserializeOwned>(counts: Value) -> Result<Value, CommandError> {
    let typed = serde_json::from_value::<T>(counts).map_err(anyhow::Error::from)?;
    Ok(serde_json::to_value(typed).map_err(anyhow::Error::from)?)
}

/// The counts as the deals' read answers them.
fn deal_parts(all: &Value) -> Value {
    let (com, totals) = (&all["commercial"], &all["totals"]);
    let stages: Vec<Value> = STAGES
        .iter()
        .map(|s| json!({"stage": s, "count": all["stages"][*s]}))
        .collect();
    json!({
        "numbers": {
            "since": all["since"],
            "qualified": com["qualified"],
            "conversations": com["conversations"],
            "demos_prepared": com["demos_prepared"],
            "proposals": com["proposals"],
            "negotiations": com["negotiations"],
            "paying": com["paying"],
            "unverified": com["unverified"],
            "collected_rial": com["collected_rial"],
            "goal": com["goal"],
            "lost": com["lost"],
            "open": totals["open"],
            "with_demo": totals["with_demo"],
            "won": totals["won"],
            "won_value_rial": totals["won_value_rial"],
        },
        "stages": stages,
        "legacy": com["legacy"],
        "lost_reasons": com["lost_reasons"],
        "conversion": all["conversion"],
        "sources": all["sources"],
        "weeks": all["weeks"],
    })
}

/// The counts as the activities' read answers them.
fn activity_parts(all: &Value) -> Value {
    let (com, totals) = (&all["commercial"], &all["totals"]);
    json!({
        "activity": {
            "demos_presented": com["demos_presented"],
            "contacts": totals["contacts"],
            "replies": totals["replies"],
            "reply_rate": totals["reply_rate"],
        },
        "days": all["days"],
        "weeks": all["weeks"],
    })
}

async fn deal_numbers(read: &mut Read) -> Result<Value, CommandError> {
    filled::<Deals>(deal_parts(&counted(read).await?))
}

async fn activity_numbers(read: &mut Read) -> Result<Value, CommandError> {
    filled::<Activities>(activity_parts(&counted(read).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(v: &Value) -> Vec<Row> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|r| Row {
                id: r["id"].as_str().unwrap().to_owned(),
                data: r["data"].clone(),
            })
            .collect()
    }

    /// Every case of the page's logic, with the answers the browser gives for
    /// the same data (`salesNumbersCases.test.ts` reads this file too).
    #[test]
    fn the_cases_give_the_browsers_answers() {
        let file: Value = serde_json::from_str(include_str!("sales_numbers_cases.json")).unwrap();
        let now: DateTime<Utc> = file["now"].as_str().unwrap().parse().unwrap();
        let tz: chrono_tz::Tz = file["tz"].as_str().unwrap().parse().unwrap();
        for case in file["cases"].as_array().unwrap() {
            let s = |v: &Value| v.as_str().unwrap().to_owned();
            let facts = Facts {
                deals: rows(&case["deals"]),
                activities: (!case["activities"].is_null()).then(|| rows(&case["activities"])),
                payments: case["payments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| Payment {
                        opportunity: s(&p["opportunity"]),
                        business: s(&p["business"]),
                        amount_rial: p["amount_rial"].as_i64().unwrap(),
                    })
                    .collect(),
                changes: case["changes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| (s(&c["opportunity"]), s(&c["to"])))
                    .collect(),
            };
            let got = numbers(&facts, now, tz);
            for (key, want) in case["expect"].as_object().unwrap() {
                assert_eq!(&got[key], want, "{}: {key}", case["name"]);
            }
        }
    }

    #[test]
    fn weeks_start_on_saturday() {
        let day = |s: &str| s.parse::<NaiveDate>().unwrap();
        for (of, saturday) in [
            ("2026-12-22", "2026-12-19"),
            ("2026-12-19", "2026-12-19"),
            ("2026-12-18", "2026-12-12"),
        ] {
            assert_eq!(week_start(day(of)), day(saturday), "{of}");
        }
    }

    #[test]
    fn the_stages_are_the_records_stages() {
        let schema = schemars::schema_for!(crate::Opportunity);
        let text = serde_json::to_string(&schema).unwrap();
        for stage in STAGES {
            assert!(text.contains(&format!("\"{stage}\"")), "{stage}");
        }
    }

    #[test]
    fn a_rate_rounds_half_up() {
        let c = Counts {
            messages: 8,
            replies: 1,
            ..Counts::default()
        };
        let facts = Facts {
            deals: vec![],
            activities: Some(vec![]),
            payments: vec![],
            changes: vec![],
        };
        let day = "2026-12-22".parse().unwrap();
        assert_eq!(totals(&facts, &[(day, c)])["reply_rate"], 13);
    }
}
