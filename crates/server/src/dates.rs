//! Days and time zones in words, for Portuguese pages.

use chrono::{Datelike, NaiveDate};

/// `15 de janeiro de 2027`.
pub(crate) fn full(d: NaiveDate) -> String {
    let words = karb_core::portuguese::weekday_day(d);
    let day = words
        .split_once(", ")
        .map_or(words.as_str(), |(_, day)| day);
    format!("{day} de {}", d.year())
}

/// [`full`] of a text that starts `YYYY-MM-DD`; anything else unchanged.
pub(crate) fn full_text(s: &str) -> String {
    s.get(..10)
        .and_then(|day| NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
        .map_or_else(|| s.to_owned(), full)
}

/// What a Portuguese page calls the time of a zone; `None` for a zone that is
/// not Portugal's.
pub(crate) fn zone(tz: &str) -> Option<&'static str> {
    match tz {
        "Europe/Lisbon" => Some("hora de Lisboa"),
        "Atlantic/Azores" => Some("hora dos Açores"),
        "Atlantic/Madeira" => Some("hora da Madeira"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_zones_in_words() {
        let d = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
        assert_eq!(full(d), "15 de janeiro de 2027");
        assert_eq!(full_text("2027-03-01T10:00:00Z"), "1 de março de 2027");
        assert_eq!(full_text("soon"), "soon");
        assert_eq!(zone("Atlantic/Azores"), Some("hora dos Açores"));
        assert_eq!(zone("Asia/Tehran"), None);
    }
}
