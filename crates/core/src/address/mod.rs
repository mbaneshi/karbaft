use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use crate::limits::{Limits, Refused, Used, opaque};
use crate::module_db::{Hand, Read};
use crate::public_page::PublicPage;
use async_trait::async_trait;
use serde_json::{Map, Value};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::sync::Arc;

mod answer;
mod page;
mod takes;
mod who;
pub use answer::{Answer, Refuse, page_status, text_type};
pub use takes::{Method, Takes};
pub use who::Who;

/// One address a module answers: its path, who may call it, and what it does.
#[async_trait]
pub trait Address: Send + Sync + 'static {
    /// As the router takes it; under `/v1/` a refusal is JSON.
    fn path(&self) -> &'static str;
    fn who(&self) -> Who;
    fn method(&self) -> Method {
        Method::Get
    }
    fn takes(&self) -> Takes {
        Takes::Nothing
    }
    /// Never stored, indexed or named to another site, refusals too.
    fn private(&self) -> bool {
        false
    }
    /// The commands that may write although this is a GET.
    fn writes_on_get(&self) -> &'static [&'static str] {
        &[]
    }
    /// May send the caller to another site.
    fn leaves_site(&self) -> bool {
        false
    }
    /// A page of the public site, for [`Who::Anyone`]: the server draws it in
    /// the site's frame, under each language too, and takes the form it names.
    fn page(&self) -> Option<&PublicPage> {
        None
    }
    /// The command the page's own form runs, in place of an intake; such a
    /// page is for [`Who::Visitor`]. A send is taken only where the page
    /// itself answers 200, asked first and as the same visitor. The command
    /// gets what was sent, with the address's own parameters written over it
    /// and then [`Address::fill`]. Done, it is a 303 to [`Address::then`];
    /// left as it is, that leads back here and the page's own template draws
    /// what the command gave, `sent` true, without asking the page again.
    /// Refused, the page comes back with the errors and what was typed.
    fn runs(&self) -> Option<&'static str> {
        None
    }
    /// Before the intake of the page's form: writes into what was sent,
    /// intake fields only. `path` is the page's address, without a language
    /// before it; `key` is made from all that was sent, so the same words
    /// sent again give the same key. They are answered like the first time
    /// only when the record keeps the key in a field named `token`.
    fn fill(&self, _sent: &mut Map<String, Value>, _path: &str, _key: &str) {}
    /// Where a stored send leads: a path of this site, as `path` is, without
    /// a language before it. No word a person typed goes into it.
    fn then(&self, _sent: &Map<String, Value>, path: &str) -> String {
        format!("{path}?sent=1")
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}

/// What an address said at the start, kept. Not a name of the sdk.
#[derive(Clone)]
pub struct Declared {
    pub path: &'static str,
    pub who: Who,
    pub method: Method,
    pub takes: Takes,
    pub private: bool,
    pub leaves_site: bool,
    pub page: Option<PublicPage>,
    pub runs: Option<&'static str>,
    writes_on_get: &'static [&'static str],
    address: Arc<dyn Address>,
    /// Its module's record types, for [`Request::read`].
    pub(crate) own: Hand,
    limits: Arc<Limits>,
}

impl Declared {
    pub fn of(address: Arc<dyn Address>) -> Declared {
        Declared {
            path: address.path(),
            who: address.who(),
            method: address.method(),
            takes: address.takes(),
            private: address.private(),
            leaves_site: address.leaves_site(),
            page: address.page().copied(),
            runs: address.runs(),
            writes_on_get: address.writes_on_get(),
            address,
            own: Hand::default(),
            limits: Arc::default(),
        }
    }

    /// The limits its module declared.
    pub(crate) fn limited_by(mut self, limits: Arc<Limits>) -> Declared {
        self.limits = limits;
        self
    }

    /// What a page may be; checked at the start.
    pub(crate) fn page_stands(&self) -> Result<(), &'static str> {
        let stands = self.page.is_none_or(|p| {
            p.path == self.path && (self.who == Who::Anyone || self.runs.is_some())
        });
        if !stands {
            return Err("a page is for anyone and stands at its address");
        }
        let bare = self.page.is_some_and(|p| p.intake.is_none());
        let right = matches!(self.who, Who::Visitor(_));
        if self.runs.is_some() && !(bare && right && self.private) {
            return Err(
                "a page that runs a command has no intake, is private and is for a visitor with a right",
            );
        }
        Ok(())
    }

    pub fn limits(&self) -> &Arc<Limits> {
        &self.limits
    }

    pub fn fill(&self, sent: &mut Map<String, Value>, path: &str, key: &str) {
        self.address.fill(sent, path, key);
    }

    pub fn then(&self, sent: &Map<String, Value>, path: &str) -> String {
        self.address.then(sent, path)
    }

    pub fn writes_on_get(&self) -> &'static [&'static str] {
        self.writes_on_get
    }

    pub async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        self.address.answer(req).await
    }

    /// The request for one call. What it may write is this address's own;
    /// `reads` is a pool that cannot write.
    pub fn request(
        &self,
        ctx: Ctx,
        commands: Arc<Commands>,
        reads: SqlitePool,
        user_agent: &str,
    ) -> Request {
        Request {
            params: BTreeMap::new(),
            query: BTreeMap::new(),
            head: false,
            user_agent: user_agent.to_owned(),
            forms_closed: false,
            ctx,
            commands,
            writes: (self.who != Who::Anyone).then_some(self.writes_on_get),
            method: self.method,
            takes: self.takes,
            body: Vec::new(),
            reads,
            own: self.own.clone(),
            limits: self.limits.clone(),
            caller: String::new(),
        }
    }
}

/// What a caller asked, with the caller already known; commands run through it
/// as that caller, and a GET writes only what its address names.
/// ```compile_fail
/// fn around(req: karb_core::address::Request) {
///     let _ = (&req.commands, &req.ctx);
/// }
/// ```
pub struct Request {
    pub params: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
    /// A HEAD: answered like a GET, noted like nothing.
    pub head: bool,
    user_agent: String,
    ctx: Ctx,
    commands: Arc<Commands>,
    /// `None` runs no command.
    writes: Option<&'static [&'static str]>,
    method: Method,
    takes: Takes,
    body: Vec<u8>,
    reads: SqlitePool,
    own: Hand,
    limits: Arc<Limits>,
    caller: String,
    /// This site's forms note nothing (a public sample). Not filled for a
    /// public page: its view writes nothing and its send is closed on its
    /// own path.
    pub forms_closed: bool,
}

impl Request {
    /// Who is calling, as a key that names no address. It changes at every start:
    /// a module never stores it.
    pub fn caller(&self) -> &str {
        &self.caller
    }

    /// The server says where the call came from; only a hash of it is kept.
    pub fn called_from(&mut self, address: &str) {
        self.caller = opaque(address);
    }

    /// One use of each `(limit, key)`, all or none. Refused, it is
    /// [`Refuse::Full`] with the longest of the waits.
    pub fn limit(&self, asks: &[(&str, &str)]) -> Result<Used, Refuse> {
        let taken = self.limits.take(asks, self.ctx.clock.now());
        taken.map_err(|no| match no {
            Refused::Full(wait) => Refuse::Full(wait),
            Refused::Unknown(name) => Refuse::Failed(format!("no limit is declared as {name}")),
            Refused::NoKey(name) => Refuse::Failed(format!("the limit {name} got an empty key")),
        })
    }

    pub fn param(&self, name: &str) -> &str {
        self.params.get(name).map_or("", String::as_str)
    }

    /// The signed-in customer's id, on a [`Who::Member`] address; `None` on
    /// every other. An opaque id: no name, no phone. It comes from the
    /// customer's session, never from what the caller sent.
    pub fn member(&self) -> Option<&str> {
        self.ctx.actor.customer()
    }

    /// The time of the call.
    pub fn now(&self) -> chrono::DateTime<chrono::Utc> {
        self.ctx.clock.now()
    }

    /// Whether the caller only fetches the link to show a preview.
    pub fn link_preview(&self) -> bool {
        Request::is_preview(&self.user_agent)
    }

    /// The same, of an agent no address was asked by.
    pub fn is_preview(user_agent: &str) -> bool {
        let ua = user_agent.to_ascii_lowercase();
        PREVIEW_AGENTS.split(' ').any(|p| ua.contains(p))
    }

    /// A snapshot that cannot write, holding the module's own records.
    pub async fn read(&self) -> Result<Read, CommandError> {
        let mut read = Read::begin(&self.reads).await?;
        read.hand.clone_from(&self.own);
        read.sees = crate::module_db::sees(&self.ctx);
        Ok(read)
    }

    /// Runs a command as the caller. A GET writes nothing: only a command that
    /// reads, or one the address names in `writes_on_get`.
    pub async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        let Some(writes) = self.writes else {
            let reason = format!("{name} is not run: this address is for anyone");
            return Err(CommandError::Forbidden { reason });
        };
        let reads = self.commands.authorize(&self.ctx, name)?.reads();
        if !reads && self.method == Method::Get && !writes.contains(&name) {
            let reason = format!("{name} writes, and this address is a GET");
            return Err(CommandError::Forbidden { reason });
        }
        self.commands.run(&self.ctx, name, input).await
    }
}

/// Agents that only fetch a link to preview it; not `curl`, a person's test.
const PREVIEW_AGENTS: &str =
    "bot whatsapp facebookexternalhit telegrambot bale preview crawler spider slack";
