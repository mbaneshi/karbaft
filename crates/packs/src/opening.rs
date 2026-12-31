//! Opening hours a program can read, the `open=` line of a details file:
//! `sat-wed 09:00-13:00,16:00-20:00; thu 09:00-12:00`. From it come the
//! sentence on the page and the booking hours.

/// The days in the order of the Persian week, as a booking rule names them.
pub const DAYS: [&str; 7] = ["sat", "sun", "mon", "tue", "wed", "thu", "fri"];

const NAMES: [&str; 7] = [
    "شنبه",
    "یکشنبه",
    "دوشنبه",
    "سه‌شنبه",
    "چهارشنبه",
    "پنج‌شنبه",
    "جمعه",
];

/// One span of one day, in minutes from midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub day: usize,
    pub start: u16,
    pub end: u16,
}

pub fn clock(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn day(s: &str) -> Option<usize> {
    DAYS.iter().position(|d| *d == s)
}

/// `sat`, `sat-wed` (on through the week) or several of those with commas.
fn days(s: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    for item in s.split(',') {
        let (from, to) = match item.split_once('-') {
            Some((a, b)) => (day(a)?, day(b)?),
            None => (day(item)?, day(item)?),
        };
        let mut d = from;
        loop {
            out.push(d);
            if d == to {
                break;
            }
            d = (d + 1) % 7;
        }
    }
    Some(out)
}

fn time(s: &str) -> Option<u16> {
    let (h, m) = s.split_once(':')?;
    let ok = |v: &str| (1..=2).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit());
    if !ok(h) || !ok(m) || m.len() != 2 {
        return None;
    }
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Every span of the line, sorted by day and start; `None` when the line is
/// not in the form, a span ends before it starts, or two spans of a day
/// overlap. Persian and Arabic digits read as Latin ones.
pub fn parse(line: &str) -> Option<Vec<Span>> {
    let line: String = line
        .trim()
        .chars()
        .map(|c| match c {
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            c => c.to_ascii_lowercase(),
        })
        .collect();
    let mut spans = Vec::new();
    for part in line.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (which, times) = part.split_once(' ')?;
        let which = days(which)?;
        for range in times.split(',').map(str::trim) {
            let (a, b) = range.split_once('-')?;
            let (start, end) = (time(a)?, time(b)?);
            if start >= end {
                return None;
            }
            spans.extend(which.iter().map(|&day| Span { day, start, end }));
        }
    }
    spans.sort_unstable();
    let overlap = spans
        .windows(2)
        .any(|w| w[0].day == w[1].day && w[1].start < w[0].end);
    (!spans.is_empty() && !overlap).then_some(spans)
}

fn persian(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32('۰' as u32 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

fn hour(minutes: u16) -> String {
    match minutes % 60 {
        0 => persian(&(minutes / 60).to_string()),
        _ => persian(&format!("{}:{:02}", minutes / 60, minutes % 60)),
    }
}

fn joined(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} و {last}", head.join("، ")),
    }
}

/// The days of one set of times: a run of three or more as «… تا …».
fn day_names(days: &[usize]) -> String {
    let mut out = Vec::new();
    let mut i = 0;
    while i < days.len() {
        let mut j = i;
        while j + 1 < days.len() && days[j + 1] == days[j] + 1 {
            j += 1;
        }
        if j - i >= 2 {
            out.push(format!("{} تا {}", NAMES[days[i]], NAMES[days[j]]));
        } else {
            out.extend(days[i..=j].iter().map(|&d| NAMES[d].to_owned()));
        }
        i = j + 1;
    }
    joined(&out)
}

/// The start and end of each span of one day.
type Times = Vec<(u16, u16)>;

/// The spans as one Persian sentence, days with the same times together.
pub fn sentence(spans: &[Span]) -> String {
    let mut groups: Vec<(Times, Vec<usize>)> = Vec::new();
    for d in 0..7 {
        let times: Times = spans
            .iter()
            .filter(|s| s.day == d)
            .map(|s| (s.start, s.end))
            .collect();
        if times.is_empty() {
            continue;
        }
        match groups.iter_mut().find(|g| g.0 == times) {
            Some(g) => g.1.push(d),
            None => groups.push((times, vec![d])),
        }
    }
    groups
        .iter()
        .map(|(times, days)| {
            let times: Vec<String> = times
                .iter()
                .map(|&(a, b)| format!("{} تا {}", hour(a), hour(b)))
                .collect();
            format!("{} {}", day_names(days), times.join(" و "))
        })
        .collect::<Vec<_>>()
        .join("؛ ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_as_spans_and_a_sentence() {
        let spans = parse("sat-wed 09:00-13:00,16:00-20:00; thu ۹:۰۰-۱۲:۳۰").unwrap();
        assert_eq!(spans.len(), 11);
        assert_eq!(
            sentence(&spans),
            "شنبه تا چهارشنبه ۹ تا ۱۳ و ۱۶ تا ۲۰؛ پنج‌شنبه ۹ تا ۱۲:۳۰"
        );
        assert_eq!(
            sentence(&parse("sat,mon,wed 10:00-12:00").unwrap()),
            "شنبه، دوشنبه و چهارشنبه ۱۰ تا ۱۲"
        );
        // Over the end of the week.
        assert_eq!(parse("thu-sat 09:00-10:00").unwrap().len(), 3);
    }

    #[test]
    fn a_line_that_could_offer_a_wrong_time_is_refused() {
        for bad in [
            "",
            "09:00-13:00",
            "sat 13:00-09:00",
            "sat 09:00-09:00",
            "sat 9-13",
            "sat 09:00-25:00",
            "sat 09:00-13:00,12:00-14:00",
            "sat-wed 09:00-13:00; mon 12:00-15:00",
            "saturday 09:00-13:00",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
