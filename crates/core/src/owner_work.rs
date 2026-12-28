//! What waits for the owner, as each module counts it, and what a module
//! still lacks before its public pages open. The server puts the owner's
//! brief and the setup checklist together from these answers, so it names no
//! module to do so. Registered with `ModuleBuilder::waiting` ([`Waits`]).
//!
//! A [`Waiting`] holds numbers and keys of the module's own words only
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
pub struct Waits {
    pub decisions: Option<Arc<dyn InboxSource>>,
    pub counts: Option<Arc<dyn OwnerWork>>,
}

impl Waits {
    /// Decisions only: `m.waiting(|db| Waits::decisions(Drafts { db }))`.
    pub fn decisions(source: impl InboxSource + 'static) -> Waits {
        Waits {
            decisions: Some(Arc::new(source)),
            counts: None,
        }
    }

    /// Counts only: `m.waiting(|db| Waits::counts(Tasks { db }))`.
    pub fn counts(work: impl OwnerWork + 'static) -> Waits {
        Waits {
            decisions: None,
            counts: Some(Arc::new(work)),
        }
    }
}

/// One line of the owner's brief, counted by its module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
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
    /// The right a person needs to be told the line.
    pub read: &'static str,
}

#[async_trait]
pub trait OwnerWork: Send + Sync {
    /// What waits on the site-local `day` (`YYYY-MM-DD`); nothing to say is an
    /// empty list. Reads only.
    async fn waiting(&self, _day: &str) -> anyhow::Result<Vec<Waiting>> {
        Ok(Vec::new())
    }

    /// What the module still lacks before its public pages open.
    async fn first_missing(&self) -> anyhow::Result<Setup> {
        Ok(Setup::Ready)
    }
}

/// What a module lacks before its public pages open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// Nothing.
    Ready,
    /// A step the owner fills on the dashboard screen at this path.
    Step(&'static str),
    /// Something no dashboard screen fills (the operator loads it), with the
    /// key of the module's own sentence saying so; a sale is refused with it.
    NotOnPanel(&'static str),
}
