//! The one path a visitor's submit takes, for a form block and for a module
//! page: closed unless the enabled modules accept the record, the honeypot,
//! the per-address limit, consent where the block asks for it, the input
//! from the declared paths, `page` and `consent` set by the server, the
//! command run as the anonymous visitor, errors mapped by the one table.
//! Nothing the visitor typed is logged (lead data is personal data).

use crate::app::AppState;
use crate::forms::{closed, rate_limited};
use crate::public::server_error;
use crate::wording::t;
use axum::response::Response;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::site::action::{action_of, default_input, intake};
use karb_core::site::{Page, acts_of};
use karb_core::{
    auth::Actor,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    text::Lang,
};
use serde_json::{Map, Value, json};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::sync::LazyLock;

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
    /// A module page's own form, which a buyer's limits apply to.
    pub module_page: bool,
}

pub(crate) enum Outcome {
    /// The honeypot was filled: answer as if it worked.
    Pretend,
    /// Stored. `next` is the record's own address, for a record that has
    /// one ([`ADDRESSED`]).
    Created { next: Option<String> },
    /// Field errors and the posted values, both by posted field.
    Fields {
        errors: BTreeMap<String, String>,
        values: BTreeMap<String, String>,
    },
    /// A buyer's send over a bound ([`crate::forms::BuyerLimits`]): nothing
    /// ran; `values` is what was typed, to be shown again.
    Limited { values: BTreeMap<String, String> },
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
        module_page: false,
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
        page: fields
            .iter()
            .any(|f| f == "page")
            .then(|| path.trim_start_matches('/').to_owned()),
        module_page: true,
    })
}

/// Records that get an address of their own when a visitor sends one:
/// `(type, address prefix)`. The token in the address is made by the server
/// and is not stored.
///
/// The server puts it into the data as `token`, whatever was posted there.
/// The record's create hook keeps only a hash of it. It is derived from
/// everything sent, so the same form sent twice has the same token: a hook
/// that finds it has already stored that one refuses with the code `again`
/// on `/data/token`, and the visitor lands where the first send did. A
/// record without an address refuses a repeat the same way and the visitor
/// sees what a sent form shows.
const ADDRESSED: &[(&str, &str)] = &[("shop_order", "/orders/")];

/// Fields a visitor must choose: one that was not posted is sent empty.
const CHOSEN: &[&str] = &["payment_method"];

/// What a buyer sends on a module page: `(type, the field that names what it
/// is about, whether it makes a new order or request)`. These are limited by
/// [`crate::forms::BuyerLimits`] instead of the one limit of every other form.
const BUYER: &[(&str, &str, bool)] = &[
    ("shop_order", "items", true),
    ("shop_request", "product", true),
    ("shop_payment_claim", "page", false),
];

/// Made at process start and kept in memory only.
static SECRET: LazyLock<[u8; 32]> = LazyLock::new(rand::random);

/// 48 hex letters from everything in `data` but `token` itself.
fn address_token(data: &Map<String, Value>) -> String {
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

/// The steps, in this order. `lang` is the language the page was shown in.
pub(crate) async fn run(
    state: &AppState,
    a: &VisitorAction,
    client: &str,
    fields: &[(String, String)],
    lang: Option<Lang>,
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
        .find(|(type_, ..)| a.module_page && *type_ == a.target);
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
    // 4. A block that asks for consent is not sent without it.
    let consent = a.asks_consent && first(fields, "consent").is_some_and(|v| !v.is_empty());
    let lang_or_base = lang.unwrap_or_default();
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
    // A way to pay is the buyer's to name: a send without one is refused
    // under its field rather than given the record's default.
    for field in CHOSEN {
        if a.input.contains_key(*field) {
            data.entry(*field).or_insert_with(|| json!(""));
        }
    }
    let address = ADDRESSED
        .iter()
        .find(|(type_, _)| *type_ == a.target)
        .map(|(_, prefix)| {
            let token = address_token(&data);
            data.insert("token".to_owned(), json!(token));
            format!("{prefix}{token}?placed=1")
        });
    let admitted = match buyer {
        Some((_, subject, purchase)) => {
            let subject = data.get(*subject).and_then(Value::as_str).unwrap_or("");
            let now = state.clock.now();
            match state.buyer_limits.admit(client, subject, *purchase, now) {
                Some(admitted) => Some(admitted),
                None => return Outcome::Limited { values },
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
        cause: None,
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
        state.buyer_limits.release(admitted);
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

    #[test]
    fn the_token_follows_what_was_sent_and_never_what_was_posted_as_a_token() {
        let data = |name: &str, token: &str| {
            json!({"name": name, "token": token})
                .as_object()
                .unwrap()
                .clone()
        };
        let first = address_token(&data("a", ""));
        assert_eq!(first.len(), 48);
        assert_eq!(first, address_token(&data("a", "chosen")));
        assert_ne!(first, address_token(&data("b", "")));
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
