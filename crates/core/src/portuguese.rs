//! Days and times as European Portuguese writes them.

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

/// `quinta-feira, 24 de dezembro`.
pub fn weekday_day(d: NaiveDate) -> String {
    format!(
        "{}, {} de {}",
        WEEKDAYS[d.weekday().num_days_from_monday() as usize],
        d.day(),
        MONTHS[d.month0() as usize]
    )
}

/// What a Portuguese page calls the time of a zone; `None` for a zone that is
/// not Portugal's.
pub fn zone(tz: &str) -> Option<&'static str> {
    match tz {
        "Europe/Lisbon" => Some("hora de Lisboa"),
        "Atlantic/Azores" => Some("hora dos Açores"),
        "Atlantic/Madeira" => Some("hora da Madeira"),
        _ => None,
    }
}

/// `14h30` for `14:30`.
pub fn time(hm: &str) -> String {
    hm.replacen(':', "h", 1)
}
