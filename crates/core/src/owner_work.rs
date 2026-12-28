//! What waits for the owner, as each module counts it, and what a module
//! still lacks before its public pages open: two questions, asked separately.
//! The server puts the owner's brief and the setup checklist together from the
//! answers, so it names no module to do so. Counts are registered with
//! `ModuleBuilder::waiting` ([`Waits`]), what is missing with
//! `ModuleBuilder::readiness` ([`Readiness`]).
//!
//! A [`WaitingCount`] holds numbers and keys of the module's own words only
//! (`ModuleBuilder::wording`): no visitor's name, number or text can reach the
//! brief, which leaves the site by SMS or Bale, and the server says the words
//! in the brief's language.

use crate::inbox_item::InboxSource;
use async_trait::async_trait;
use std::sync::Arc;

/// What waits for a person in one module, through one door
/// (`ModuleBuilder::waiting`): the decisions the inbox lists one by one, and
/// the counts of work the owner's brief and setup list read. Two kinds of
/// answer, kept apart: a count holds no visitor's text, a decision may.
/// Made only by [`Waits::decisions`] and [`Waits::counts`].
pub struct Waits {
    decisions: Option<Arc<dyn InboxSource>>,
    counts: Option<Arc<dyn WaitingCounts>>,
}

/// What a [`Waits`] holds, taken apart for the module registry.
pub(crate) type WaitsParts = (Option<Arc<dyn InboxSource>>, Option<Arc<dyn WaitingCounts>>);

impl Waits {
    /// Decisions only: `m.waiting(|db| Waits::decisions(Drafts { db }))`.
    pub fn decisions(source: impl InboxSource + 'static) -> Waits {
        Waits {
            decisions: Some(Arc::new(source)),
            counts: None,
        }
    }

    /// Counts only: `m.waiting(|db| Waits::counts(Tasks { db }))`.
    pub fn counts(work: impl WaitingCounts + 'static) -> Waits {
        Waits {
            decisions: None,
            counts: Some(Arc::new(work)),
        }
    }

    pub(crate) fn into_parts(self) -> WaitsParts {
        (self.decisions, self.counts)
    }
}

/// One line of the owner's brief, counted by its module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingCount {
    /// How many wait (for a line with a day: today's).
    pub count: i64,
    /// Of the same kind, due before today; said after `late_word`.
    pub late: i64,
    /// When the oldest started waiting (RFC 3339): the line then says its age
    /// and is one of the first lines.
    pub oldest: Option<String>,
    /// The key of the words after the count, e.g. `leads.owner.unanswered`.
    pub noun: &'static str,
    /// The key of the words after the count when an SMS has no room for more.
    pub short: &'static str,
    /// The key of the word after `late`; empty when nothing is ever late.
    pub late_word: &'static str,
    /// Left out of an SMS that would not fit otherwise; such lines come last.
    pub optional: bool,
    /// The dashboard screen that shows the same number.
    pub href: &'static str,
    /// The right a person needs to be told the line. The boot refuses a right
    /// that no command asks for and that reads no declared record.
    pub read: &'static str,
}

#[async_trait]
pub trait WaitingCounts: Send + Sync {
    /// What waits on the site-local `day` (`YYYY-MM-DD`); nothing to say is an
    /// empty list. Reads only.
    async fn counts(&self, day: &str) -> anyhow::Result<Vec<WaitingCount>>;
}

/// What a module still lacks before its public pages open. Not something that
/// waits for a person: it decides whether those pages may open.
#[async_trait]
pub trait Readiness: Send + Sync {
    /// Reads only.
    async fn missing(&self) -> anyhow::Result<Missing>;

    /// The module's lines of the owner's setup list, in the order listed.
    /// The list shows them while the module is switched on. Reads only.
    async fn setup_steps(&self) -> anyhow::Result<Vec<SetupStep>> {
        Ok(Vec::new())
    }

    /// The module's stored rows the check before a site is delivered reads
    /// for sample text, as `(kind, data)` with the data as stored (JSON
    /// text); asked while the module is off too. Reads only.
    async fn sample_rows(&self) -> anyhow::Result<Vec<(&'static str, String)>> {
        Ok(Vec::new())
    }
}

/// One line of the owner's setup list, answered by its module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupStep {
    /// The name the dashboard draws the line by.
    pub key: &'static str,
    pub done: bool,
    /// The dashboard path it is done on.
    pub href: &'static str,
    pub skippable: bool,
    /// Listed after the facts only the owner can write, not before them.
    pub after_facts: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Nothing,
    /// A step the owner fills on the dashboard screen at this path.
    Step(&'static str),
    /// Something no dashboard screen fills (the operator loads it), with the
    /// key of the module's own sentence saying so; a sale is refused with it.
    NotOnPanel(&'static str),
}
