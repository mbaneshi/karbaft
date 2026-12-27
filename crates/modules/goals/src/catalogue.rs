//! The goals a site may set, in code. A goal record names one entry here and
//! nothing else: which reads give its number, which read finds the cases at
//! risk and which one step may help them. Nothing a person types into a goal
//! can make the goals job run another command.
//!
//! This file is the one place in the goals code that names other modules'
//! commands. Adding an entry is a reviewed change.

/// One kind of goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// Stored in the goal record.
    pub name: &'static str,
    /// What the owner reads.
    pub label: &'static str,
    /// What the goal's one number (`param`) means for this entry, in the
    /// owner's words; `None` when the measure does not use it.
    pub param_word: Option<&'static str>,
    /// A pure read taking `{from, to, param}` and answering
    /// `{hit, miss, open, detail}`.
    pub measure: &'static str,
    /// The module the reads belong to: the entry is offered only where it is
    /// built in.
    pub module: &'static str,
    /// A pure read taking `{from, to, param, before}` and answering
    /// `{acts: [input, ..]}`, each the input of [`Entry::act`].
    pub at_risk: Option<&'static str>,
    /// The one step the goal may start for a case at risk. It must itself be
    /// safe to call twice for the same case, and answer `{asked: bool}`:
    /// whether it took the case up or skipped it.
    pub act: Option<&'static str>,
    /// A case of the period may still be decided `param` hours after the
    /// period ends (a deadline that falls in the next period): the period
    /// is kept open that long.
    pub settles_after_param_hours: bool,
    /// What the goals job needs to run the three.
    pub perms: &'static [&'static str],
}

pub const CATALOGUE: &[Entry] = &[
    Entry {
        name: "first_answer_within",
        label: "پاسخ اول به درخواست‌ها در مهلت",
        param_word: Some("مهلت پاسخ (ساعت)"),
        measure: "lead.answered_within",
        module: "leads",
        at_risk: Some("lead.at_risk"),
        act: Some("lead.followup.due"),
        settles_after_param_hours: true,
        perms: &["lead:count", "lead:system"],
    },
    Entry {
        name: "bookings_kept",
        label: "نوبت‌هایی که بیمار آمد",
        param_word: None,
        measure: "appointment.kept",
        module: "appointments",
        at_risk: Some("appointment.kept_at_risk"),
        act: Some("appointment.remind_early"),
        settles_after_param_hours: false,
        perms: &["booking:count", "booking:remind"],
    },
];

/// The goals job's rights: every entry's, and the module's own right to keep
/// its readings ([`crate::reading::PERM`]), and nothing else. A test holds
/// that this is exactly their union.
pub const PERMS: &[&str] = &[
    "lead:count",
    "lead:system",
    "booking:count",
    "booking:remind",
    "goal:system",
];

pub fn find(name: &str) -> Option<&'static Entry> {
    CATALOGUE.iter().find(|e| e.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_jobs_rights_are_exactly_the_entries() {
        let union: BTreeSet<&str> = CATALOGUE
            .iter()
            .flat_map(|e| e.perms)
            .copied()
            .chain([crate::reading::PERM])
            .collect();
        let declared: BTreeSet<&str> = PERMS.iter().copied().collect();
        assert_eq!(union, declared);
        assert_eq!(declared.len(), PERMS.len(), "no right twice");
    }

    #[test]
    fn names_are_unique_and_an_act_needs_an_at_risk_read() {
        let names: BTreeSet<&str> = CATALOGUE.iter().map(|e| e.name).collect();
        assert_eq!(names.len(), CATALOGUE.len());
        for e in CATALOGUE {
            assert_eq!(e.at_risk.is_some(), e.act.is_some(), "{}", e.name);
        }
    }
}
