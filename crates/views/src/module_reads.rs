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
) -> anyhow::Result<()> {
    let fields: Vec<&'static str> = fields.into_iter().map(|f| &*f.leak()).collect();
    let decl = ReadDecl {
        name,
        label,
        shape: Shape::Scalar,
        filters,
        fields: fields.leak(),
        route: MODULE_READ,
        permission: right,
    };
    view::register_read(owner, decl)
}

const MODULE_READ: &str = "GET /v1/reads/{name}";
