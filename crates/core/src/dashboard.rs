//! What a module gives the dashboard: its screen documents, the reads they
//! name, and its own views. A read names one of the module's records with a
//! [`Find`]; the server runs it under the caller's own right on that record,
//! as `/v1/entities` does. Nothing here says who may read.

use crate::entity::EntityDef;
use crate::records::{Find, column};

#[derive(Debug, Default)]
pub struct Dashboard {
    /// `{screen, arguments, root}` documents; the server checks each at boot.
    pub screens: &'static [&'static str],
    pub reads: Vec<DashboardRead>,
    /// View Definitions as JSON, as `crates/server/src/views/`.
    pub views: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct DashboardRead {
    /// `<module>.<name>`.
    pub name: &'static str,
    pub label: &'static str,
    /// One of the module's record types.
    pub record: &'static str,
    /// The conditions every answer keeps, the order and the page size.
    pub find: Find,
    /// The fields a screen may narrow by, each to one value.
    pub filters: &'static [&'static str],
}

/// The boot checks of one module's reads: its own record, its own fields.
/// The server makes the reads known to the view check and checks the screens,
/// so that nothing here names the page builder.
pub(crate) fn check(module: &str, d: &Dashboard, records: &[EntityDef]) -> anyhow::Result<()> {
    for r in &d.reads {
        let name = r.name;
        let Some(def) = records.iter().find(|e| e.type_ == r.record) else {
            anyhow::bail!("read {name}: {} is not a record of {module}", r.record);
        };
        r.find.check(def)?;
        for f in r.filters {
            column(def, f)?;
        }
    }
    Ok(())
}
