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
use chrono::Datelike;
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
    /// The right a person needs to be told the line, one of
    /// [`WaitingCounts::rights`].
    pub read: &'static str,
}

impl WaitingCount {
    /// The line for records that a clean-up of personal data had to leave.
    /// The owner hears of them on Saturdays, the week's first day, until they
    /// are mended; on another day the count is zero, which the brief does not
    /// say. One rule for every such clean-up.
    pub fn left_behind(
        day: &str,
        count: i64,
        noun: &'static str,
        href: &'static str,
        read: &'static str,
    ) -> WaitingCount {
        let day = day.parse::<chrono::NaiveDate>();
        let saturday = day.is_ok_and(|d| d.weekday() == chrono::Weekday::Sat);
        WaitingCount {
            count: if saturday { count } else { 0 },
            late: 0,
            oldest: None,
            noun,
            short: noun,
            late_word: "",
            optional: false,
            href,
            read,
        }
    }
}

#[async_trait]
pub trait WaitingCounts: Send + Sync {
    /// Every right a line may name, said without reading anything: the boot
    /// refuses one that no command asks for and that reads no declared record,
    /// and runs none of the module's counting to learn it.
    fn rights(&self) -> &[&'static str];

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

    /// "I have rows, but none of them is real": only a demo's samples. Reads
    /// only; false unless the module says otherwise.
    async fn only_samples(&self) -> anyhow::Result<bool> {
        Ok(false)
    }

    /// The module's own steps in the owner's checklist; none unless it says so.
    async fn owner_steps(&self) -> anyhow::Result<Vec<OwnerStep>> {
        Ok(Vec::new())
    }
}

/// A module's step for its owner: a `key` no other says, `href` its screen.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct OwnerStep {
    pub key: &'static str,
    pub state: StepState,
    pub href: &'static str,
    pub skippable: bool,
    /// Its place in the checklist, lowest first. The host's own steps stand at
    /// 10 to 80 and, last, at 1000; a step that does not say stands at 120.
    pub order: u16,
}

#[derive(Clone, Copy)]
pub enum StepState {
    Open,
    Seeded,
    Done,
}

impl OwnerStep {
    pub fn open(key: &'static str, href: &'static str) -> Self {
        Self::said(StepState::Open, key, href)
    }
    pub fn seeded(key: &'static str, href: &'static str) -> Self {
        Self::said(StepState::Seeded, key, href)
    }
    pub fn done(key: &'static str, href: &'static str) -> Self {
        Self::said(StepState::Done, key, href)
    }
    fn said(state: StepState, key: &'static str, href: &'static str) -> Self {
        Self {
            key,
            state,
            href,
            skippable: false,
            order: 120,
        }
    }
    pub fn at(mut self, order: u16) -> Self {
        self.order = order;
        self
    }
    pub fn skippable(mut self) -> Self {
        self.skippable = true;
        self
    }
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

/// What every module declared about waiting work and about what it lacks, in
/// module order. Apart from the module registry, so that neither the list nor
/// its rules lie among the areas that need each other.
#[derive(Default)]
pub(crate) struct Declared {
    counts: Vec<(String, Arc<dyn WaitingCounts>)>,
    readiness: Vec<(String, Arc<dyn Readiness>)>,
}

impl Declared {
    pub(crate) fn add_counts(
        &mut self,
        module: &str,
        said: Arc<dyn WaitingCounts>,
    ) -> anyhow::Result<()> {
        let said = Arc::new(DeclaredOnly {
            module: module.to_owned(),
            inner: said,
        });
        once(&mut self.counts, module, said, "its counts")
    }

    pub(crate) fn add_readiness(
        &mut self,
        module: &str,
        said: Arc<dyn Readiness>,
    ) -> anyhow::Result<()> {
        once(&mut self.readiness, module, said, "what it lacks")
    }

    /// Pages that show another module's rows (`reads`) lack what that lacks.
    /// Two that say what is missing, itself among them, stop the start.
    pub(crate) fn share_readiness<'a>(
        &mut self,
        modules: impl Iterator<Item = (&'a String, &'a Vec<String>)>,
    ) -> anyhow::Result<()> {
        for (reader, reads) in modules.filter(|(_, reads)| !reads.is_empty()) {
            let says = |(id, _): &&(String, _)| id == reader || reads.contains(id);
            let said: Vec<_> = self.readiness.iter().filter(says).cloned().collect();
            anyhow::ensure!(
                said.len() < 2,
                "module {reader}: more than one says what its pages lack, of itself and {reads:?}"
            );
            if let Some((_, one)) = said.into_iter().find(|(id, _)| id != reader) {
                self.add_readiness(reader, one)?;
            }
        }
        Ok(())
    }

    pub(crate) fn counts(&self) -> Vec<(String, Arc<dyn WaitingCounts>)> {
        self.counts.clone()
    }

    pub(crate) fn readiness(&self) -> Vec<(String, Arc<dyn Readiness>)> {
        self.readiness.clone()
    }

    /// Refuses a waiting count whose right does not exist: a count is told to
    /// whoever holds its right, so a mistyped one would hide the line for good.
    pub(crate) fn check_rights(&self, exists: impl Fn(&str) -> bool) -> anyhow::Result<()> {
        for (module, counts) in &self.counts {
            if let Some(right) = counts.rights().iter().find(|r| !exists(r)) {
                anyhow::bail!(
                    "module {module}: no command or record has the right {right:?} of a waiting count"
                );
            }
        }
        Ok(())
    }
}

fn once<T>(said: &mut Vec<(String, T)>, module: &str, new: T, what: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        said.iter().all(|(m, _)| m != module),
        "module {module} says {what} twice"
    );
    said.push((module.to_owned(), new));
    Ok(())
}

/// A module's counts, held to the rights it declared: a line with another one
/// would be told by a right the start never checked, so it alone is left out.
struct DeclaredOnly {
    module: String,
    inner: Arc<dyn WaitingCounts>,
}

#[async_trait]
impl WaitingCounts for DeclaredOnly {
    fn rights(&self) -> &[&'static str] {
        self.inner.rights()
    }
    async fn counts(&self, day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut lines = self.inner.counts(day).await?;
        lines.retain(|line| {
            let declared = self.rights().contains(&line.read);
            if !declared {
                tracing::error!(
                    module = %self.module,
                    right = line.read,
                    "a waiting count names an undeclared right; its line is left out"
                );
            }
            declared
        });
        Ok(lines)
    }
}
