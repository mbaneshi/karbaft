//! Named reads: a read of one of a module's records that a screen, or later a
//! public page, asks for by name. The module says which rows, their order and
//! what a caller may narrow by; the server answers under the caller's own
//! right on that record. A dashboard screen names its reads in its document.
//!
//! This file knows neither the page builder nor the module registry; both
//! look a name up here.

use crate::entity::EntityDef;
use crate::records::{Find, column};
use anyhow::ensure;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::RwLock;

/// Who may ask: whoever may read the record, signed in. A visitor never,
/// until a read can say so itself.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NamedRead {
    /// `<module>.<name>`.
    pub name: &'static str,
    pub label: &'static str,
    /// One of the module's record types.
    pub record: &'static str,
    /// What every answer keeps, the order and the page size.
    pub find: Find,
    /// The fields a caller may narrow by, each to one value.
    pub narrow: &'static [&'static str],
}

impl NamedRead {
    pub fn new(
        name: &'static str,
        label: &'static str,
        record: &'static str,
        find: Find,
    ) -> NamedRead {
        NamedRead {
            name,
            label,
            record,
            find,
            narrow: &[],
        }
    }

    pub fn narrow_by(mut self, fields: &'static [&'static str]) -> NamedRead {
        self.narrow = fields;
        self
    }

    /// The find narrowed to what was asked, or the name that is refused: a
    /// field not declared, or a value that is not one text, number or yes/no.
    pub fn narrowed(&self, asked: &BTreeMap<String, Value>) -> Result<Find, String> {
        let mut find = self.find.clone();
        for (name, value) in asked {
            let plain = value.is_string() || value.is_number() || value.is_boolean();
            let field = self.narrow.iter().find(|f| *f == name).filter(|_| plain);
            find = find.eq(field.ok_or(name)?, value.clone());
        }
        Ok(find)
    }
}

/// What one module declares while it registers.
#[derive(Default)]
pub(crate) struct Declared {
    pub reads: Vec<NamedRead>,
    pub screens: Vec<&'static str>,
}

/// Process-wide, like the page sources: a view is checked by a static
/// function that cannot reach a registry.
static READS: RwLock<Vec<&'static NamedRead>> = RwLock::new(Vec::new());
static SCREENS: RwLock<Vec<(String, &'static str)>> = RwLock::new(Vec::new());

/// Checks one module's reads (its own name, record and fields) and makes them
/// known with its screens. The same again is a no-op: a process may boot
/// several sites. The server checks the screens, once it has its views.
pub(crate) fn declare(module: &str, d: &Declared, own: &[EntityDef]) -> anyhow::Result<()> {
    for r in &d.reads {
        let name = r.name;
        let rest = name.strip_prefix(module).and_then(|n| n.strip_prefix('.'));
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        ensure!(
            rest.is_some_and(|n| !n.is_empty() && n.chars().all(plain)),
            "read {name}: the name must be {module}.<name> in a-z, 0-9, _"
        );
        let Some(def) = own.iter().find(|e| e.type_ == r.record) else {
            anyhow::bail!("read {name}: {} is not a record of {module}", r.record);
        };
        r.find.check(def)?;
        r.narrow.iter().try_for_each(|f| column(def, f).map(drop))?;
        let mut reads = READS.write().expect("read lock");
        match reads.iter().find(|x| x.name == name) {
            Some(old) => ensure!(*old == r, "read {name} is declared differently from before"),
            None => reads.push(Box::leak(Box::new(r.clone()))),
        }
    }
    let mut screens = SCREENS.write().expect("screen lock");
    for s in &d.screens {
        if !screens.iter().any(|(m, x)| m == module && x == s) {
            screens.push((module.to_owned(), s));
        }
    }
    Ok(())
}

pub fn named(name: &str) -> Option<&'static NamedRead> {
    all().into_iter().find(|r| r.name == name)
}

/// Every read known in this process.
pub fn all() -> Vec<&'static NamedRead> {
    READS.read().expect("read lock").clone()
}

/// Every screen known in this process, with its module's id.
pub fn screens() -> Vec<(String, &'static str)> {
    SCREENS.read().expect("screen lock").clone()
}
