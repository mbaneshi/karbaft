//! Numbers, days and sizes as a Persian page writes them.

use chrono::{DateTime, Datelike, TimeZone};

const DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

/// Latin digits to Persian ones; everything else unchanged.
pub fn digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => DIGITS[d as usize],
            None => c,
        })
        .collect()
}

/// `1500000` → `۱٬۵۰۰٬۰۰۰`.
pub fn number(n: i64) -> String {
    let plain = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in plain.chars().enumerate() {
        if i > 0 && (plain.len() - i).is_multiple_of(3) {
            out.push('٬');
        }
        out.push(c);
    }
    let sign = if n < 0 { "-" } else { "" };
    digits(&format!("{sign}{out}"))
}

/// A stored UTC time as a Jalali day in the zone `tz`: `۱۶ آذر ۱۴۰۵`; empty
/// for a text that is no such time.
pub fn jalali_day<Z: TimeZone>(at: &str, tz: Z) -> String {
    let Ok(t) = DateTime::parse_from_rfc3339(at) else {
        return String::new();
    };
    let day = t.with_timezone(&tz).date_naive();
    let (y, m, d) = karb_core::jalali::to_jalali(day.year(), day.month(), day.day());
    digits(&format!(
        "{d} {} {y}",
        karb_core::jalali::MONTHS[(m - 1) as usize]
    ))
}

/// A size in the largest unit that holds it whole.
pub fn bytes(n: i64) -> String {
    const UNITS: [(i64, &str); 4] = [
        (1_000_000_000_000, "ترابایت"),
        (1_000_000_000, "گیگابایت"),
        (1_000_000, "مگابایت"),
        (1_000, "کیلوبایت"),
    ];
    for (size, unit) in UNITS {
        if n >= size && n % size == 0 {
            return format!("{} {unit}", number(n / size));
        }
    }
    format!("{} بایت", number(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_days_and_sizes() {
        assert_eq!(digits("12 x"), "۱۲ x");
        assert_eq!(number(-1_500_000), "-۱٬۵۰۰٬۰۰۰");
        assert_eq!(bytes(2_000_000), "۲ مگابایت");
        assert_eq!(bytes(1_500), "۱٬۵۰۰ بایت");
        assert_eq!(jalali_day("soon", chrono::Utc), "");
    }
}
