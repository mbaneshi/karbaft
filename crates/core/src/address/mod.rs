use crate::asked::Asked;
use crate::auth::{Actor, ActorKind};
use crate::capability::files::Files;
use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use crate::inbox_item::Waits;
use crate::limits::{Limits, Refused, Used, opaque};
use crate::module_db::{Db, Hand, Read, Tx};
use crate::public_page::PublicPage;
use crate::text::Lang;
use anyhow::anyhow;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use sqlx::SqlitePool;
use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;

mod answer;
mod key;
mod page;
mod takes;
mod who;
pub use answer::{Answer, Refuse, page_status, picture_type, text_type};
pub use key::KeyHolder;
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
    /// For [`Who::Key`]: whose key `token` is. `None` for any key that does
    /// not work, whatever the reason.
    async fn key(
        &self,
        _db: &Db,
        _now: DateTime<Utc>,
        _token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        Ok(None)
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
    /// Whether the page is a step of something its visitor has begun, as one
    /// whose form runs a command is. It stays open while its module is off,
    /// does not wait for the owner to fill the module, and is no visit.
    fn begun(&self) -> bool {
        self.runs().is_some()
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
    pub begun: bool,
    writes_on_get: &'static [&'static str],
    address: Arc<dyn Address>,
    /// Its module's record types, for [`Request::read`].
    pub(crate) own: Hand,
    /// Its module's data, for [`Declared::key`].
    pub(crate) db: Option<Db>,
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
            begun: address.begun(),
            writes_on_get: address.writes_on_get(),
            address,
            own: Hand::default(),
            db: None,
            limits: Arc::default(),
        }
    }

    /// Whether no page of the owner may be called `word`: this one stands at or
    /// under it. A step of something begun takes only the word it stands on itself:
    /// to the first word of a longer address nobody is led.
    pub(crate) fn takes(&self, word: &str) -> bool {
        self.page.is_some_and(|p| {
            let mut parts = p.path.split('/').skip(1);
            parts.next() == Some(word) && (!self.begun || parts.next().is_none())
        })
    }

    /// The limits its module declared.
    pub(crate) fn limited_by(mut self, limits: Arc<Limits>) -> Declared {
        self.limits = limits;
        self
    }

    /// What a page may be; checked at the start.
    pub(crate) fn page_stands(&self) -> Result<(), &'static str> {
        let stands = self.page.is_none_or(|p| {
            // A step of something begun may be a visitor's with a right.
            let step = self.begun && self.private && matches!(self.who, Who::Visitor(_));
            p.path == self.path && (self.who == Who::Anyone || self.runs.is_some() || step)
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

    /// Whose key `token` is, as the module says it at `now`.
    pub async fn key(
        &self,
        now: DateTime<Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        let db = self
            .db
            .as_ref()
            .ok_or_else(|| anyhow!("no module's data here"))?;
        self.address.key(db, now, token).await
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
        // Nobody signed in at a `MaybeMember` address runs nothing, as for
        // anyone.
        let nobody = matches!(self.who, Who::MaybeMember(_)) && ctx.actor.customer().is_none();
        let runs = !matches!(self.who, Who::Anyone | Who::Key | Who::Machine) && !nobody;
        Request {
            params: BTreeMap::new(),
            query: BTreeMap::new(),
            head: false,
            user_agent: user_agent.to_owned(),
            forms_closed: false,
            ctx,
            commands,
            writes: runs.then_some(self.writes_on_get),
            notes: (self.db.clone()).filter(|_| {
                matches!(self.who, Who::Key | Who::Machine) && self.method != Method::Get
            }),
            pictures: self.db.as_ref().and_then(Db::pictures),
            house: None,
            holder: None,
            version: "",
            method: self.method,
            takes: self.takes,
            body: Vec::new(),
            broken: false,
            headers: Vec::new(),
            reads,
            own: self.own.clone(),
            limits: self.limits.clone(),
            caller: String::new(),
            counted: false,
            off: false,
            lang: None,
            inbox: None,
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
    /// What [`Request::write`] writes with.
    notes: Option<Db>,
    /// For [`Request::picture`], which only reads.
    pictures: Option<Files>,
    method: Method,
    takes: Takes,
    body: Vec<u8>,
    broken: bool,
    headers: Vec<(String, String)>,
    reads: SqlitePool,
    own: Hand,
    limits: Arc<Limits>,
    caller: String,
    lang: Option<Lang>,
    off: bool,
    /// Its use of the limits is counted already.
    counted: bool,
    inbox: Option<Arc<dyn Waits>>,
    /// What [`Request::agent`] works with; kept without its type, so that
    /// addresses do not reach back to the door built on them.
    house: Option<Arc<dyn Any + Send + Sync>>,
    holder: Option<KeyHolder>,
    version: &'static str,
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

    /// The server hands over the inbox, for [`Read::inbox`].
    pub fn holds_inbox(&mut self, inbox: Arc<dyn Waits>) {
        self.inbox = Some(inbox);
    }

    /// The server says where the call came from; only a hash of it is kept.
    pub fn called_from(&mut self, address: &str) {
        self.caller = opaque(address);
    }

    /// The server says that this call only shows again what a call before it,
    /// counted then, was told: no limit is asked a second time.
    pub fn counted_before(&mut self) {
        self.counted = true;
    }

    /// One use of each `(limit, key)`, all or none. Refused, it is
    /// [`Refuse::Full`] with the longest of the waits.
    pub fn limit(&self, asks: &[(&str, &str)]) -> Result<Used, Refuse> {
        let asks = if self.counted { &[] } else { asks };
        let taken = self.limits.take(asks, self.ctx.clock.now());
        taken.map_err(|no| match no {
            Refused::Full(wait) => Refuse::Full(wait),
            Refused::Unknown(name) => Refuse::Failed(format!("no limit is declared as {name}")),
            Refused::NoKey(name) => Refuse::Failed(format!("the limit {name} got an empty key")),
        })
    }

    /// The server hands over what the site is, and whose key this is.
    pub fn served(
        &mut self,
        version: &'static str,
        house: Arc<dyn Any + Send + Sync>,
        holder: Option<KeyHolder>,
    ) {
        (self.version, self.house, self.holder) = (version, Some(house), holder);
    }

    /// The pool this call reads from.
    pub(crate) fn readers(&self) -> &SqlitePool {
        &self.reads
    }

    pub(crate) fn parts(&self) -> Parts<'_> {
        (self.house.as_deref(), &self.ctx, self.holder.as_ref())
    }

    /// The host's facts.
    pub fn site(&self) -> Host {
        Host {
            version: self.version,
        }
    }

    pub fn param(&self, name: &str) -> &str {
        self.params.get(name).map_or("", String::as_str)
    }

    /// The signed-in customer's id, on a [`Who::Member`] or
    /// [`Who::MaybeMember`] address; `None` on every other. An opaque id: no name, no phone. It comes from the
    /// customer's session, never from what the caller sent.
    pub fn member(&self) -> Option<&str> {
        self.ctx.actor.customer()
    }

    /// The member of staff who calls, or the one behind the key, as a command
    /// run by this request names them in its ctx. An error for a visitor and a
    /// customer. Under a [`Who::Key`] address its callers are named in a test.
    pub fn person(&self) -> Result<&Actor, Refuse> {
        person(&self.ctx.actor)
    }

    /// Whether the browser says that it holds the picture of `tag`.
    pub fn holds(&self, tag: &str) -> bool {
        let held = self.header("if-none-match").unwrap_or_default();
        let ours = format!("\"{tag}\"");
        held.split(',').any(|t| t.trim() == ours)
    }

    /// The bytes of a picture the site shows to anyone, as
    /// [`Files::picture`](crate::capability::files::Files::picture).
    pub async fn picture(&self, id: &str, max: u64) -> Result<Vec<u8>, Refuse> {
        let Some(files) = &self.pictures else {
            return Err(Refuse::Failed("no files here".to_owned()));
        };
        let said = files.picture(id, max).await;
        said.map_err(|e| Refuse::Said {
            status: e.status,
            code: e.code,
            text: e.text,
        })
    }

    /// The second language it was asked for in; `None` is the site's own, which
    /// [`Site::lang`](crate::site_facts::Site) names.
    pub fn lang(&self) -> Option<Lang> {
        self.lang
    }

    /// The server says which.
    pub fn asked_in(&mut self, lang: Lang) {
        self.lang = Some(lang);
    }

    /// Whether the module is switched off: a page of something begun
    /// ([`Address::begun`]) is asked then too.
    pub fn switched_off(&self) -> bool {
        self.off
    }

    /// The server says that it is.
    pub fn while_off(&mut self) {
        self.off = true;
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
        read.inbox.clone_from(&self.inbox);
        read.sees = crate::module_db::sees(&self.ctx);
        Ok(read)
    }

    /// A write of an address for a key or a machine that is not a GET: the
    /// module's own unlogged tables, and nothing else is kept. Recorded as `operation`.
    pub async fn write(&self, operation: &str) -> Result<Tx, CommandError> {
        let Some(db) = &self.notes else {
            let reason = format!("{operation}: this address writes by commands");
            return Err(CommandError::Forbidden { reason });
        };
        db.write(operation).await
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

impl Asked for Request {
    fn asked(&self) -> &Ctx {
        &self.ctx
    }
}

/// The house, who acts, and whose key it is.
pub(crate) type Parts<'a> = (
    Option<&'a (dyn Any + Send + Sync)>,
    &'a Ctx,
    Option<&'a KeyHolder>,
);

/// What an address is told of the program that serves it.
pub struct Host {
    /// The build's version.
    pub version: &'static str,
}

/// Agents that only fetch a link to preview it; not `curl`, a person's test.
const PREVIEW_AGENTS: &str =
    "bot whatsapp facebookexternalhit telegrambot bale preview crawler spider slack";

/// A person of the staff, or an agent user acting as one. A customer is a kind
/// of visitor, so is refused with them.
fn person(actor: &Actor) -> Result<&Actor, Refuse> {
    match actor.kind {
        ActorKind::Human | ActorKind::Agent => Ok(actor),
        ActorKind::Visitor | ActorKind::System => {
            let reason = "nobody of the staff is calling".to_owned();
            Err(CommandError::Forbidden { reason }.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Actor, ActorKind, person};

    #[test]
    fn only_staff_are_a_person() {
        let of = |sub: &str, kind| Actor {
            sub: sub.to_owned(),
            kind,
            ..Actor::system()
        };
        for kind in [ActorKind::Human, ActorKind::Agent] {
            let actor = of("u1", kind);
            assert_eq!(person(&actor).ok(), Some(&actor));
        }
        assert!(person(&Actor::visitor(Vec::new())).is_err());
        let customer = of("end_user:c1", ActorKind::Visitor);
        assert!(customer.customer().is_some());
        assert!(person(&customer).is_err());
        assert!(person(&Actor::system()).is_err());
    }
}
