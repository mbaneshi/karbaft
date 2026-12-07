//! The single list of modules compiled into the binary.

use ground_core::module::Module;

pub fn all() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(ground_module_faq::Faq),
        Box::new(ground_module_leads::Leads),
    ]
}
