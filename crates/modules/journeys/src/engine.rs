//! The roadmap builder: a pure function. No database, no clock, no `sdk`.

use crate::definitions::OTHER_STAGE;
use crate::model::{Definition, Facts, Item, MarkedItem, Roadmap, Stage};

/// Places every item in the first stage whose kinds contain its kind, else in
/// a trailing "other" stage (only when something lands there). Input order is
/// kept inside a stage; nothing is dropped, doubled or reworded.
pub fn build(def: &Definition, items: &[Item], facts: &Facts) -> Roadmap {
    let applicant = facts.0.get("applicant").map(String::as_str);
    let mut stages: Vec<Stage> = def
        .stages
        .iter()
        .map(|s| Stage {
            id: s.id,
            title: s.title,
            items: Vec::new(),
        })
        .collect();
    let mut other = Stage {
        id: OTHER_STAGE.id,
        title: OTHER_STAGE.title,
        items: Vec::new(),
    };
    for item in items {
        let marked = MarkedItem {
            item: item.clone(),
            for_applicant: for_applicant(def, item, applicant),
        };
        match def
            .stages
            .iter()
            .position(|s| s.kinds.contains(&item.kind.as_str()))
        {
            Some(i) => stages[i].items.push(marked),
            None => other.items.push(marked),
        }
    }
    if !other.items.is_empty() {
        stages.push(other);
    }
    let counts = stages
        .iter()
        .map(|s| (s.id.to_owned(), s.items.len()))
        .collect();
    Roadmap { stages, counts }
}

/// An item is marked "not for this applicant" only when its text names another
/// applicant's words and none of this applicant's. An absent or unknown
/// applicant marks nothing. Plain substring matching, no regex.
fn for_applicant(def: &Definition, item: &Item, applicant: Option<&str>) -> bool {
    let Some(me) = applicant else { return true };
    if !def.audience.iter().any(|r| r.who == me) {
        return true;
    }
    let text = |needle: &str| {
        item.label.contains(needle)
            || item
                .description
                .as_deref()
                .is_some_and(|d| d.contains(needle))
    };
    let names = |who_is_me: bool| {
        def.audience
            .iter()
            .filter(|r| (r.who == me) == who_is_me)
            .any(|r| r.phrases.iter().any(|p| text(p)))
    };
    names(true) || !names(false)
}
