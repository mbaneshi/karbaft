//! Public pages a module serves (ADR 0026): the declaration the server mounts.
//! A loader reads through a read-only [`Read`]; a page view writes nothing.

use crate::command::CommandError;
use crate::ctx::Ctx;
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

pub type PageFuture<'a, T = Value> =
    Pin<Box<dyn Future<Output = Result<T, PageError>> + Send + 'a>>;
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

/// What `public_page` takes: a page anyone reads, or an address a signed-in
/// person or a visitor asks and the module's own code answers. The server
/// makes every check before that code runs.
#[derive(Clone, Copy)]
pub enum Address {
    Page(PublicPage),
    /// `/v1<path>`, a person holding `permission`; with `form`, a form sent
    /// from this site too. Never stored or indexed.
    Person {
        path: &'static str,
        permission: &'static str,
        form: bool,
        headers: &'static [&'static str],
        template: &'static str,
        away: Option<AwayFrom>,
        answer: Answering,
    },
    /// `/<path>`, anyone, GET only: a visitor's form goes the one path that has
    /// limits. The path takes a parameter. Never stored or indexed.
    Visitor {
        path: &'static str,
        headers: &'static [&'static str],
        template: &'static str,
        away: Option<AwayFrom>,
        answer: Answering,
    },
}

impl From<PublicPage> for Address {
    fn from(page: PublicPage) -> Address {
        Address::Page(page)
    }
}

/// The request that reached an address: all the module's code is given of it.
pub struct AddressRequest {
    /// Who asks, and the clock.
    pub ctx: Ctx,
    pub params: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
    /// The fields of a sent form; empty for a GET.
    pub form: Vec<(String, String)>,
    /// Only the headers the address declared.
    pub headers: BTreeMap<&'static str, String>,
    /// False when nothing of this visit may be kept: `HEAD`, a preview
    /// fetcher, or a site that keeps nothing of its visitors.
    pub note_visit: bool,
}

/// What the module's code gives back.
pub enum Answer {
    /// The address's template in the site's frame, with this as `data`.
    Page(Value),
    /// The same, after a form that was refused.
    Refused {
        data: Value,
        errors: BTreeMap<String, String>,
    },
    /// 303 to an address on this site.
    See(String),
    /// 302 to the `https://` address the server reads from the stored record
    /// this key finds. The address declares `away`; the code gives only the key.
    Away(String),
    /// The server runs this command of the module, then answers with `then`.
    /// A visitor's command must say `VISITOR`; a person's runs only for a sent
    /// form, never for a link they followed.
    Run {
        command: &'static str,
        input: Value,
        then: Box<Answer>,
    },
    Json(Value),
    File {
        content_type: &'static str,
        bytes: Vec<u8>,
    },
}

/// The module's code behind an address. It reads only; a write is [`Answer::Run`].
pub type Answering = for<'a> fn(&'a mut Read, AddressRequest) -> PageFuture<'a, Answer>;

/// Where an address's [`Answer::Away`] may lead: the module's record type,
/// the field that finds one record, and the field that holds its address.
pub type AwayFrom = (&'static str, &'static str, &'static str);
