//! The base kit and the licence families, computed from the catalogue. Pure:
//! plain structs in, plain structs out, no database. The rules equal
//! rah-andaz's own and were checked against its stored values on its real
//! catalogue (base kit, families, applicant flags: no differences).

use std::collections::{BTreeMap, BTreeSet};

/// A check is in the base kit when at least this share of the licences that
/// have a guide ask for it.
pub const BASE_KIT_SHARE: f64 = 0.5;

/// A mode that contains this word is offline («غیر برخط»).
const OFFLINE_WORD: &str = "غیر";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeItem {
    pub kind: String,
    pub label: String,
    pub answered_by: Option<String>,
    pub mode: Option<String>,
}

/// One licence as the derivation sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub id: String,
    pub title: String,
    pub has_guide: bool,
    pub items: Vec<RecipeItem>,
}

/// One inquiry (a «check»), shared by every licence that asks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRow {
    pub label: String,
    /// The most common answerer; ties go to the first alphabetically.
    pub answered_by: Option<String>,
    /// More than half of its rows have a mode containing «غیر».
    pub offline: bool,
    /// Licences asking for it, guide or not.
    pub license_count: i64,
    pub is_base_kit: bool,
}

/// Licences that ask for exactly the same inquiries, conditions and documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyRow {
    /// The smallest member licence id.
    pub id: String,
    pub size: i64,
    /// The shortest member title.
    pub sample_title: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Derived {
    /// By label.
    pub checks: Vec<CheckRow>,
    /// Largest first, then by id.
    pub families: Vec<FamilyRow>,
    /// Licence id to family id; a licence with nothing to compare is absent.
    pub family_of: BTreeMap<String, String>,
}

#[derive(Default)]
struct CheckAgg<'a> {
    licences: BTreeSet<&'a str>,
    guided: BTreeSet<&'a str>,
    authorities: BTreeMap<&'a str, usize>,
    rows: usize,
    offline_rows: usize,
}

pub fn derive(licences: &[Recipe]) -> Derived {
    let guided_total = licences.iter().filter(|l| l.has_guide).count();

    let mut aggs: BTreeMap<&str, CheckAgg> = BTreeMap::new();
    for l in licences {
        for item in l.items.iter().filter(|i| i.kind == "inquiry") {
            let label = item.label.trim();
            if label.is_empty() {
                continue;
            }
            let agg = aggs.entry(label).or_default();
            agg.licences.insert(&l.id);
            if l.has_guide {
                agg.guided.insert(&l.id);
            }
            agg.rows += 1;
            if item
                .mode
                .as_deref()
                .is_some_and(|m| m.contains(OFFLINE_WORD))
            {
                agg.offline_rows += 1;
            }
            if let Some(by) = item
                .answered_by
                .as_deref()
                .map(str::trim)
                .filter(|b| !b.is_empty())
            {
                *agg.authorities.entry(by).or_default() += 1;
            }
        }
    }
    let checks = aggs
        .into_iter()
        .map(|(label, agg)| {
            let mut best: Option<(&str, usize)> = None;
            for (by, n) in &agg.authorities {
                if best.is_none_or(|(_, top)| *n > top) {
                    best = Some((by, *n));
                }
            }
            CheckRow {
                label: label.to_owned(),
                answered_by: best.map(|(by, _)| by.to_owned()),
                offline: agg.offline_rows * 2 > agg.rows,
                license_count: agg.licences.len() as i64,
                is_base_kit: guided_total > 0
                    && agg.guided.len() as f64 / guided_total as f64 >= BASE_KIT_SHARE,
            }
        })
        .collect();

    let mut by_recipe: BTreeMap<String, Vec<&Recipe>> = BTreeMap::new();
    for l in licences {
        let parts: BTreeSet<String> = l
            .items
            .iter()
            .filter(|i| matches!(i.kind.as_str(), "inquiry" | "condition" | "document"))
            .filter(|i| !i.label.trim().is_empty())
            .map(|i| format!("{}:{}", i.kind, i.label.trim()))
            .collect();
        if parts.is_empty() {
            continue;
        }
        let key = parts.into_iter().collect::<Vec<_>>().join("\n");
        by_recipe.entry(key).or_default().push(l);
    }
    let mut families = Vec::new();
    let mut family_of = BTreeMap::new();
    for members in by_recipe.values() {
        let id = members
            .iter()
            .map(|m| m.id.as_str())
            .min()
            .unwrap_or_default()
            .to_owned();
        let sample = members
            .iter()
            .map(|m| m.title.as_str())
            .min_by_key(|t| (t.chars().count(), *t))
            .unwrap_or_default();
        for m in members {
            family_of.insert(m.id.clone(), id.clone());
        }
        families.push(FamilyRow {
            id,
            size: members.len() as i64,
            sample_title: sample.to_owned(),
        });
    }
    families.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.id.cmp(&b.id)));
    Derived {
        checks,
        families,
        family_of,
    }
}
