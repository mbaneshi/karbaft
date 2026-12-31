//! The dashboard reads the modules declared, put into the views' registry.
//! It stays with the server: `karb-views` reaches the kernel by
//! `karb_core::view` only, and this asks the module registry.

use karb_core::module::ModuleRegistry;
use karb_core::view::{self, ReadDecl, Shape};

/// Lists the dashboard reads the modules declared (`NamedRead::screen`),
/// served at `GET /v1/reads/{name}`. A second declaration of a name that
/// differs from the first is refused.
pub fn install_module_reads(modules: &ModuleRegistry) -> anyhow::Result<()> {
    for r in modules.screen_reads().screens() {
        let decl = ReadDecl {
            name: r.name,
            label: r.label,
            shape: shape_of(&r.parts),
            filters: r.filters,
            fields: r
                .fields
                .into_iter()
                .map(|f| &*f.leak())
                .collect::<Vec<_>>()
                .leak(),
            route: MODULE_READ,
            permission: r.right,
        };
        view::register_read(&r.owner, decl)?;
    }
    Ok(())
}

/// A read with one list of rows may be bound by a table too; with none or
/// several, nothing says which list a table would take. So a read from which a
/// page takes its table must not get a second list: its shape would change and
/// the table fall. Give the new list a read of its own.
fn shape_of(parts: &serde_json::Value) -> Shape {
    let parts = parts.as_object().into_iter().flatten();
    match parts.filter(|(_, part)| part["list"] == true).count() {
        1 => Shape::Listed,
        _ => Shape::Scalar,
    }
}

pub(crate) const MODULE_READ: &str = "GET /v1/reads/{name}";
