//! The single list of modules compiled into the binary.

use ground_core::module::Module;

pub fn all() -> Vec<Box<dyn Module>> {
    #[allow(unused_mut)]
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(ground_module_faq::Faq)];
    #[cfg(feature = "leads")]
    modules.push(Box::new(ground_module_leads::Leads));
    modules
}

/// Whether this build can accept leads (personal data) from visitors.
pub const ACCEPTS_LEADS: bool = cfg!(feature = "leads");
