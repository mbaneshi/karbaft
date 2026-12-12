//! Pure availability engine: open hours and free start times. No I/O; the
//! caller passes `now` and the time zone. All spans are half-open
//! `[start, end)`.

use chrono::{
    DateTime, Datelike, Days, Duration, LocalResult, NaiveDate, NaiveTime, TimeZone, Utc, Weekday,
};
use chrono_tz::Tz;

/// A half-open UTC span `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl Span {
    fn overlaps(&self, other: &Span) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// A weekly opening rule in local wall time.
#[derive(Debug, Clone)]
pub struct RuleIn {
    pub weekday: Weekday,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub valid_from: Option<NaiveDate>,
    pub valid_until: Option<NaiveDate>,
}

/// A dated exception. `open: false` with no times closes the whole day;
/// with times it cuts a hole. `open: true` adds the given hours (and lifts a
/// closed weekday).
#[derive(Debug, Clone)]
pub struct OverrideIn {
    pub from: NaiveDate,
    pub until: NaiveDate,
    pub open: bool,
    pub start: Option<NaiveTime>,
    pub end: Option<NaiveTime>,
}

#[derive(Debug, Clone)]
pub struct Want {
    pub duration_min: u32,
    pub buffer_before_min: u32,
    pub buffer_after_min: u32,
    pub start_step_min: u32,
    pub min_notice_min: u32,
    pub horizon_days: u32,
}

/// Local wall time to UTC. Ambiguous times take the earlier instant; a
/// non-existent time (DST gap) yields `None`.
fn local_to_utc(tz: Tz, day: NaiveDate, t: NaiveTime) -> Option<DateTime<Utc>> {
    match tz.from_local_datetime(&day.and_time(t)) {
        LocalResult::Single(x) => Some(x.with_timezone(&Utc)),
        LocalResult::Ambiguous(a, b) => Some(a.min(b).with_timezone(&Utc)),
        LocalResult::None => None,
    }
}

fn local_span(tz: Tz, day: NaiveDate, s: NaiveTime, e: NaiveTime) -> Option<Span> {
    let (start, end) = (local_to_utc(tz, day, s)?, local_to_utc(tz, day, e)?);
    (start < end).then_some(Span { start, end })
}

/// Sort and merge overlapping or touching spans.
fn merge(mut v: Vec<Span>) -> Vec<Span> {
    v.sort_by_key(|s| (s.start, s.end));
    let mut out: Vec<Span> = Vec::with_capacity(v.len());
    for s in v {
        match out.last_mut() {
            Some(l) if s.start <= l.end => l.end = l.end.max(s.end),
            _ => out.push(s),
        }
    }
    out
}

fn subtract(spans: Vec<Span>, hole: &Span) -> Vec<Span> {
    let mut out = Vec::with_capacity(spans.len() + 1);
    for s in spans {
        if !s.overlaps(hole) {
            out.push(s);
            continue;
        }
        if s.start < hole.start {
            out.push(Span {
                start: s.start,
                end: hole.start,
            });
        }
        if hole.end < s.end {
            out.push(Span {
                start: hole.end,
                end: s.end,
            });
        }
    }
    out
}

fn covers(o: &OverrideIn, day: NaiveDate) -> bool {
    o.from <= day && day <= o.until
}

/// Open spans for one local `day`, sorted and merged.
pub fn open_spans(
    rules: &[RuleIn],
    overrides: &[OverrideIn],
    closed_weekdays: &[Weekday],
    tz: Tz,
    day: NaiveDate,
) -> Vec<Span> {
    let wd = day.weekday();
    let opened = overrides.iter().any(|o| o.open && covers(o, day));
    let mut spans = Vec::new();
    if !closed_weekdays.contains(&wd) || opened {
        for r in rules.iter().filter(|r| r.weekday == wd) {
            if r.valid_from.is_some_and(|f| day < f) || r.valid_until.is_some_and(|u| day > u) {
                continue;
            }
            spans.extend(local_span(tz, day, r.start, r.end));
        }
    }
    for o in overrides.iter().filter(|o| o.open && covers(o, day)) {
        if let (Some(s), Some(e)) = (o.start, o.end) {
            spans.extend(local_span(tz, day, s, e));
        }
    }
    let mut spans = merge(spans);
    for o in overrides.iter().filter(|o| !o.open && covers(o, day)) {
        match (o.start, o.end) {
            (Some(s), Some(e)) => {
                if let Some(h) = local_span(tz, day, s, e) {
                    spans = subtract(spans, &h);
                }
            }
            _ => return Vec::new(),
        }
    }
    merge(spans)
}

pub fn today_local(now: DateTime<Utc>, tz: Tz) -> NaiveDate {
    now.with_timezone(&tz).date_naive()
}

/// Start times that fit `want` inside `open`, clear of `busy`, past the
/// notice and within the horizon.
pub fn free_starts(
    open: &[Span],
    busy: &[Span],
    want: &Want,
    now: DateTime<Utc>,
    tz: Tz,
    day: NaiveDate,
) -> Vec<DateTime<Utc>> {
    let step = i64::from(want.start_step_min.max(1));
    let last_day = today_local(now, tz).checked_add_days(Days::new(want.horizon_days.into()));
    if last_day.is_none_or(|l| day > l) {
        return Vec::new();
    }
    let earliest = now + Duration::minutes(want.min_notice_min.into());
    let before = Duration::minutes(want.buffer_before_min.into());
    let after = Duration::minutes(want.buffer_after_min.into());
    let dur = Duration::minutes(want.duration_min.into());
    let mut out = Vec::new();
    for sp in open {
        let mut start = sp.start;
        while start < sp.end {
            let need = Span {
                start: start - before,
                end: start + dur + after,
            };
            if start >= earliest
                && need.start >= sp.start
                && need.end <= sp.end
                && !busy.iter().any(|b| b.overlaps(&need))
            {
                out.push(start);
            }
            start += Duration::minutes(step);
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The first `quantity` unit ids with no busy span overlapping `window`,
/// in input order; `None` if there are not enough.
pub fn units_free(
    units_busy: &[(String, Vec<Span>)],
    window: Span,
    quantity: u32,
) -> Option<Vec<String>> {
    let picked: Vec<String> = units_busy
        .iter()
        .filter(|(_, busy)| !busy.iter().any(|b| b.overlaps(&window)))
        .map(|(id, _)| id.clone())
        .take(quantity as usize)
        .collect();
    (picked.len() == quantity as usize).then_some(picked)
}

/// Merge per-provider start lists: ascending by time; each time lists the
/// providers free then, in input order.
pub fn merge_any(
    per_provider: Vec<(String, Vec<DateTime<Utc>>)>,
) -> Vec<(DateTime<Utc>, Vec<String>)> {
    let mut by_time: std::collections::BTreeMap<DateTime<Utc>, Vec<String>> = Default::default();
    for (id, times) in per_provider {
        let mut times = times;
        times.sort();
        times.dedup();
        for t in times {
            by_time.entry(t).or_default().push(id.clone());
        }
    }
    by_time.into_iter().collect()
}
