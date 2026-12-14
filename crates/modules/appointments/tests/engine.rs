use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};
use chrono_tz::{Asia::Tehran, Tz};
use karb_module_appointments::engine::*;

const TZ: Tz = Tehran;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}
fn tm(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}
/// Local Tehran wall time to UTC.
fn at(day: NaiveDate, h: u32, m: u32) -> DateTime<Utc> {
    TZ.from_local_datetime(&day.and_time(tm(h, m)))
        .unwrap()
        .with_timezone(&Utc)
}
fn span(day: NaiveDate, h1: u32, m1: u32, h2: u32, m2: u32) -> Span {
    Span {
        start: at(day, h1, m1),
        end: at(day, h2, m2),
    }
}
fn rule(wd: Weekday, h1: u32, h2: u32) -> RuleIn {
    RuleIn {
        weekday: wd,
        start: tm(h1, 0),
        end: tm(h2, 0),
        valid_from: None,
        valid_until: None,
    }
}
fn closed(from: NaiveDate, until: NaiveDate) -> OverrideIn {
    OverrideIn {
        from,
        until,
        open: false,
        start: None,
        end: None,
    }
}
fn want(duration: u32, step: u32) -> Want {
    Want {
        duration_min: duration,
        buffer_before_min: 0,
        buffer_after_min: 0,
        start_step_min: step,
        min_notice_min: 0,
        horizon_days: 365,
    }
}
fn long_ago() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

// 2026-12-12 is a Saturday.
fn sat() -> NaiveDate {
    let s = d(2026, 12, 12);
    assert_eq!(s.weekday(), Weekday::Sat);
    s
}

#[test]
fn weekly_rule_gives_one_span() {
    let s = open_spans(&[rule(Weekday::Sat, 9, 13)], &[], &[], TZ, sat());
    assert_eq!(s, vec![span(sat(), 9, 0, 13, 0)]);
    // A different weekday has nothing.
    let sun = d(2026, 12, 13);
    assert!(open_spans(&[rule(Weekday::Sat, 9, 13)], &[], &[], TZ, sun).is_empty());
}

#[test]
fn two_rules_same_weekday_give_two_spans() {
    let rules = [rule(Weekday::Sat, 16, 20), rule(Weekday::Sat, 9, 13)];
    let s = open_spans(&rules, &[], &[], TZ, sat());
    assert_eq!(s, vec![span(sat(), 9, 0, 13, 0), span(sat(), 16, 0, 20, 0)]);
}

#[test]
fn closed_override_removes_the_day() {
    let o = [closed(sat(), sat())];
    assert!(open_spans(&[rule(Weekday::Sat, 9, 13)], &o, &[], TZ, sat()).is_empty());
}

#[test]
fn closed_override_with_times_cuts_a_hole() {
    let o = [OverrideIn {
        from: sat(),
        until: sat(),
        open: false,
        start: Some(tm(10, 0)),
        end: Some(tm(11, 0)),
    }];
    let s = open_spans(&[rule(Weekday::Sat, 9, 13)], &o, &[], TZ, sat());
    assert_eq!(s, vec![span(sat(), 9, 0, 10, 0), span(sat(), 11, 0, 13, 0)]);
}

#[test]
fn open_override_opens_a_closed_friday() {
    let fri = d(2026, 12, 11);
    assert_eq!(fri.weekday(), Weekday::Fri);
    let closed_days = [Weekday::Fri];
    assert!(open_spans(&[rule(Weekday::Fri, 9, 12)], &[], &closed_days, TZ, fri).is_empty());
    let o = [OverrideIn {
        from: fri,
        until: fri,
        open: true,
        start: Some(tm(9, 0)),
        end: Some(tm(12, 0)),
    }];
    let s = open_spans(&[], &o, &closed_days, TZ, fri);
    assert_eq!(s, vec![span(fri, 9, 0, 12, 0)]);
}

#[test]
fn rule_outside_validity_is_ignored() {
    let mut r = rule(Weekday::Sat, 9, 13);
    r.valid_from = Some(d(2026, 12, 13));
    assert!(open_spans(&[r.clone()], &[], &[], TZ, sat()).is_empty());
    r.valid_from = None;
    r.valid_until = Some(d(2026, 12, 11));
    assert!(open_spans(&[r.clone()], &[], &[], TZ, sat()).is_empty());
    r.valid_until = Some(sat());
    assert_eq!(open_spans(&[r], &[], &[], TZ, sat()).len(), 1);
}

#[test]
fn last_day_of_esfand_and_first_of_farvardin() {
    use karb_core::sdk::jalali::{from_jalali, month_len, to_jalali};
    let nowruz = from_jalali(1405, 1, 1).unwrap();
    assert_eq!(nowruz, d(2026, 3, 21));
    let esfand_last = from_jalali(1404, 12, month_len(1404, 12)).unwrap();
    assert_eq!(esfand_last, d(2026, 3, 20));
    assert_eq!(to_jalali(2026, 3, 21), (1405, 1, 1));
    let rules: Vec<RuleIn> = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ]
    .into_iter()
    .map(|w| rule(w, 9, 13))
    .collect();
    let o = [closed(nowruz, from_jalali(1405, 1, 4).unwrap())];
    assert_eq!(open_spans(&rules, &o, &[], TZ, esfand_last).len(), 1);
    for k in 0..4 {
        let day = nowruz + chrono::Days::new(k);
        assert!(open_spans(&rules, &o, &[], TZ, day).is_empty(), "{day}");
    }
    let fifth = from_jalali(1405, 1, 5).unwrap();
    assert_eq!(open_spans(&rules, &o, &[], TZ, fifth).len(), 1);
}

#[test]
fn today_is_local_after_utc_midnight_gap() {
    // 21:00Z is 00:30 next day in Tehran (+03:30).
    let now = Utc.with_ymd_and_hms(2026, 12, 12, 21, 0, 0).unwrap();
    assert_eq!(today_local(now, TZ), d(2026, 12, 13));
    let now = Utc.with_ymd_and_hms(2026, 12, 12, 20, 0, 0).unwrap();
    assert_eq!(today_local(now, TZ), d(2026, 12, 12));
}

#[test]
fn buffers_block_neighbours() {
    let open = [span(sat(), 9, 0, 12, 0)];
    let busy = [span(sat(), 10, 0, 10, 30)];
    let mut w = want(10, 10);
    w.buffer_after_min = 10;
    let starts = free_starts(&open, &busy, &w, long_ago(), TZ, sat());
    // 09:40 ends 09:50, buffer to 10:00: fits. 09:50 and later starts that
    // reach into the busy span are refused; 10:30 is clear.
    assert!(starts.contains(&at(sat(), 9, 40)));
    assert!(!starts.contains(&at(sat(), 9, 50)));
    assert!(!starts.contains(&at(sat(), 10, 0)));
    assert!(!starts.contains(&at(sat(), 10, 20)));
    assert!(starts.contains(&at(sat(), 10, 30)));
}

#[test]
fn buffer_before_refuses_start_next_to_busy() {
    let open = [span(sat(), 9, 0, 12, 0)];
    let busy = [span(sat(), 10, 0, 10, 30)];
    let mut w = want(10, 10);
    w.buffer_before_min = 10;
    let starts = free_starts(&open, &busy, &w, long_ago(), TZ, sat());
    assert!(!starts.contains(&at(sat(), 10, 30)));
    assert!(starts.contains(&at(sat(), 10, 40)));
}

#[test]
fn buffer_must_stay_inside_open_span() {
    let open = [span(sat(), 9, 0, 10, 0)];
    let mut w = want(30, 30);
    w.buffer_before_min = 10;
    w.buffer_after_min = 10;
    let starts = free_starts(&open, &[], &w, long_ago(), TZ, sat());
    // 09:00 needs [08:50..) outside; 09:30 needs until 10:10 outside.
    assert!(starts.is_empty());
}

#[test]
fn mixed_lengths_on_one_calendar() {
    let open = [span(sat(), 9, 0, 12, 0)];
    let busy = [span(sat(), 9, 30, 10, 0)];
    let starts = free_starts(&open, &busy, &want(45, 15), long_ago(), TZ, sat());
    // 09:00 + 45 hits the 09:30 busy; the first 45 minutes that fit start at 10:00.
    assert_eq!(starts.first(), Some(&at(sat(), 10, 0)));
    assert!(!starts.contains(&at(sat(), 9, 0)));
    assert!(!starts.contains(&at(sat(), 9, 15)));
    assert!(starts.contains(&at(sat(), 11, 15)));
    assert!(!starts.contains(&at(sat(), 11, 30)));
}

#[test]
fn notice_drops_near_starts() {
    let open = [span(sat(), 9, 0, 12, 0)];
    let now = at(sat(), 9, 0);
    let mut w = want(30, 30);
    w.min_notice_min = 60;
    let starts = free_starts(&open, &[], &w, now, TZ, sat());
    assert_eq!(starts.first(), Some(&at(sat(), 10, 0)));
}

#[test]
fn horizon_drops_far_days() {
    let open = [span(sat(), 9, 0, 12, 0)];
    let now = at(d(2026, 12, 10), 8, 0);
    let mut w = want(30, 30);
    w.horizon_days = 2; // today is the 10th, last allowed day the 12th
    assert!(!free_starts(&open, &[], &w, now, TZ, sat()).is_empty());
    w.horizon_days = 1;
    assert!(free_starts(&open, &[], &w, now, TZ, sat()).is_empty());
}

#[test]
fn start_step_15_with_duration_30() {
    let open = [span(sat(), 9, 0, 10, 0)];
    let starts = free_starts(&open, &[], &want(30, 15), long_ago(), TZ, sat());
    assert_eq!(
        starts,
        vec![at(sat(), 9, 0), at(sat(), 9, 15), at(sat(), 9, 30)]
    );
}

#[test]
fn any_provider_merge_orders_by_time_then_input() {
    let a = at(sat(), 9, 0);
    let b = at(sat(), 9, 30);
    let merged = merge_any(vec![
        ("p2".into(), vec![b, a]),
        ("p1".into(), vec![b]),
        ("p3".into(), vec![a, b]),
    ]);
    assert_eq!(
        merged,
        vec![
            (a, vec!["p2".to_string(), "p3".to_string()]),
            (
                b,
                vec!["p2".to_string(), "p1".to_string(), "p3".to_string()]
            ),
        ]
    );
}

#[test]
fn units_free_picks_enough_units_or_none() {
    let w = span(sat(), 10, 0, 11, 0);
    let units = vec![
        ("u1".to_string(), vec![span(sat(), 10, 30, 11, 30)]),
        ("u2".to_string(), vec![span(sat(), 9, 0, 10, 0)]), // ends exactly at start: free
        ("u3".to_string(), vec![]),
    ];
    assert_eq!(
        units_free(&units, w, 2),
        Some(vec!["u2".to_string(), "u3".to_string()])
    );
    assert_eq!(units_free(&units, w, 3), None);
}
