//! The view an assistant's reply may carry (UI primitives stage 6b-3): the
//! two tools of a turn whose caller can draw a view. `read__views` answers
//! the catalogue the assistant may build from; `view__show` takes
//! operations by id on an empty view, or on the view of the conversation's
//! last answer, checks the tree as the assistant's ([`view::apply`]) and
//! keeps it for the reply. Both read nothing: a view
//! holds types, words, binds and paths, and the dashboard reads its figures
//! when it draws the view, as the signed-in person. A refused call goes
//! back to the model as field errors, at most [`MAX_VIEW_TRIES`] times a
//! turn. `view__show` is a tool of the turn and not a command: a view
//! writes nothing and can run nothing.

use karb_core::capability::{Picture, ToolCall, ToolSpec};
use karb_core::command::FieldErrors;
use karb_core::site::change::ChangeOp;
use karb_core::site::node::Node;
use karb_core::site::source;
use karb_core::view::{self, ViewAccepts, Writer};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// One refusal at one place.
fn one(pointer: &str, code: &str, message: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    e
}

pub const SHOW: &str = "view__show";
pub const CATALOGUE: &str = "read__views";
/// The operations `view__show` takes: six of the page's twelve.
pub const OPS: [&str; 6] = view::ASSISTANT_OPS;
/// Refused `view__show` calls a turn, at most: a first try and two repairs.
pub const MAX_VIEW_TRIES: usize = 3;
pub const MAX_OPS: usize = 100;
/// The stored tree, serialized, at most.
pub const MAX_VIEW_BYTES: usize = 16 * 1024;
/// The reply of a turn that showed a view and wrote no text.
pub const VIEW_REPLY: &str = "نما را زیر همین پیام گذاشتم.";
/// The reply of a turn that ran out of calls trying to show a view.
pub const NO_VIEW_REPLY: &str = "نتوانستم نما را بسازم. پاسخ را به‌صورت متن بپرسید.";

/// One value a filter may take in this turn, with the name a person knows it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

/// `"<read>.<filter>"` to the values that filter may take in this turn. A
/// filter listed here is set, to one of its values, by every node that
/// binds the read.
pub type Choices = BTreeMap<String, Vec<Choice>>;

/// `views: Some(..)`: the caller can draw a view, so the two tools are offered.
#[derive(Debug, Clone, Default)]
pub struct TurnOptions {
    pub views: Option<Choices>,
    /// Pictures the person attached to this turn's message, loaded.
    pub pictures: Vec<Picture>,
}

/// The sentences added to the system prompt of a turn that can draw views.
pub const INSTRUCTIONS: &str = "You can also put one small view under your reply with \
view__show: a glance of a few cards, one panel, one table. Call read__views first, once in a \
conversation, and use only the views, reads, fields and filter values it lists. \
A figure, a date or a name from the business's data is never written: it is a path \
{{item.<field>}}, from the fields the catalogue lists for that prop, on a node bound to its read. \
Write no digit in a label or a title. Do not state figures in your reply: say what the view \
shows. The dashboard reads the figures when it draws the view, and you never see them. \
After a refusal correct the operations it names and call view__show again; after the third \
refusal answer in text and say that the view could not be drawn. \
A view changes nothing: to change the site use the page tools.";

/// One turn's view: what the caller offered, the conversation's last view,
/// what was shown in this turn, and how many calls were refused.
pub struct Answer {
    choices: Choices,
    last: Option<Node>,
    shown: Option<Node>,
    refused: usize,
}

impl Answer {
    pub fn new(choices: Choices, last: Option<Node>) -> Answer {
        Answer {
            choices,
            last,
            shown: None,
            refused: 0,
        }
    }

    pub fn specs() -> [ToolSpec; 2] {
        let text = json!({"type": "string"});
        let op = json!({
            "type": "object",
            "required": ["op"],
            "properties": {
                "op": {"type": "string", "enum": OPS},
                "parent": text, "after": text, "id": text,
                "node": {"type": "object",
                         "description": "{id, type, variant?, props, bind?, children?}"},
                "props": {"type": "object"},
                "variant": {"type": ["string", "null"]},
                "bind": {"type": ["object", "null"], "description": "{from, where?, limit?}"}
            }
        });
        [
            ToolSpec {
                name: CATALOGUE.into(),
                description: "The views you may show under a reply: each view's props, variants \
                    and the read fields that fit each fact; the reads with their filters and \
                    the values a filter takes; the public sources a layout view may repeat; the \
                    limits. Descriptions only, never the business's data."
                    .into(),
                parameters: json!({"type": "object", "properties": {}}),
            },
            ToolSpec {
                name: SHOW.into(),
                description: "Show one small view under your reply. `ops` are applied in order \
                    to an empty view whose id is the empty string: add {parent, after?, node}, \
                    remove {id}, move {id, parent, after?}, set {id, props}, variant {id, \
                    variant}, bind {id, bind}. Every node has an id of its own. Every figure is \
                    a path {{item.<field>}} on a node bound to its read; you never see what the \
                    view shows. A call that passes replaces the view shown earlier in this turn. \
                    With on: \"last\" the operations change the view of the conversation's \
                    latest answer, whose nodes keep their ids, and the result goes under this reply."
                    .into(),
                parameters: json!({"type": "object", "required": ["ops"],
                                   "properties": {"ops": {"type": "array", "items": op},
                                                  "on": {"type": "string", "enum": ["last"]}}}),
            },
        ]
    }

    /// `Some(result)` when `call` names one of the two tools. Reads nothing.
    pub fn run(&mut self, call: &ToolCall) -> Option<String> {
        match call.name.as_str() {
            CATALOGUE => Some(self.catalogue().to_string()),
            SHOW => Some(self.show(&call.arguments).to_string()),
            _ => None,
        }
    }

    /// True when a view was asked for and none is shown.
    pub(super) fn attempted(&self) -> bool {
        self.refused > 0 && self.shown.is_none()
    }

    /// The fixed sentence that takes the place of the turn's text, if any.
    /// `said` is the model's last text (`None`: the turn ran out of calls);
    /// `queued`: the turn queued a change for the owner.
    pub fn fixed_reply(&self, said: Option<&str>, queued: bool) -> Option<&'static str> {
        match (said, &self.shown) {
            (Some(text), Some(_)) if text.trim().is_empty() => Some(VIEW_REPLY),
            (None, Some(_)) if !queued => Some(VIEW_REPLY),
            (None, None) if self.attempted() && !queued => Some(NO_VIEW_REPLY),
            _ => None,
        }
    }

    /// The tree to store with the reply.
    pub fn take(self) -> Option<Value> {
        self.shown
            .map(|tree| serde_json::to_value(tree).expect("a node serializes"))
    }

    /// The assistant's catalogue: descriptions only, no fixture, no row.
    fn catalogue(&self) -> Value {
        let offers = view::offers();
        let views: Vec<Value> = offers
            .iter()
            .map(|(d, o)| {
                let mut props = d.schema.clone();
                if let Some(all) = props["properties"].as_object_mut() {
                    all.retain(|k, _| !closed(&d.type_).contains(&k.as_str()));
                }
                if let Some(order) = props["x-order"].as_array_mut() {
                    order.retain(|k| !closed(&d.type_).iter().any(|c| k == c));
                }
                let variants: Vec<&str> = d.variants.iter().map(|v| v.id.as_str()).collect();
                json!({"type": d.type_, "label": d.label, "description": d.description,
                       "props": props, "variants": variants,
                       "holds_views": d.accepts == ViewAccepts::Views,
                       "reads": d.reads, "facts": o.facts})
            })
            .collect();
        let mut names: Vec<&str> = offers
            .iter()
            .filter_map(|(d, _)| d.reads.as_deref())
            .collect();
        names.sort_unstable();
        names.dedup();
        let reads: Vec<Value> = names
            .into_iter()
            .filter_map(view::read)
            .map(|r| {
                let choices: BTreeMap<&str, Vec<Value>> = r
                    .filters
                    .iter()
                    .filter_map(|f| {
                        let list = self.choices.get(&format!("{}.{f}", r.name))?;
                        let list = list
                            .iter()
                            .map(|c| json!({"value": c.value, "label": c.label}));
                        Some((*f, list.collect()))
                    })
                    .collect();
                json!({"name": r.name, "label": r.label, "shape": r.shape,
                       "filters": r.filters, "choices": choices})
            })
            .collect();
        let mut sources = source::sources_json();
        for s in &mut sources {
            let fields = s["name"]
                .as_str()
                .and_then(source::source)
                .map(|(_, d)| d.fields);
            s["fields"] = json!(fields);
        }
        let l = view::limits(Writer::Assistant);
        json!({"views": views, "reads": reads, "sources": sources, "ops": OPS,
               "limits": {"depth": l.depth, "nodes": l.nodes, "children": l.children,
                          "ops": MAX_OPS}})
    }

    /// `view__show`: the shown shape, or the refusal with its field errors.
    fn show(&mut self, arguments: &str) -> Value {
        let built = if self.refused >= MAX_VIEW_TRIES {
            Err(one("", "view.tries", "view.tries"))
        } else {
            self.build(arguments).inspect_err(|_| self.refused += 1)
        };
        match built {
            Ok(tree) => {
                let outline: Vec<Value> = tree
                    .walk()
                    .map(|(_, n)| {
                        let kids: Vec<&str> = n.children.iter().map(|c| c.id.as_str()).collect();
                        let mut o = json!({"id": n.id, "type": n.type_});
                        if !kids.is_empty() {
                            o["children"] = json!(kids);
                        }
                        o
                    })
                    .collect();
                self.shown = Some(tree);
                json!({"shown": true, "nodes": outline.len() - 1, "outline": outline})
            }
            Err(errors) => json!({"error": "the view was not shown",
                                  "errors": super::turn::field_errors(&told(&errors)),
                                  "tries_left": MAX_VIEW_TRIES - self.refused}),
        }
    }

    /// The tree a call asks for, checked whole: its operations parsed and
    /// offered, applied to an empty view or to the conversation's last one,
    /// the assistant's check, the size and the turn's choices.
    fn build(&self, arguments: &str) -> Result<Node, FieldErrors> {
        let raw = arguments.trim();
        let args = serde_json::from_str::<Value>(if raw.is_empty() { "{}" } else { raw });
        let Ok(Value::Object(args)) = args else {
            return Err(one("", "type", "arguments must be a JSON object"));
        };
        let Some(list) = args.get("ops").and_then(Value::as_array) else {
            return Err(one("/ops", "type", "ops must be a list of operations"));
        };
        if list.len() > MAX_OPS {
            return Err(one("/ops", "view.size", "view.size"));
        }
        // Every operation is of an offered kind and whole before one is applied.
        let mut errors = FieldErrors::default();
        let mut ops = Vec::with_capacity(list.len());
        for (n, raw) in list.iter().enumerate() {
            match raw["op"].as_str().filter(|kind| !OPS.contains(kind)) {
                Some(kind) => {
                    let code = if kind == "on" { "view.on" } else { "view.op" };
                    errors.insert(format!("/ops/{n}/op"), code.into(), code.into());
                }
                None => match serde_json::from_value::<ChangeOp>(raw.clone()) {
                    Ok(op) => ops.push(op),
                    Err(e) => errors.insert(format!("/ops/{n}"), "type".into(), e.to_string()),
                },
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        // The last view: the one shown in this turn, else the stored one.
        let base = match args.get("on").filter(|on| !on.is_null()) {
            None => Node::leaf("", view::VIEW_ROOT, None, json!({})),
            Some(on) if on == "last" => match self.shown.as_ref().or(self.last.as_ref()) {
                Some(last) => last.clone(),
                None => return Err(one("/on", "view.last", "view.last")),
            },
            Some(_) => return Err(one("/on", "type", "`on` is \"last\" or left out")),
        };
        let tree = view::apply(&base, &ops, Writer::Assistant)?;
        let size = serde_json::to_string(&tree).map_or(usize::MAX, |s| s.len());
        if size > MAX_VIEW_BYTES {
            return Err(one("/view", "view.size", "view.size"));
        }
        // A filter the caller gave values for is set to one of them.
        for (path, n) in tree.walk() {
            for key in closed(&n.type_) {
                if n.props.get(key).is_some() {
                    let at: String = path.iter().map(|i| format!("/children/{i}")).collect();
                    let at = format!("/view{at}/props/{key}");
                    errors.insert(at, "view.field".into(), "view.field".into());
                }
            }
            let Some(bind) = &n.bind else { continue };
            let from = bind["from"].as_str().unwrap_or_default();
            let filters = view::read(from).map(|r| r.filters);
            let filters = filters.or_else(|| source::source(from).map(|(_, s)| s.filters));
            for f in filters.into_iter().flatten() {
                let Some(list) = self.choices.get(&format!("{from}.{f}")) else {
                    continue;
                };
                let set = bind["where"][*f].as_str();
                if !list.iter().any(|c| Some(c.value.as_str()) == set) {
                    let at: String = path.iter().map(|i| format!("/children/{i}")).collect();
                    let at = format!("/view{at}/bind/where/{f}");
                    errors.insert(at, "bind.choice".into(), "bind.choice".into());
                }
            }
        }
        if errors.is_empty() {
            Ok(tree)
        } else {
            Err(errors)
        }
    }
}

/// Props a screen document may set and the assistant may not: it is not told
/// of them and an answer that sets one is refused, until they are opened.
fn closed(view: &str) -> &'static [&'static str] {
    match view {
        "data-table" => &[
            "columns",
            "emptyTitle",
            "emptyText",
            "emptyIcon",
            "offText",
            "search",
            "filter",
        ],
        _ => &[],
    }
}

/// A stored tree, if it still passes today's check: an old answer never
/// draws something that was not checked against the catalogue as it is now.
pub(super) fn still_valid(raw: &str) -> Option<Value> {
    let tree: Node = serde_json::from_str(raw).ok()?;
    let open = tree
        .walk()
        .all(|(_, n)| closed(&n.type_).iter().all(|k| n.props.get(k).is_none()));
    let passes = open && view::check_view(&tree, Writer::Assistant).is_empty();
    passes.then(|| serde_json::to_value(tree).expect("a node serializes"))
}

/// The errors as the model reads them: the pointers of the view (a limit is
/// the whole view's; `on` on a new node is named on its key), the
/// assistant's code for `on`, and a sentence for each code that has one.
fn told(errors: &FieldErrors) -> FieldErrors {
    let mut out = FieldErrors::default();
    for (ptr, code) in &errors.codes {
        let own = &errors.messages[ptr];
        let (ptr, code) = match (ptr.as_str(), code.as_str()) {
            ("/doc", _) => ("/view".to_owned(), code.as_str()),
            (_, "node.on") => (format!("{ptr}/on"), "view.on"),
            _ => (ptr.clone(), code.as_str()),
        };
        // An operation's or the parser's own words for a wrong shape stay.
        let message = match hint(code) {
            Some(sentence) if code != "type" || own == code => sentence,
            _ => own,
        };
        out.insert(ptr, code.to_owned(), message.to_owned());
    }
    out
}

/// The sentence the model reads for a code; `None`: the error's own words.
fn hint(code: &str) -> Option<&'static str> {
    Some(match code {
        "view.op" => "a view takes add, remove, move, set, variant and bind only",
        "view.on" => "a view cannot run anything: leave `on` out",
        "view.size" => "a view is a glance: fewer operations, fewer nodes, shorter text",
        "view.last" => "this conversation has no earlier view: build one without `on`",
        "view.tries" => {
            "no more attempts in this turn: answer in text and say that you could not draw the view"
        }
        "view.empty" => "an empty view is not shown: answer in text",
        "view.root" => "the view itself has no props, bind or variant: change the nodes inside it",
        "node.depth" | "node.count" | "node.children" => {
            "at most 60 nodes, 8 levels and 24 children in one node"
        }
        "block.unknown" => "no view of this type: use a type `read__views` lists",
        "view.not_offered" => "this view is not offered to you: use a type `read__views` lists",
        "node.parent" => "only a layout view holds other views",
        "node.root" | "node.variant" => {
            "the view itself is not a node to change: name a node inside it"
        }
        "node.id" => "an id is [a-z0-9-], 1 to 40 characters",
        "node.taken" => "this id is already used in the view",
        "style.not_allowed" => "a view takes no style; a layout view's room is its `gap` prop",
        "composition.version" => "a view has no version",
        "view.variant" => "not one of this view's variants",
        "node.bind" => "this view reads nothing: leave `bind` out",
        "bind.shape" | "bind.source" | "bind.where" | "bind.limit" => {
            "`bind` is {from, where, limit}: `from` is the read this view names, `where` holds \
             the read's filters with plain values"
        }
        "bind.choice" => "set this filter to one of the values `read__views` lists for it",
        "repeat.child" | "repeat.nested" => {
            "a layout view that binds a source holds exactly one child, and nothing inside it binds"
        }
        "view.fact" => {
            "a figure is never written: a fact is a path {{item.<field>}} into the node's read, \
             and no text holds a digit (your reply may name the period in words)"
        }
        "view.path" | "expr.path" | "expr.root" | "repeat.field" => {
            "a path is {{item.<field>}} on a fact of a node that binds a read, or on a text \
             inside a repeat"
        }
        "view.field" => "this fact takes one of the fields `read__views` lists for it",
        "view.markup" => "plain text only",
        "additionalProperties" => "this view has no such prop",
        "required" => "a required prop is missing",
        "type" => "the value has the wrong type for this prop",
        "enum" | "const" => "not one of the values this prop takes",
        _ if code.starts_with("min") || code.starts_with("max") => {
            "the value is outside what this prop takes"
        }
        _ if !code.contains('.') => "the value does not fit this prop",
        _ => return None,
    })
}
