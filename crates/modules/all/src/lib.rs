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
    #[cfg(feature = "shop")]
    modules.push(Box::new(karb_module_shop::Shop));
    #[cfg(feature = "licenses")]
    modules.push(Box::new(karb_module_licenses::Licenses));
    #[cfg(feature = "journeys")]
    modules.push(Box::new(karb_module_journeys::Journeys));
    #[cfg(feature = "cad")]
    modules.push(Box::new(karb_module_cad::Cad));
    #[cfg(feature = "redirects")]
    modules.push(Box::new(karb_module_redirects::Redirects));
    modules
}

/// What an old address gets (NC-14): `None` in a build without the
/// `redirects` module, so the site answers 404 as before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OldAddress {
    /// 301 to this (percent-encoded) address on the site.
    Moved(String),
    /// 410: removed on purpose.
    Gone,
}

pub async fn old_address(
    pool: &karb_core::sdk::sqlx::SqlitePool,
    path: &str,
) -> Option<OldAddress> {
    #[cfg(feature = "redirects")]
    {
        use karb_module_redirects::Outcome;
        karb_module_redirects::lookup(pool, path)
            .await
            .map(|o| match o {
                Outcome::Moved(to) => OldAddress::Moved(to),
                Outcome::Gone => OldAddress::Gone,
            })
    }
    #[cfg(not(feature = "redirects"))]
    {
        let _ = (pool, path);
        None
    }
}

/// The service id a booking slot token names; `None` for a malformed token
/// or in a build without the appointments module.
pub fn booking_token_service(token: &str) -> Option<String> {
    #[cfg(feature = "appointments")]
    {
        karb_module_appointments::browse::parse_token(token).map(|(service, _, _)| service)
    }
    #[cfg(not(feature = "appointments"))]
    {
        let _ = token;
        None
    }
}

/// Whether this build can accept leads (personal data) from visitors.
pub const ACCEPTS_LEADS: bool = cfg!(feature = "leads");
