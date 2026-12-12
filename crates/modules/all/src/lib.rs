//! The single list of modules compiled into the binary.

use karb_core::module::Module;

pub fn all() -> Vec<Box<dyn Module>> {
    #[allow(unused_mut)]
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(karb_module_faq::Faq)];
    #[cfg(feature = "leads")]
    modules.push(Box::new(karb_module_leads::Leads));
    modules.push(Box::new(karb_module_crm::Crm));
    modules.push(Box::new(karb_module_fleet::Fleet));
    modules.push(Box::new(karb_module_knowledge::Knowledge));
    #[cfg(feature = "appointments")]
    modules.push(Box::new(karb_module_appointments::Appointments));
    modules
}

/// Whether this build can accept leads (personal data) from visitors.
pub const ACCEPTS_LEADS: bool = cfg!(feature = "leads");
