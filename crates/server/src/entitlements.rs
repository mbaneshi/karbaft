//! Buying a module or a plan of the site itself, granting and expiring one.

use karb_core::{command::Commands, entitlement, module::ModuleRegistry};
use std::sync::Arc;

pub(crate) fn register_commands(
    commands: &mut Commands,
    modules: &ModuleRegistry,
    gate: Arc<entitlement::Gate>,
) {
    commands.register(entitlement::Purchase {
        registry: modules.clone(),
        gate: gate.clone(),
    });
    commands.register(entitlement::Grant {
        registry: modules.clone(),
        gate: gate.clone(),
    });
    commands.register(entitlement::Expire {
        registry: modules.clone(),
        gate,
    });
}
