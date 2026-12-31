//! Actions: `karb_tree::action`, and the boot check that reads the kernel's records.

use crate::entity::EntityDef;
pub use karb_tree::action::*;

/// Boot: a module page's `intake` names an intake record of the same module.
pub(crate) fn check_page_intake(
    module: &str,
    path: &str,
    intake: Option<&str>,
    own: &[EntityDef],
) -> anyhow::Result<()> {
    let is = |t: &str| own.iter().any(|d| d.type_ == t && d.is_intake());
    anyhow::ensure!(
        intake.is_none_or(is),
        "module {module}: page {path}: bad intake {intake:?}"
    );
    Ok(())
}
