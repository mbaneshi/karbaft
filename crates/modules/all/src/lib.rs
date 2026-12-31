//! The single list of modules compiled into the binary.

use karb_core::module::{Module, ModuleRegistry};
use karb_core::sdk::{CommandError, Read};

/// The base block catalogue, installed before any module registers its blocks.
pub fn install_catalogue() {
    karb_module_blocks::install()
}

/// The name the modules' shipped texts put where they say `{brand}`. The
/// server calls it once, before the modules are built.
pub fn install_brand_name(name: &str) {
    karb_module_crm::first_contact::install_brand_name(name)
}

pub fn all() -> Vec<Box<dyn Module>> {
    install_catalogue();
    #[allow(unused_mut)]
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(karb_module_faq::Faq)];
    #[cfg(feature = "leads")]
    modules.push(Box::new(karb_module_leads::Leads));
    modules.push(Box::new(karb_module_crm::Crm));
    modules.push(Box::new(karb_module_fleet::Fleet));
    // A site we run for a business makes it a client for a service notice.
    // Fleet reads its own record; the CRM is only handed the ids.
    let _ = karb_module_crm::notice::OTHER_CLIENTS.set(karb_module_fleet::client_businesses);
    modules.push(Box::new(karb_module_knowledge::Knowledge));
    #[cfg(feature = "appointments")]
    modules.push(Box::new(karb_module_appointments::Appointments));
    #[cfg(feature = "shop")]
    modules.push(Box::new(karb_module_shop::Shop));
    #[cfg(feature = "licenses")]
    modules.push(Box::new(karb_module_licenses::Licenses));
    #[cfg(feature = "journeys")]
    modules.push(Box::new(karb_module_journeys::Journeys));
    #[cfg(feature = "studio")]
    modules.push(Box::new(karb_module_studio::Studio));
    #[cfg(feature = "cad")]
    modules.push(Box::new(karb_module_cad::Cad));
    #[cfg(feature = "content")]
    modules.push(Box::new(karb_module_content::Content));
    #[cfg(feature = "charges")]
    modules.push(Box::new(karb_module_charges::Charges));
    #[cfg(feature = "channels")]
    modules.push(Box::new(karb_module_channels::Channels));
    #[cfg(feature = "seo")]
    modules.push(Box::new(karb_module_seo::Seo));
    #[cfg(feature = "redirects")]
    modules.push(Box::new(karb_module_redirects::Redirects));
    #[cfg(feature = "aliases")]
    modules.push(Box::new(karb_module_aliases::Aliases));
    #[cfg(feature = "work")]
    modules.push(Box::new(karb_module_work::Work));
    #[cfg(feature = "mcp")]
    modules.push(Box::new(karb_module_mcp::Mcp));
    modules
}

/// An active MCP access key (#459): which one, whose, what its person
/// called it, and the record types it is limited to (`None` for no limit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpKey {
    pub key_id: String,
    pub user_id: String,
    pub label: String,
    pub types: Option<Vec<String>>,
    /// Whether its maker chose to show it unpublished records.
    pub unpublished: bool,
    /// The commands a key for programs may call; empty for an assistant key.
    pub api: Vec<String>,
}

#[cfg(feature = "mcp")]
pub use karb_module_mcp::{
    API_VERSION as MCP_API_VERSION, Grantable, api_also as MCP_API_ALSO, surface as mcp_surface,
};

/// The key behind an MCP access key's text. `None` for an unknown, expired
/// or revoked key, and always in a build without the `mcp` module.
pub async fn mcp_key_user(
    now: chrono::DateTime<chrono::Utc>,
    token: &str,
    read: impl Future<Output = Result<Read, CommandError>> + Send,
) -> karb_core::sdk::anyhow::Result<Option<McpKey>> {
    #[cfg(feature = "mcp")]
    {
        Ok(karb_module_mcp::resolve(now, token, read)
            .await?
            .map(|k| McpKey {
                key_id: k.key_id,
                user_id: k.user_id,
                label: k.label,
                types: k.types,
                unpublished: k.unpublished,
                api: k.api,
            }))
    }
    #[cfg(not(feature = "mcp"))]
    {
        drop(read);
        let _ = (now, token);
        Ok(None)
    }
}

/// What an alias serves: a page or a post by slug. `None` in a build without
/// the `aliases` module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AliasTarget {
    Page(String),
    Post(String),
}

pub async fn alias_target(
    modules: &ModuleRegistry,
    pool: &karb_core::sdk::sqlx::SqlitePool,
    path: &str,
) -> Option<AliasTarget> {
    #[cfg(feature = "aliases")]
    {
        use karb_module_aliases::Kind;
        if !modules.is_enabled("aliases") {
            return None;
        }
        let read = modules.read("aliases", pool).await;
        karb_module_aliases::lookup(read, path)
            .await
            .map(|t| match t.kind {
                Kind::Page => AliasTarget::Page(t.slug),
                Kind::Post => AliasTarget::Post(t.slug),
            })
    }
    #[cfg(not(feature = "aliases"))]
    {
        let _ = (modules, pool, path);
        None
    }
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
    modules: &ModuleRegistry,
    pool: &karb_core::sdk::sqlx::SqlitePool,
    path: &str,
) -> Option<OldAddress> {
    #[cfg(feature = "redirects")]
    {
        use karb_module_redirects::Outcome;
        if !modules.is_enabled("redirects") {
            return None;
        }
        let read = modules.read("redirects", pool).await;
        karb_module_redirects::lookup(read, path)
            .await
            .map(|o| match o {
                Outcome::Moved(to) => OldAddress::Moved(to),
                Outcome::Gone => OldAddress::Gone,
            })
    }
    #[cfg(not(feature = "redirects"))]
    {
        let _ = (modules, pool, path);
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

/// What the site's chrome says of the store: whether a product is on sale
/// (the menu then leads to it) and whether orders are taken (every page then
/// carries the cart). Both false in a build without the `shop` module, while
/// it is switched off, and when the reading fails.
pub async fn store_front(
    modules: &ModuleRegistry,
    pool: &karb_core::sdk::sqlx::SqlitePool,
) -> (bool, bool) {
    #[cfg(feature = "shop")]
    {
        if !modules.is_enabled("shop") {
            return (false, false);
        }
        karb_module_shop::front(pool).await.unwrap_or_default()
    }
    #[cfg(not(feature = "shop"))]
    {
        let _ = (modules, pool);
        (false, false)
    }
}

/// Whether this build can accept leads (personal data) from visitors.
pub const ACCEPTS_LEADS: bool = cfg!(feature = "leads");

/// Whether the owner's SEO applies to pages now: the `seo` module is in this
/// build and switched on. Asked before a page's body is read, so a site
/// without it pays nothing.
pub fn seo_on(modules: &ModuleRegistry) -> bool {
    #[cfg(feature = "seo")]
    {
        modules.is_enabled("seo")
    }
    #[cfg(not(feature = "seo"))]
    {
        let _ = modules;
        false
    }
}

/// The page's HTML with the owner's SEO applied (NC-15): unchanged in a
/// build without the `seo` module. `post` is a blog post's published and
/// modified dates.
pub async fn seo_inject(
    modules: &ModuleRegistry,
    pool: &karb_core::sdk::sqlx::SqlitePool,
    origin: &str,
    path: &str,
    post: Option<(String, String)>,
    html: String,
) -> String {
    #[cfg(feature = "seo")]
    {
        let req = karb_module_seo::Request { origin, path, post };
        karb_module_seo::inject(modules.read("seo", pool).await, &req, html).await
    }
    #[cfg(not(feature = "seo"))]
    {
        let _ = (modules, pool, origin, path, post);
        html
    }
}

/// Addresses the owner marked `noindex` (they leave the sitemap); empty in a
/// build without the `seo` module and while it is switched off.
pub async fn seo_noindex(
    modules: &ModuleRegistry,
    pool: &karb_core::sdk::sqlx::SqlitePool,
) -> Vec<String> {
    #[cfg(feature = "seo")]
    {
        if !modules.is_enabled("seo") {
            return Vec::new();
        }
        karb_module_seo::noindex_keys(modules.read("seo", pool).await).await
    }
    #[cfg(not(feature = "seo"))]
    {
        let _ = (modules, pool);
        Vec::new()
    }
}

/// Whether the address `path` is one the owner marked `noindex`, among the
/// `keys` of [`seo_noindex`]; never in a build without the `seo` module.
pub fn seo_hidden(keys: &[String], path: &str) -> bool {
    #[cfg(feature = "seo")]
    {
        karb_module_seo::is_hidden(keys, path)
    }
    #[cfg(not(feature = "seo"))]
    {
        let _ = (keys, path);
        false
    }
}
