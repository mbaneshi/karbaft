//! The Jalali (Persian) calendar: conversion, month lengths, digits and the
//! short day label used in messages. One implementation for the whole
//! engine; modules reach it as `karb_core::sdk::jalali`.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

pub const MONTHS: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

/// Gregorian to Jalali (the 33-year arithmetic rule, exact for 1800–2200).
pub fn to_jalali(gy: i32, gm: u32, gd: u32) -> (i32, u32, u32) {
    const G_D_M: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let (gy, gm, gd) = (i64::from(gy), i64::from(gm), i64::from(gd));
    let gy2 = if gm > 2 { gy + 1 } else { gy };
    let mut days = 355_666 + 365 * gy + (gy2 + 3) / 4 - (gy2 + 99) / 100
        + (gy2 + 399) / 400
        + gd
        + G_D_M[(gm - 1) as usize];
    let mut jy = -1595 + 33 * (days / 12_053);
    days %= 12_053;
    jy += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        jy += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let (jm, jd) = if days < 186 {
        (1 + days / 31, 1 + days % 31)
    } else {
        (7 + (days - 186) / 30, 1 + (days - 186) % 30)
    };
    (jy as i32, jm as u32, jd as u32)
}

fn jalali_of(d: NaiveDate) -> (i32, u32, u32) {
    to_jalali(d.year(), d.month(), d.day())
}

/// The Gregorian date of 1 Farvardin of Jalali year `jy` (falls on 19-22 March).
fn new_year(jy: i32) -> Option<NaiveDate> {
    (19..=22)
        .filter_map(|d| NaiveDate::from_ymd_opt(jy + 621, 3, d))
        .find(|d| jalali_of(*d) == (jy, 1, 1))
}

/// Days in a Jalali month; `0` for a month outside 1..=12.
pub fn month_len(jy: i32, jm: u32) -> u32 {
    match jm {
        1..=6 => 31,
        7..=11 => 30,
        12 => match (new_year(jy), new_year(jy + 1)) {
            (Some(a), Some(b)) if (b - a).num_days() == 366 => 30,
            _ => 29,
        },
        _ => 0,
    }
}

/// Jalali to Gregorian. `None` for an impossible date, such as 30 Esfand in a
/// common year.
pub fn from_jalali(jy: i32, jm: u32, jd: u32) -> Option<NaiveDate> {
    if jd == 0 || jd > month_len(jy, jm) {
        return None;
    }
    let before: u32 = (1..jm).map(|m| month_len(jy, m)).sum();
    Some(new_year(jy)? + Duration::days(i64::from(before + jd - 1)))
}

fn map_digits(s: &str, f: impl Fn(char) -> char) -> String {
    s.chars().map(f).collect()
}

/// ASCII digits to Persian `۰-۹`.
pub fn persian_digits(s: &str) -> String {
    map_digits(s, |c| match c.to_digit(10).filter(|_| c.is_ascii_digit()) {
        Some(d) => char::from_u32('۰' as u32 + d).unwrap_or(c),
        None => c,
    })
}

/// Persian `۰-۹` and Arabic `٠-٩` digits to ASCII.
pub fn latin_digits(s: &str) -> String {
    map_digits(s, |c| match c {
        '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
        '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
        _ => c,
    })
}

/// `"<weekday> <day> <month>"` in Persian digits, e.g. `شنبه ۲۱ آذر`.
pub fn day_label(d: NaiveDate) -> String {
    let (_, m, day) = jalali_of(d);
    let weekday = match d.weekday() {
        Weekday::Sat => "شنبه",
        Weekday::Sun => "یکشنبه",
        Weekday::Mon => "دوشنبه",
        Weekday::Tue => "سه‌شنبه",
        Weekday::Wed => "چهارشنبه",
        Weekday::Thu => "پنجشنبه",
        Weekday::Fri => "جمعه",
    };
    format!(
        "{weekday} {} {}",
        persian_digits(&day.to_string()),
        MONTHS[(m - 1) as usize]
    )
}
