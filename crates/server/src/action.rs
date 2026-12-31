//! The one path a visitor's submit takes, for a form block and for a module
//! page: closed unless the enabled modules accept the record, the honeypot,
//! the per-address limit, consent where the block asks for it, the input
//! from the declared paths, `page` and `consent` set by the server, the
//! command run as the anonymous visitor, errors mapped by the one table.
//! Nothing the visitor typed is logged (lead data is personal data).

use crate::app::AppState;
use crate::forms::{closed, rate_limited};
use crate::module_pages::on_this_site;
use crate::public::server_error;
use crate::wording::t;
use axum::response::Response;
use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::address::Declared;
use karb_core::limits::{Limits, Refused, Used};
use karb_core::site::action::{action_of, default_input, intake};
use karb_core::site::{Page, acts_of};
use karb_core::{
    auth::Actor,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    text::Lang,
};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

/// What a visitor's submit runs.
pub(crate) struct VisitorAction {
    /// The intake record; the command is `<target>.intake`.
    pub target: String,
    /// Intake field -> posted field.
    pub input: BTreeMap<String, String>,
    /// Whether the block asks for consent (a form's consent variants).
    pub asks_consent: bool,
    /// Whether `consent` is recorded, ticked or not (a form block).
    pub records_consent: bool,
    /// The value of `page`, when it is sent.
    pub page: Option<String>,
    /// The form's own questions, in the base language; posted as `q0`…`q3`.
    pub questions: Vec<Question>,
    /// A module page's own form: the page, and the path it was posted to. A
    /// buyer's limits apply to such a form.
    pub own: Option<(Declared, String)>,
}

pub(crate) struct Question {
    pub label: String,
    /// Empty: the visitor writes; otherwise they post a choice's position.
    pub options: Vec<String>,
    pub required: bool,
}

/// The longest written answer, in characters (the record's own limit).
const ANSWER_MAX: usize = 200;

fn questions_of(props: &Value) -> Vec<Question> {
    let list = props["questions"].as_array().into_iter().flatten();
    list.take(4)
        .filter_map(|q| {
            let options = q["options"].as_str().filter(|_| q["kind"] == "choice");
            let mut question = Question {
                label: q["label"].as_str()?.to_owned(),
                // The same lines the form offers, in the same order; fewer
                // than two is nothing to choose, so the visitor writes.
                options: options
                    .into_iter()
                    .flat_map(str::lines)
                    .filter(|o| !o.trim().is_empty())
                    .take(8)
                    .map(|o| o.trim().to_owned())
                    .collect(),
                required: q["required"] == true,
            };
            if question.options.len() < 2 {
                question.options.clear();
            }
            Some(question)
        })
        .collect()
}

/// A short mark of the question list as a visitor was shown it: the form sends
/// it back, so no answer is filed under a question that moved or changed.
/// Empty when the form asks nothing of its own.
pub(crate) fn questions_mark(props: &Value) -> String {
    let asked = questions_of(props);
    if asked.is_empty() {
        return String::new();
    }
    let mut bytes = Vec::new();
    for q in &asked {
        for part in std::iter::once(&q.label).chain(&q.options) {
            bytes.extend_from_slice(part.as_bytes());
            bytes.push(0);
        }
        bytes.push(1);
    }
    Sha256::digest(&bytes)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The mark of the form `block_id` on the page as shown.
pub(crate) fn mark_of_block(page: &Page, block_id: &str) -> String {
    let tree = karb_core::site::expand::expanded(page).doc.to_node();
    tree.find(block_id)
        .map(|(_, node)| questions_mark(&node.props))
        .unwrap_or_default()
}

pub(crate) enum Outcome {
    /// The honeypot was filled: answer as if it worked.
    Pretend,
    /// Stored. `next` is the record's own address, for a record that has
    /// one (`Address::then`).
    Created { next: Option<String> },
    /// Field errors and the posted values, both by posted field.
    Fields {
        errors: BTreeMap<String, String>,
        values: BTreeMap<String, String>,
    },
    /// A buyer's send over a bound ([`admit`]): nothing
    /// ran; `values` is what was typed, to be shown again.
    Limited { values: BTreeMap<String, String> },
    /// No turn at the database's write lock in time (`CommandError::Busy`):
    /// nothing was stored; `values` is what was typed, to be shown again with
    /// a sentence and a 503.
    Busy { values: BTreeMap<String, String> },
    /// Already answered: closed, rate limited, a server error.
    Answer(Response),
}

/// The action of the block `block_id` on a published page, found at any
/// depth: `None` (closed) when no block acts there, its own action is not
/// valid, or its record is not an intake record.
pub(crate) fn of_block(page: &Page, block_id: &str) -> Option<VisitorAction> {
    // A form inside a piece posts to its expanded id (UI primitives stage 5c).
    let tree = karb_core::site::expand::expanded(page).doc.to_node();
    let (_, node) = tree.find(block_id)?;
    let acts = acts_of(&node.type_)?;
    let (target, input) = action_of(&node.props, node.on.as_ref(), Some(&acts))?;
    let variant = node.variant.as_deref();
    Some(VisitorAction {
        target,
        input,
        asks_consent: variant.is_some_and(|v| acts.consent_variants.contains(&v)),
        records_consent: true,
        page: Some(page.slug.clone()),
        questions: questions_of(&node.props),
        own: None,
    })
}

/// A module page's request form (ADR 0026): every intake field of the
/// record, and `page` (its address) when the record takes one.
pub(crate) fn of_module_page(target: &str, path: &str) -> Option<VisitorAction> {
    let (_, fields) = intake(target)?;
    Some(VisitorAction {
        target: target.to_owned(),
        input: default_input(target)?,
        asks_consent: false,
        records_consent: false,
        questions: Vec::new(),
        page: fields
            .iter()
            .any(|f| f == "page")
            .then(|| path.trim_start_matches('/').to_owned()),
        own: None,
    })
}

/// The records that say where their sender came from, by name: any other
/// intake says nothing until it is added here (a booking's hold says it in
/// `booking.rs`).
const SAYS_WHERE_FROM: &[&str] = &["lead"];

/// What a buyer sends on a module page: `(type, the field that names what it
/// is about, whether it makes a new order or request)`. These are limited by
/// the limits their module declares instead of the one limit of every other
/// form.
const BUYER: &[(&str, &str, bool)] = &[
    ("shop_order", "items", true),
    ("shop_request", "product", true),
    ("shop_payment_claim", "page", false),
];

/// Made at process start and kept in memory only.
static SECRET: LazyLock<[u8; 32]> = LazyLock::new(rand::random);

/// The key a page's `fill` is given: 48 hex letters from everything in `data`
/// but `token`, a field the server writes. The same form sent twice has the
/// same key, so a record that keeps it from being stored twice says `again`
/// on `/data/token`, and the visitor lands where the first send did.
fn address_key(data: &Map<String, Value>) -> String {
    let sent: BTreeMap<&String, &Value> = data.iter().filter(|(k, _)| *k != "token").collect();
    let mut mac = <Hmac<Sha256>>::new_from_slice(SECRET.as_slice()).expect("any key length");
    mac.update(json!(sent).to_string().as_bytes());
    mac.finalize().into_bytes()[..24]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The first value of a posted field, trimmed.
fn first(fields: &[(String, String)], name: &str) -> Option<String> {
    let (_, v) = fields.iter().find(|(k, _)| k == name)?;
    Some(v.trim().to_owned())
}

/// A buyer's send against the store's limits: `sends` counts it whatever
/// follows; what comes back is given back when nothing was stored. `purchase`:
/// the send makes a new order or request, not a note on one.
fn admit<'a>(
    limits: &Arc<Limits>,
    client: &str,
    subject: &str,
    purchase: bool,
    now: DateTime<Utc>,
) -> Result<Used, Refused<'a>> {
    // Kept counted: nothing gives a send back.
    let _ = limits.take(&[("sends", client)], now)?;
    let about = format!("{client} {subject}");
    let mut asks = vec![("subjects", about.as_str())];
    if purchase {
        asks.push(("purchases", client));
    }
    limits.take(&asks, now)
}

/// The steps, in this order. `lang` is the language the page was shown in.
pub(crate) async fn run(
    state: &AppState,
    a: &VisitorAction,
    client: &str,
    fields: &[(String, String)],
    lang: Option<Lang>,
    mark: &str,
) -> Outcome {
    // 1. Closed unless an enabled module takes this record in.
    let perms = state.modules.intake_perms();
    if !perms.contains(&format!("{}:intake", a.target)) {
        return Outcome::Answer(closed(state).await);
    }
    // 2. Honeypot: pretend it worked.
    if fields
        .iter()
        .any(|(k, v)| k == "website" && !v.trim().is_empty())
    {
        return Outcome::Pretend;
    }
    // 3. Per-address limit; every submission past the honeypot counts. A
    // buyer's send is limited below, once what was typed is in hand.
    let buyer = BUYER
        .iter()
        .find(|(type_, ..)| a.own.is_some() && *type_ == a.target);
    if buyer.is_none()
        && let Some(res) = rate_limited(state, client).await
    {
        return Outcome::Answer(res);
    }
    // Only the declared input is read; anything else the visitor sent is dropped.
    let mut data = Map::new();
    let mut values = BTreeMap::new();
    for (field, posted) in &a.input {
        if let Some(v) = first(fields, posted) {
            data.insert(field.clone(), json!(v));
            values.insert(posted.clone(), v);
        }
    }
    // The question list changed while the page was open: nothing is stored,
    // and the form comes back with what does not depend on the questions.
    if first(fields, "qv").unwrap_or_default() != mark {
        if first(fields, "consent").is_some_and(|v| !v.is_empty()) {
            values.insert("consent".to_owned(), "1".to_owned());
        }
        let said = t(lang.unwrap_or_default(), "err_questions").to_owned();
        let errors = BTreeMap::from([("questions".to_owned(), said)]);
        return Outcome::Fields { errors, values };
    }
    // The form's own questions: each answer is stored with the question as it
    // reads now, so a later edit of the page changes no stored request.
    let mut answers = Vec::new();
    let mut wrong = BTreeMap::new();
    for (i, q) in a.questions.iter().enumerate() {
        let name = format!("q{i}");
        let v = first(fields, &name).unwrap_or_default();
        values.insert(name.clone(), v.clone());
        let (answer, code) = if v.is_empty() {
            if q.required {
                wrong.insert(name, "required");
            }
            continue;
        } else if q.options.is_empty() {
            ((v.chars().count() <= ANSWER_MAX).then_some(v), "maxLength")
        } else {
            // Posted as its text, not its place: the owner may edit the list
            // while the page is open.
            (q.options.iter().find(|o| **o == v).cloned(), "choice")
        };
        match answer {
            Some(value) => answers.push(json!({"label": q.label, "value": value})),
            None => {
                wrong.insert(name, code);
            }
        }
    }
    if !wrong.is_empty() {
        let lang = lang.unwrap_or_default();
        let errors = wrong
            .into_iter()
            .map(|(f, code)| (f, field_message(lang, code).to_owned()))
            .collect();
        return Outcome::Fields { errors, values };
    }
    if !answers.is_empty() {
        data.insert("answers".to_owned(), Value::Array(answers));
    }
    // 4. A block that asks for consent is not sent without it.
    let consent = a.asks_consent && first(fields, "consent").is_some_and(|v| !v.is_empty());
    // The base address has no language of its own: a Portuguese site's words
    // are Portuguese there, every other site's as they were.
    let lang_or_base = lang.unwrap_or_else(|| match state.live.base() {
        Lang::Pt => Lang::Pt,
        _ => Lang::Fa,
    });
    if a.asks_consent && !consent {
        let errors = BTreeMap::from([(
            "consent".to_owned(),
            field_message(lang_or_base, "consent").to_owned(),
        )]);
        return Outcome::Fields { errors, values };
    }
    if a.records_consent {
        data.insert("consent".to_owned(), json!(consent));
    }
    if let Some(page) = &a.page {
        data.insert("page".to_owned(), json!(page));
    }
    if consent {
        values.insert("consent".to_owned(), "1".to_owned());
    }
    let mut address = None;
    if let Some((at, path)) = &a.own {
        let key = address_key(&data);
        let before = data.clone();
        // Both of the page's methods get the path without its language.
        let base = lang.and_then(|l| path.strip_prefix(&format!("/{}", l.as_str())));
        let base = base.unwrap_or(path);
        at.fill(&mut data, base, &key);
        let foreign = data
            .iter()
            .any(|(k, v)| before.get(k) != Some(v) && !a.input.contains_key(k));
        if foreign || before.keys().any(|k| !data.contains_key(k)) {
            let why = "the page's fill writes what is no intake field";
            return Outcome::Answer(server_error(state, at.path, &why));
        }
        let to = at.then(&data, base);
        if !on_this_site(&to) {
            let why = "the page's then leaves the site";
            return Outcome::Answer(server_error(state, at.path, &why));
        }
        address = Some(to);
    }
    let admitted = match buyer.zip(a.own.as_ref()) {
        Some(((_, subject, purchase), (at, _))) => {
            let subject = data.get(*subject).and_then(Value::as_str).unwrap_or("");
            match admit(at.limits(), client, subject, *purchase, state.clock.now()) {
                Ok(used) => Some(used),
                Err(Refused::Full(_)) => return Outcome::Limited { values },
                Err(_) => {
                    let why = "the module declares no such limit";
                    return Outcome::Answer(server_error(state, "form limits", &why));
                }
            }
        }
        None => None,
    };
    // 5. The intake command, as an anonymous visitor holding only the intake
    // permissions of enabled modules.
    let ctx = Ctx {
        lang,
        actor: Actor::visitor(perms),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: SAYS_WHERE_FROM.contains(&a.target.as_str()).then(|| {
            karb_core::came_from::cause(first(fields, karb_visits::carried::FIELD).as_deref())
        }),
    };
    let input = json!({ "data": Value::Object(data) });
    let command = format!("{}.intake", a.target);
    let done = state
        .commands
        .run(&ctx, &command, input)
        .await
        .map_err(unwrapped);
    // Only what was stored counts against a buyer: not a mistyped mobile, a
    // sold-out product or the same form sent twice.
    if done.is_err()
        && let Some(admitted) = admitted
    {
        admitted.give_back();
    }
    match done {
        Ok(_) => Outcome::Created { next: address },
        // The same thing sent twice: answered like the first send.
        Err(CommandError::Invalid(e))
            if e.codes.get("/data/token").map(String::as_str) == Some("again") =>
        {
            Outcome::Created { next: address }
        }
        Err(CommandError::Invalid(e)) => {
            let shown = |path: &str| {
                let f = path.split('/').next()?;
                Some(a.input.get(f).cloned().unwrap_or_else(|| f.to_owned()))
            };
            let errors = field_errors(&e, lang_or_base, shown);
            if errors.is_empty() {
                // Codes only: messages may quote what the visitor typed.
                tracing::warn!(target_type = %a.target, codes = ?e.codes, "form intake rejected at the root");
                return Outcome::Answer(server_error(state, "form intake", &"invalid input"));
            }
            Outcome::Fields { errors, values }
        }
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => Outcome::Answer(closed(state).await),
        Err(CommandError::Busy) => Outcome::Busy { values },
        Err(e) => Outcome::Answer(server_error(state, "form intake", &e)),
    }
}

/// A record's create hook can only fail with `anyhow`, so one that refuses a
/// field wraps `CommandError::Invalid`: that, and only that, is taken back
/// out here and shown under the fields. Every other error stays as it is.
fn unwrapped(e: CommandError) -> CommandError {
    match e {
        CommandError::Other(e) => match e.downcast::<CommandError>() {
            Ok(CommandError::Invalid(fields)) => CommandError::Invalid(fields),
            Ok(other) => CommandError::Other(other.into()),
            Err(e) => CommandError::Other(e),
        },
        e => e,
    }
}

/// The one table: a field error code a visitor can see -> its wording key
/// in `wording.rs` (fa, ar, en). Any other code shows [`FIELD_FALLBACK`].
/// The dashboard's rows for these codes are generated from it
/// (`crates/server/tests/field_messages.rs`).
pub const FIELD_CODES: &[(&str, &str)] = &[
    ("required", "err_required"),
    ("minLength", "err_min"),
    ("maxLength", "err_max"),
    ("choice", "err_choice"),
    ("phone", "err_phone"),
    ("consent", "err_consent"),
];
pub const FIELD_FALLBACK: &str = "err_value";

/// The visitor's message for a field error code, in `lang`.
pub fn field_message(lang: Lang, code: &str) -> &'static str {
    let key = FIELD_CODES.iter().find(|(c, _)| *c == code);
    t(lang, key.map_or(FIELD_FALLBACK, |(_, k)| k))
}

/// `/data/<path>` codes to `{ shown field: message }`: `shown` names the
/// field the visitor sees for a data path under `/data/` (`None` drops
/// it). Forms, module pages and booking call this.
pub(crate) fn field_errors(
    e: &FieldErrors,
    lang: Lang,
    shown: impl Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    e.codes
        .iter()
        .filter_map(|(pointer, code)| {
            let field = shown(pointer.strip_prefix("/data/")?)?;
            Some((field, field_message(lang, code).to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded from the code that hashed part by part: a form that is open
    /// while the program is upgraded must still be taken.
    #[test]
    fn the_mark_of_a_fixed_form_stays() {
        let props = serde_json::json!({"questions": [
            {"label": "نام محله", "kind": "text", "required": true},
            {"label": "زمان مناسب", "kind": "choice", "options": "صبح\n\n عصر \nشب"},
            {"label": "One choice only", "kind": "choice", "options": "yes"},
        ]});
        assert_eq!(questions_mark(&props), "0798b29119e5446b");
        assert_eq!(questions_mark(&serde_json::json!({})), "");
    }

    #[test]
    fn the_token_follows_what_was_sent_and_never_what_was_posted_as_a_token() {
        let data = |name: &str, token: &str| {
            json!({"name": name, "token": token})
                .as_object()
                .unwrap()
                .clone()
        };
        let first = address_key(&data("a", ""));
        assert_eq!(first.len(), 48);
        assert_eq!(first, address_key(&data("a", "chosen")));
        assert_ne!(first, address_key(&data("b", "")));
    }

    #[test]
    fn codes_map_to_persian() {
        let mut e = FieldErrors::default();
        e.insert("/data/name".into(), "minLength".into(), "x".into());
        e.insert("/data/phone".into(), "phone".into(), "x".into());
        e.insert("/data/message".into(), "maxLength".into(), "x".into());
        let m = field_errors(&e, Lang::Fa, |f| Some(f.to_owned()));
        assert_eq!(m.len(), 3);
        assert_eq!(m["name"], "این خانه نباید خالی باشد.");
        assert_eq!(m["phone"], "شمارهٔ موبایل درست نیست.");
        assert_eq!(m["message"], "بلندتر از حد مجاز است.");
    }

    #[test]
    fn an_error_is_shown_on_the_field_that_fed_it() {
        let mut e = FieldErrors::default();
        e.insert("/data/name".into(), "maxLength".into(), "x".into());
        e.insert("/data/page".into(), "required".into(), "x".into());
        let m = field_errors(&e, Lang::Fa, |f| {
            (f == "name").then(|| "message".to_owned())
        });
        assert_eq!(m.keys().collect::<Vec<_>>(), ["message"]);
    }
}
