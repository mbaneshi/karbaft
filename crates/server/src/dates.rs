//! Days and time zones in words, for Portuguese pages.

use chrono::{Datelike, NaiveDate};

const WEEKDAYS: [&str; 7] = [
    "segunda-feira",
    "terça-feira",
    "quarta-feira",
    "quinta-feira",
    "sexta-feira",
    "sábado",
    "domingo",
];

const MONTHS: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

fn month(d: NaiveDate) -> &'static str {
    MONTHS[d.month0() as usize]
}

/// `quinta-feira, 24 de dezembro`: a day still to come, on a button.
pub(crate) fn weekday(d: NaiveDate) -> String {
    format!(
        "{}, {} de {}",
        WEEKDAYS[d.weekday().num_days_from_monday() as usize],
        d.day(),
        month(d)
    )
}

/// `15 de janeiro de 2027`.
pub(crate) fn full(d: NaiveDate) -> String {
    format!("{} de {} de {}", d.day(), month(d), d.year())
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
        assert_eq!(weekday(d), "sexta-feira, 15 de janeiro");
        assert_eq!(full(d), "15 de janeiro de 2027");
        assert_eq!(full_text("2027-03-01T10:00:00Z"), "1 de março de 2027");
        assert_eq!(full_text("soon"), "soon");
        assert_eq!(zone("Atlantic/Azores"), Some("hora dos Açores"));
        assert_eq!(zone("Asia/Tehran"), None);
    }
}
