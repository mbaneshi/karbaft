//! Public pages a module serves (ADR 0026): the declaration the server mounts.
//! A loader reads through a read-only [`Read`]; a page view writes nothing.

use crate::command::CommandError;
use crate::module_db::Read;
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin};

/// Slugs are `^[a-z0-9-]{1,60}$`: page and module addresses follow it.
pub(crate) fn slug_ok(slug: &str) -> bool {
    (1..=60).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Slugs the public router owns: no page and no module address may take one.
pub(crate) const RESERVED: [&str; 10] = [
    "admin", "v1", "static", "blog", "f", "healthz", "plans", "ar", "en", "fa",
];

/// What a loader gets: the address parameters and the query string.
#[derive(Debug, Clone, Default)]
pub struct PageInput {
    pub params: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
}

/// `NotFound` shows the site's not-found page; `Failed` a server error.
#[derive(Debug)]
pub enum PageError {
    NotFound,
    Failed(anyhow::Error),
}

impl From<CommandError> for PageError {
    fn from(e: CommandError) -> PageError {
        match e {
            CommandError::NotFound(_) | CommandError::EntityNotFound => PageError::NotFound,
            e => PageError::Failed(e.into()),
        }
    }
}

pub type PageFuture<'a> = Pin<Box<dyn Future<Output = Result<Value, PageError>> + Send + 'a>>;
pub type SitemapFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<SitemapEntry>, PageError>> + Send + 'a>>;
pub type Loader = for<'a> fn(&'a mut Read, PageInput) -> PageFuture<'a>;
pub type Sitemap = for<'a> fn(&'a mut Read) -> SitemapFuture<'a>;

/// One address in the sitemap; `lastmod` is a stored timestamp.
#[derive(Debug, Clone)]
pub struct SitemapEntry {
    pub path: String,
    pub lastmod: String,
}

/// `path`'s first segment is the module's public prefix; `template` is
/// rendered with the loader's output as `data`; a POST to the same address
/// runs `<intake>.intake` when `intake` is set.
#[derive(Clone, Copy)]
pub struct PublicPage {
    pub path: &'static str,
    pub load: Loader,
    pub template: &'static str,
    pub intake: Option<&'static str>,
}

/// What `public_page` takes: a page anyone reads, or an address the server
/// answers by running one of the module's own commands.
#[derive(Clone, Copy)]
pub enum Address {
    Page(PublicPage),
    /// `/v1<path>` for a signed-in person: `command` runs as them with the
    /// address parameters, `template` draws its output. Never stored, never
    /// indexed, no referrer.
    Person {
        path: &'static str,
        command: &'static str,
        template: &'static str,
    },
    /// A link given to somebody: `command` runs as a visitor with the address
    /// parameters and `record`, and the answer sends them to its output's
    /// `to`. `record` is false for `HEAD`, a preview fetcher and a site that
    /// keeps nothing of its visitors. Running it again must do no harm.
    Link {
        path: &'static str,
        command: &'static str,
        to: &'static str,
    },
}

impl From<PublicPage> for Address {
    fn from(page: PublicPage) -> Address {
        Address::Page(page)
    }
}
