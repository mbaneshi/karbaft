//! The dashboard reads the modules declared, put into the views' registry.
//! The server goes over them once at its start.

use karb_tree::view::{self, ReadDecl, Shape};

/// Lists one dashboard read a module declared (`NamedRead::screen`), served at
/// `GET /v1/reads/{name}`. A second declaration of a name that differs from the
/// first is refused.
pub fn install_module_read(
    owner: &str,
    name: &'static str,
    label: &'static str,
    filters: &'static [&'static str],
    fields: Vec<String>,
    right: &'static str,
    parts: &serde_json::Value,
) -> anyhow::Result<()> {
    let fields: Vec<&'static str> = fields.into_iter().map(|f| &*f.leak()).collect();
    let decl = ReadDecl {
        name,
        label,
        shape: shape_of(parts),
        filters,
        fields: fields.leak(),
        route: MODULE_READ,
        permission: right,
    };
    view::register_read(owner, decl)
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

const MODULE_READ: &str = "GET /v1/reads/{name}";
