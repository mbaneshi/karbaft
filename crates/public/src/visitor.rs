//! What a visitor's send asks for, read from the page it was sent from, and the
//! sentence under a field: no store, no request, nothing that runs. The steps
//! themselves are the host's (`crates/server/src/action.rs`).

use crate::render::Host;
use karb_core::sdk::{FieldErrors, Lang};
use karb_tree::action::{action_of, default_input, intake};
use karb_tree::blocks::acts_of;
use karb_tree::page::Page;
use karb_tree::questions::{Question, questions_mark, questions_of};
use std::collections::BTreeMap;

/// What a visitor's submit runs.
pub struct VisitorAction {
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
}

/// The mark of the form `block_id` on the page as shown.
pub fn mark_of_block(page: &Page, block_id: &str) -> String {
    let tree = karb_tree::expand::expanded(page).doc.to_node();
    tree.find(block_id)
        .map(|(_, node)| questions_mark(&node.props))
        .unwrap_or_default()
}

/// The action of the block `block_id` on a published page, found at any
/// depth: `None` (closed) when no block acts there, its own action is not
/// valid, or its record is not an intake record.
pub fn of_block(page: &Page, block_id: &str) -> Option<VisitorAction> {
    // A form inside a piece posts to its expanded id (UI primitives stage 5c).
    let tree = karb_tree::expand::expanded(page).doc.to_node();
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
    })
}

/// A module page's request form (ADR 0026): every intake field of the
/// record, and `page` (its address) when the record takes one.
pub fn of_module_page(target: &str, path: &str) -> Option<VisitorAction> {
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
    })
}

/// The one table: a field error code a visitor can see -> its wording key
/// in the site's words (fa, ar, en). Any other code shows [`FIELD_FALLBACK`].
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
pub fn field_message(host: Host, lang: Lang, code: &str) -> &'static str {
    let key = FIELD_CODES.iter().find(|(c, _)| *c == code);
    (host.words)(lang, key.map_or(FIELD_FALLBACK, |(_, k)| k))
}

/// `/data/<path>` codes to `{ shown field: message }`: `shown` names the
/// field the visitor sees for a data path under `/data/` (`None` drops
/// it). Forms, module pages and booking call this.
pub fn field_errors(
    host: Host,
    e: &FieldErrors,
    lang: Lang,
    shown: impl Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    e.codes
        .iter()
        .filter_map(|(pointer, code)| {
            let field = shown(pointer.strip_prefix("/data/")?)?;
            Some((field, field_message(host, lang, code).to_owned()))
        })
        .collect()
}
