//! The host's side of a module's dashboard read (`NamedRead::screen`): put
//! into the views' registry at the start, and who may ask one. Every host
//! serves it at [`ROUTE`] and asks [`may_ask`] before the load.

use crate::auth::Actor;
use crate::module::ModuleRegistry;
use crate::policy::{Decision, Policy};
use crate::view::{self, ReadDecl, Shape};

/// The address a module's dashboard read is listed with.
pub const ROUTE: &str = "GET /v1/reads/{name}";

/// Lists the dashboard reads the modules declared. A second declaration of a
/// name that differs from the first is refused.
pub fn install(modules: &ModuleRegistry) -> anyhow::Result<()> {
    for r in modules.screen_reads().screens() {
        let decl = ReadDecl {
            name: r.name,
            label: r.label,
            shape: Shape::Scalar,
            filters: r.filters,
            fields: r
                .fields
                .into_iter()
                .map(|f| &*f.leak())
                .collect::<Vec<_>>()
                .leak(),
            route: ROUTE,
            permission: r.right,
        };
        view::register_read(&r.owner, decl)?;
    }
    Ok(())
}

/// Why a person does not get a read.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused<'a> {
    ModuleOff,
    Forbidden,
    /// The first name asked by that is no filter of the read.
    Filter(&'a str),
}

/// The three checks, in this order: the owner of `read` is on, `actor` holds
/// its right, and every name in `asked` is one of its filters. The order
/// matters: a person without the right is told no filter's name.
///
/// In the kernel because outside it every host would write the read's right
/// check again, and one of them would leave it out.
pub fn may_ask<'a>(
    read: &ReadDecl,
    modules: &ModuleRegistry,
    policy: &dyn Policy,
    actor: &Actor,
    mut asked: impl Iterator<Item = &'a str>,
) -> Result<(), Refused<'a>> {
    let owner = read.name.split('.').next().unwrap_or_default();
    if !modules.is_enabled(owner) && !modules.open_to_read(owner) {
        return Err(Refused::ModuleOff);
    }
    if let Decision::Deny { .. } = policy.check(actor, read.permission) {
        return Err(Refused::Forbidden);
    }
    match asked.find(|k| !read.filters.contains(k)) {
        Some(k) => Err(Refused::Filter(k)),
        None => Ok(()),
    }
}
