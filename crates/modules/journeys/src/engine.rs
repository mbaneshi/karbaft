//! The roadmap builder: a pure function. No database, no clock, no `sdk`.

use crate::definitions::OTHER_STAGE;
use crate::model::{Definition, Facts, Item, MarkedItem, Roadmap, Stage};

/// Places every item in the first stage whose kinds contain its kind, else in
/// a trailing "other" stage (only when something lands there). Input order is
/// kept inside a stage; nothing is dropped, doubled or reworded.
pub fn build(def: &Definition, items: &[Item], _facts: &Facts) -> Roadmap {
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
            for_applicant: true,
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
