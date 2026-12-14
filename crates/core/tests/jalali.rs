use chrono::{Datelike, Duration, NaiveDate};
use icu_calendar::{Date, cal::Persian};
use karb_core::jalali::*;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn known_days() {
    assert_eq!(to_jalali(2024, 3, 20), (1403, 1, 1));
    assert_eq!(to_jalali(2026, 12, 7), (1405, 9, 16));
    assert_eq!(to_jalali(2025, 3, 20), (1403, 12, 30));
    assert_eq!(to_jalali(2025, 3, 21), (1404, 1, 1));
    assert_eq!(to_jalali(2026, 12, 8), (1405, 9, 17));
    assert_eq!(to_jalali(2024, 3, 19), (1402, 12, 29));
    assert_eq!(to_jalali(2026, 12, 12), (1405, 9, 21));
}

#[test]
fn round_trip_matches_icu_for_every_day_2015_2035() {
    let mut day = d(2015, 1, 1);
    while day < d(2036, 1, 1) {
        let iso = Date::try_new_iso(day.year(), day.month() as u8, day.day() as u8).unwrap();
        let p = iso.to_calendar(Persian);
        let want = (
            p.year().extended_year(),
            u32::from(p.month().ordinal),
            u32::from(p.day_of_month().0),
        );
        let got = to_jalali(day.year(), day.month(), day.day());
        assert_eq!(got, want, "{day}");
        assert_eq!(from_jalali(got.0, got.1, got.2), Some(day), "{day}");
        day += Duration::days(1);
    }
}

#[test]
fn esfand_30_only_in_leap_years() {
    assert!(from_jalali(1403, 12, 30).is_some());
    assert!(from_jalali(1404, 12, 30).is_none());
    assert_eq!(month_len(1403, 12), 30);
    assert_eq!(month_len(1404, 12), 29);
    assert!(from_jalali(1405, 13, 1).is_none());
    assert!(from_jalali(1405, 1, 0).is_none());
}

#[test]
fn digits_both_ways() {
    assert_eq!(latin_digits("۰۹۱٢"), "0912");
    assert_eq!(persian_digits("1405"), "۱۴۰۵");
}

#[test]
fn day_label_fixed() {
    assert_eq!(day_label(d(2026, 12, 12)), "شنبه ۲۱ آذر");
}
