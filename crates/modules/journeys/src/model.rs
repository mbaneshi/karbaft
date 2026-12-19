//! Plain types: no database, no engine. A source turns its rows into `Item`s.

use std::collections::BTreeMap;

/// One catalogue item. Text is carried byte for byte, never normalised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    pub kind: String,
    pub label: String,
    pub description: Option<String>,
    pub amount: Option<String>,
}

/// Facts a visitor gave, by name (for licences: `applicant`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts(pub BTreeMap<String, String>);

/// Words that tie an item to one kind of applicant (`who`).
#[derive(Debug, Clone, Copy)]
pub struct AudienceRule {
    pub who: &'static str,
    pub phrases: &'static [&'static str],
}

/// A stage and the item kinds it holds.
#[derive(Debug, Clone, Copy)]
pub struct StageDef {
    pub id: &'static str,
    pub title: &'static str,
    pub kinds: &'static [&'static str],
}

/// A journey definition as data: stage order, kind mapping, audience words.
#[derive(Debug, Clone, Copy)]
pub struct Definition {
    pub stages: &'static [StageDef],
    pub audience: &'static [AudienceRule],
}

/// An item with its audience mark. Nothing is dropped: `for_applicant` only
/// says whether the item's words point at another applicant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkedItem {
    pub item: Item,
    pub for_applicant: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
    pub id: &'static str,
    pub title: &'static str,
    pub items: Vec<MarkedItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roadmap {
    pub stages: Vec<Stage>,
    /// Items per stage id.
    pub counts: BTreeMap<String, usize>,
}
