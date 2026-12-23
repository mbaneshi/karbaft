//! The computed half of an article (stage 3 of #426), ported from rah-andaz
//! (`src/lib/articles/slice.ts`): numbers and tables over any set of
//! licences. Pure; a sector page passes its sector's licences. Medians are
//! the finder's (the upper one when the count is even).

use crate::search::{normalize_fa, sort_key};
use crate::sectors::median;
use std::collections::{BTreeMap, BTreeSet};

/// Rows in the fastest and slowest tables.
const EXTREMES: usize = 5;
/// Rows in the table of licences with the fewest requirements.
const FEWEST: usize = 50;
/// Families listed.
const FAMILIES: usize = 8;

/// One licence of the set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SummaryRow {
    pub id: String,
    pub title: String,
    pub issuer: Option<String>,
    pub days: Option<i64>,
    /// `None` for a licence the finder has no row for.
    pub requirements: Option<i64>,
    /// The family `licenses.derive` placed it in.
    pub family: Option<String>,
}

/// One cost row of a licence of the set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostRow {
    pub license_id: String,
    pub label: String,
    pub amount: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fee {
    /// The middle of the licences' totals; a total is every cost row of one
    /// licence added up. A stated zero counts.
    pub median: Option<i64>,
    pub licences: i64,
    /// Left out because their fee differs by city.
    pub by_city: i64,
    /// Left out because one of their cost rows states no readable amount.
    pub unreadable: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Family {
    /// The shortest title among its licences in the set.
    pub example: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Over the licences whose requirements are known.
    pub median_requirements: Option<i64>,
    /// Licences with no requirement listed: not known, so not counted as zero.
    pub unknown_requirements: i64,
    pub fee: Fee,
    pub fastest: Vec<SummaryRow>,
    /// Empty when fewer than two licences state a time.
    pub slowest: Vec<SummaryRow>,
    pub fewest: Vec<SummaryRow>,
    pub families: Vec<Family>,
}

/// A cost row that applies only in some places.
fn by_city(label: &str) -> bool {
    let label = normalize_fa(label);
    ["کلانشهر", "کلان شهر", "سایر شهر", "مناطق محروم"]
        .iter()
        .any(|w| label.contains(w))
}

/// "1,650,000" or "۵۰۰" (the unit is not stated by the portal); «رایگان» is
/// zero. `None` for anything else.
fn amount(text: &str) -> Option<i64> {
    let text = text.trim();
    if text == "رایگان" {
        return Some(0);
    }
    let digits: String = text
        .chars()
        .filter(|c| !matches!(c, ',' | '،' | '٬' | '\u{200c}') && !c.is_whitespace())
        .map(|c| match c {
            '۰'..='۹' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            other => other,
        })
        .collect();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn fee(rows: &[SummaryRow], costs: &[CostRow]) -> Fee {
    let ids: BTreeSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let in_set = costs.iter().filter(|c| ids.contains(c.license_id.as_str()));
    let cities: BTreeSet<&str> = in_set
        .clone()
        .filter(|c| by_city(&c.label))
        .map(|c| c.license_id.as_str())
        .collect();
    // `None` once one part of a licence's fee cannot be read: a sum of the
    // rest would be less than what is asked.
    let mut totals: BTreeMap<&str, Option<i64>> = BTreeMap::new();
    for c in in_set {
        if cities.contains(c.license_id.as_str()) {
            continue;
        }
        let part = c.amount.as_deref().and_then(amount);
        let total = totals.entry(c.license_id.as_str()).or_insert(Some(0));
        *total = total.zip(part).map(|(t, n)| t.saturating_add(n));
    }
    let unreadable = totals.values().filter(|t| t.is_none()).count();
    let totals: Vec<i64> = totals.into_values().flatten().collect();
    Fee {
        median: median(&totals),
        licences: totals.len() as i64,
        by_city: cities.len() as i64,
        unreadable: unreadable as i64,
    }
}

fn families(rows: &[SummaryRow]) -> Vec<Family> {
    let mut members: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in rows {
        if let Some(f) = r.family.as_deref() {
            members.entry(f).or_default().push(&r.title);
        }
    }
    let mut out: Vec<Family> = members
        .into_values()
        .filter(|titles| titles.len() >= 2)
        .filter_map(|titles| {
            let example = titles
                .iter()
                .min_by_key(|t| (t.chars().count(), sort_key(t)))?;
            Some(Family {
                example: (*example).to_owned(),
                count: titles.len() as i64,
            })
        })
        .collect();
    out.sort_by_cached_key(|f| (-f.count, sort_key(&f.example)));
    out.truncate(FAMILIES);
    out
}

pub fn summarize(rows: &[SummaryRow], costs: &[CostRow]) -> Summary {
    let mut timed: Vec<&SummaryRow> = rows.iter().filter(|r| r.days.is_some()).collect();
    timed.sort_by_cached_key(|r| (r.days, sort_key(&r.title), r.id.clone()));
    let fastest = timed.iter().take(EXTREMES).map(|r| (*r).clone()).collect();
    let slowest = if timed.len() > 1 {
        let last = timed.iter().rev().take(EXTREMES);
        last.map(|r| (*r).clone()).collect()
    } else {
        Vec::new()
    };
    let listed = |r: &SummaryRow| r.requirements.filter(|n| *n > 0);
    let mut fewest: Vec<&SummaryRow> = rows.iter().filter(|r| listed(r).is_some()).collect();
    fewest.sort_by_cached_key(|r| (listed(r), sort_key(&r.title), r.id.clone()));
    let requirements: Vec<i64> = rows.iter().filter_map(listed).collect();
    Summary {
        median_requirements: median(&requirements),
        unknown_requirements: (rows.len() - requirements.len()) as i64,
        fee: fee(rows, costs),
        fastest,
        slowest,
        fewest: fewest.into_iter().take(FEWEST).cloned().collect(),
        families: families(rows),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, title: &str, days: Option<i64>, req: i64, family: Option<&str>) -> SummaryRow {
        SummaryRow {
            id: id.into(),
            title: title.into(),
            issuer: None,
            days,
            requirements: Some(req),
            family: family.map(Into::into),
        }
    }

    fn cost(id: &str, label: &str, amount: &str) -> CostRow {
        CostRow {
            license_id: id.into(),
            label: label.into(),
            amount: Some(amount.into()),
        }
    }

    fn ids(rows: &[SummaryRow]) -> Vec<&str> {
        rows.iter().map(|r| r.id.as_str()).collect()
    }

    /// Six licences, counted by hand.
    fn set() -> Vec<SummaryRow> {
        vec![
            row("1", "الف", Some(10), 4, Some("f")),
            row("2", "ب ب ب", Some(3), 9, Some("f")),
            row("3", "پ", Some(30), 1, None),
            row("4", "ت", Some(7), 6, Some("alone")),
            row("5", "ث", None, 2, Some("f")),
            row("6", "ج", Some(60), 8, None),
        ]
    }

    fn costs() -> Vec<CostRow> {
        vec![
            cost("1", "هزینه صدور", "1,000"),
            cost("1", "هزینه کارشناسی", "500"),
            cost("2", "هزینه صدور", "200"),
            cost("3", "هزینه صدور", "9000"),
            // City-dependent: the whole licence is left out.
            cost("4", "برای کلانشهرها", "800"),
            cost("4", "هزینه صدور", "100"),
            // Free is a stated zero, not an unknown.
            cost("5", "هزینه صدور", "رایگان"),
            cost("6", "هزینه صدور", "0"),
            // Not in the set.
            cost("99", "هزینه صدور", "1"),
        ]
    }

    #[test]
    fn median_requirements_is_the_upper_middle() {
        // 1 2 4 6 8 9
        assert_eq!(summarize(&set(), &costs()).median_requirements, Some(6));
    }

    #[test]
    fn the_median_fee_sums_per_licence_and_leaves_city_fees_out() {
        // Totals: 1500, 200, 9000, 0, 0; sorted 0 0 200 1500 9000.
        let fee = summarize(&set(), &costs()).fee;
        assert_eq!(fee.median, Some(200));
        assert_eq!(fee.licences, 5);
        assert_eq!(fee.by_city, 1);
        assert_eq!(fee.unreadable, 0);
    }

    #[test]
    fn a_fee_with_one_unreadable_part_has_no_total() {
        let costs = [
            cost("1", "هزینه صدور", "1,000"),
            cost("1", "هزینه کارشناسی", "۵۰۰"),
            cost("2", "هزینه صدور", "1,000"),
            cost("2", "هزینه کارشناسی", "متغیر"),
            cost("3", "هزینه صدور", "٢٠٠"),
            cost("4", "هزینه صدور", "1.5"),
        ];
        // Totals 1500 and 200; 2 and 4 are left out and counted.
        let fee = summarize(&set(), &costs).fee;
        assert_eq!(
            (fee.median, fee.licences, fee.unreadable),
            (Some(1500), 2, 2)
        );
    }

    #[test]
    fn a_city_fee_is_known_however_it_is_spelled() {
        let costs = [
            cost("1", "هزینه در كلانشهرها", "100"),
            cost("2", "هزینه در کلان\u{200c}شهر", "100"),
        ];
        assert_eq!(summarize(&set(), &costs).fee.by_city, 2);
    }

    #[test]
    fn a_licence_with_no_requirement_listed_is_not_the_easiest() {
        let mut rows = set();
        rows.push(row("7", "ا", None, 0, None));
        let s = summarize(&rows, &[]);
        assert_eq!(s.unknown_requirements, 1);
        assert_eq!(s.median_requirements, Some(6));
        assert_eq!(ids(&s.fewest), ["3", "5", "1", "4", "6", "2"]);
    }

    #[test]
    fn the_speed_tables_skip_licences_with_no_time() {
        let s = summarize(&set(), &costs());
        assert_eq!(ids(&s.fastest), ["2", "4", "1", "3", "6"]);
        assert_eq!(ids(&s.slowest), ["6", "3", "1", "4", "2"]);
    }

    #[test]
    fn the_fewest_requirements_come_first() {
        assert_eq!(
            ids(&summarize(&set(), &costs()).fewest),
            ["3", "5", "1", "4", "6", "2"]
        );
    }

    #[test]
    fn a_family_needs_two_licences_and_takes_its_shortest_title() {
        assert_eq!(
            summarize(&set(), &costs()).families,
            [Family {
                example: "ث".into(),
                count: 3
            }]
        );
    }

    #[test]
    fn an_empty_set_has_no_numbers_and_no_tables() {
        let s = summarize(&[], &costs());
        assert_eq!(s.median_requirements, None);
        assert_eq!(
            s.fee,
            Fee {
                median: None,
                licences: 0,
                by_city: 0,
                unreadable: 0
            }
        );
        assert!(s.fastest.is_empty() && s.slowest.is_empty());
        assert!(s.fewest.is_empty() && s.families.is_empty());
    }

    #[test]
    fn one_timed_licence_has_no_slowest_table() {
        let s = summarize(&[row("1", "الف", Some(5), 1, None)], &[]);
        assert_eq!(ids(&s.fastest), ["1"]);
        assert!(s.slowest.is_empty());
    }
}
