//! The numbers a sector page shows (stage 2 of #426), ported from rah-andaz
//! (`src/lib/sectors/profile.ts`): pure aggregation over one sector's
//! licences and items, so it is tested without a database. Counts and the
//! median issuing time agree with the finder's, by the same rules.

use crate::search::sort_key;
use std::collections::{BTreeMap, BTreeSet};

/// The sector licences fall into when no rule places them; it has no page.
pub const OTHER: &str = "other";

/// The name shown for a licence with no issuing body.
pub const UNKNOWN_ISSUER: &str = "نامشخص";

/// One licence of the sector.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LicenceRow {
    pub id: String,
    pub issuer: Option<String>,
    pub days: Option<i64>,
    pub offline_checks: i64,
    pub for_person: bool,
    pub for_company: bool,
    pub for_foreign: bool,
}

/// One document or inquiry of a licence of the sector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRow {
    pub license_id: String,
    pub kind: String,
    pub label: String,
    pub mode: Option<String>,
}

/// The finder's median: the middle value of the sorted list, the upper one
/// when the count is even. `None` for an empty list.
pub fn median(values: &[i64]) -> Option<i64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted.get(sorted.len() / 2).copied()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    pub label: String,
    pub count: i64,
}

fn persian_digits(n: usize) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32(0x06F0 + c as u32 - '0' as u32).unwrap_or(c))
        .collect()
}

/// Licences per issuing body, the top `max - 1` named and the rest folded
/// into one row.
pub fn issuers(rows: &[LicenceRow], max: usize) -> Vec<Count> {
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    for r in rows {
        let name = r
            .issuer
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or(UNKNOWN_ISSUER);
        *counts.entry(name.to_owned()).or_default() += 1;
    }
    let mut sorted: Vec<Count> = counts
        .into_iter()
        .map(|(label, count)| Count { label, count })
        .collect();
    sorted.sort_by_cached_key(|c| (-c.count, sort_key(&c.label), c.label.clone()));
    if sorted.len() <= max {
        return sorted;
    }
    let rest = sorted.split_off(max.saturating_sub(1));
    sorted.push(Count {
        label: format!("سایر ({} نهاد)", persian_digits(rest.len())),
        count: rest.iter().map(|r| r.count).sum(),
    });
    sorted
}

/// A range of stated working days and how many licences fall in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bin {
    pub label: &'static str,
    pub min: i64,
    /// Inclusive; `i64::MAX` for the open last bin.
    pub max: i64,
    pub count: i64,
}

const DAY_BINS: [(&str, i64, i64); 6] = [
    ("۱ تا ۳", 1, 3),
    ("۴ تا ۷", 4, 7),
    ("۸ تا ۱۴", 8, 14),
    ("۱۵ تا ۳۰", 15, 30),
    ("۳۱ تا ۶۰", 31, 60),
    ("بیش از ۶۰", 61, i64::MAX),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueTime {
    pub bins: Vec<Bin>,
    pub median: Option<i64>,
    /// Licences that state a usable time.
    pub known: i64,
    pub unknown: i64,
    /// Index of the bin holding the median.
    pub median_bin: Option<usize>,
}

pub fn issue_time(rows: &[LicenceRow]) -> IssueTime {
    let days: Vec<i64> = rows.iter().filter_map(|r| r.days).collect();
    let bins: Vec<Bin> = DAY_BINS
        .iter()
        .map(|(label, min, max)| Bin {
            label,
            min: *min,
            max: *max,
            count: days.iter().filter(|d| *d >= min && *d <= max).count() as i64,
        })
        .collect();
    let m = median(&days);
    IssueTime {
        median_bin: m.and_then(|m| bins.iter().position(|b| m >= b.min && m <= b.max)),
        bins,
        median: m,
        known: days.len() as i64,
        unknown: (rows.len() - days.len()) as i64,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub label: String,
    /// Licences in the sector that ask for it.
    pub count: i64,
    /// Of those, how many list it as done offline.
    pub offline: i64,
}

/// Distinct labels of one kind per licence, most asked first.
pub fn most_asked(items: &[ItemRow], kind: &str, max: usize) -> Vec<Asked> {
    let mut agg: BTreeMap<&str, (BTreeSet<&str>, BTreeSet<&str>)> = BTreeMap::new();
    for it in items {
        let label = it.label.trim();
        if it.kind != kind || label.is_empty() {
            continue;
        }
        let entry = agg.entry(label).or_default();
        entry.0.insert(&it.license_id);
        if crate::facts::is_offline(it.mode.as_deref()) {
            entry.1.insert(&it.license_id);
        }
    }
    let mut out: Vec<Asked> = agg
        .into_iter()
        .map(|(label, (licences, offline))| Asked {
            label: label.to_owned(),
            count: licences.len() as i64,
            offline: offline.len() as i64,
        })
        .collect();
    out.sort_by_cached_key(|a| (-a.count, sort_key(&a.label), a.label.clone()));
    out.truncate(max);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Applicants {
    pub total: i64,
    pub person: i64,
    pub company: i64,
    pub foreign: i64,
}

pub fn applicants(rows: &[LicenceRow]) -> Applicants {
    let count = |f: fn(&LicenceRow) -> bool| rows.iter().filter(|r| f(r)).count() as i64;
    Applicants {
        total: rows.len() as i64,
        person: count(|r| r.for_person),
        company: count(|r| r.for_company),
        foreign: count(|r| r.for_foreign),
    }
}

/// Licences of the sector with at least one inquiry answered offline.
pub fn with_offline_checks(rows: &[LicenceRow]) -> i64 {
    rows.iter().filter(|r| r.offline_checks > 0).count() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str) -> LicenceRow {
        LicenceRow {
            id: id.to_owned(),
            issuer: Some("اتحادیه".to_owned()),
            days: Some(3),
            for_person: true,
            ..LicenceRow::default()
        }
    }

    fn item(license_id: &str, kind: &str, label: &str, mode: Option<&str>) -> ItemRow {
        ItemRow {
            license_id: license_id.to_owned(),
            kind: kind.to_owned(),
            label: label.to_owned(),
            mode: mode.map(str::to_owned),
        }
    }

    #[test]
    fn the_median_is_the_upper_middle_like_the_finder() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[5]), Some(5));
        assert_eq!(median(&[7, 1, 3]), Some(3));
        assert_eq!(median(&[1, 2, 3, 4]), Some(3));
    }

    #[test]
    fn issuers_are_counted_and_the_tail_is_folded() {
        let names = [
            Some("x"),
            Some("x"),
            Some("x"),
            Some("x"),
            Some("y"),
            Some("y"),
            Some("y"),
            Some("z"),
            Some("z"),
            None,
        ];
        let rows: Vec<LicenceRow> = names
            .iter()
            .enumerate()
            .map(|(i, n)| LicenceRow {
                issuer: n.map(str::to_owned),
                ..row(&i.to_string())
            })
            .collect();
        let all = issuers(&rows, 6);
        let pairs: Vec<(&str, i64)> = all.iter().map(|c| (c.label.as_str(), c.count)).collect();
        assert_eq!(pairs, [("x", 4), ("y", 3), ("z", 2), ("نامشخص", 1)]);
        let folded = issuers(&rows, 2);
        assert_eq!((folded[0].label.as_str(), folded[0].count), ("x", 4));
        assert_eq!(folded[1].count, 6);
        assert_eq!(folded[1].label, "سایر (۳ نهاد)");
    }

    #[test]
    fn stated_days_are_binned_and_the_medians_bin_marked() {
        let rows: Vec<LicenceRow> = [Some(3), Some(3), Some(7), Some(30), Some(90), None]
            .iter()
            .enumerate()
            .map(|(i, d)| LicenceRow {
                days: *d,
                ..row(&i.to_string())
            })
            .collect();
        let t = issue_time(&rows);
        assert_eq!((t.known, t.unknown), (5, 1));
        let counts: Vec<i64> = t.bins.iter().map(|b| b.count).collect();
        assert_eq!(counts, [2, 1, 0, 1, 0, 1]);
        assert_eq!(t.median, Some(7));
        assert_eq!(t.median_bin, Some(1));
    }

    #[test]
    fn most_asked_counts_licences_not_rows_and_tracks_offline_checks() {
        let items = [
            item("a", "inquiry", "سوء پیشینه", Some("برخط")),
            item("a", "inquiry", "سوء پیشینه", Some("برخط")),
            item("b", "inquiry", "سوء پیشینه", Some("غیر برخط")),
            item("b", "inquiry", "اماکن", Some("غیر برخط")),
            item("a", "document", "کارت ملی", None),
        ];
        let asked = |kind| -> Vec<(String, i64, i64)> {
            most_asked(&items, kind, 8)
                .into_iter()
                .map(|a| (a.label, a.count, a.offline))
                .collect()
        };
        assert_eq!(
            asked("inquiry"),
            [("سوء پیشینه".to_owned(), 2, 1), ("اماکن".to_owned(), 1, 1)]
        );
        assert_eq!(asked("document"), [("کارت ملی".to_owned(), 1, 0)]);
    }

    #[test]
    fn each_applicant_type_is_counted() {
        let rows = [
            LicenceRow {
                for_company: true,
                ..row("a")
            },
            LicenceRow {
                for_person: false,
                for_company: true,
                for_foreign: true,
                ..row("b")
            },
            row("c"),
        ];
        assert_eq!(
            applicants(&rows),
            Applicants {
                total: 3,
                person: 2,
                company: 2,
                foreign: 1
            }
        );
    }
}
