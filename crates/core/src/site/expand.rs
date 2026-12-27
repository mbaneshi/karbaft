//! Expansion (UI primitives stage 5c): a piece instance becomes the plain
//! nodes of its body at the pinned version, with paths replaced by its
//! props, its slot fills where the body's `slot` nodes are and list repeats
//! unrolled. A path replaces a whole value and is never spliced into text.

use super::action::{ExprPath, Root};
use super::composition::{is_instance, is_piece, piece};
use super::node::{Node, SLOT, block_node};
use super::page::{Block, Page};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::collections::HashSet;

/// How deep pieces may sit inside pieces before expansion stops (a cycle
/// is refused when a piece is saved; this only bounds a stale store).
const MAX_NESTING: usize = 8;
/// Marks a body id while `detached` names it.
const RAW: char = '\u{0}';

/// What a body node reads while it is expanded.
struct Cx<'a> {
    /// The instance id, or `None` to keep body ids raw (detach).
    prefix: Option<&'a str>,
    props: &'a Value,
    fills: &'a [Node],
    /// The current list item and its 1-based number.
    item: Option<(&'a Value, usize)>,
    /// Expand instances inside (render) or leave them linked (detach).
    deep: bool,
    depth: usize,
    /// Checking a piece: each node's id is `n<k>`, its body pointer `origins[k]`.
    origins: Option<&'a RefCell<Vec<String>>>,
}

/// `value` with every path filled; `None` when a path names an absent, null
/// or "" value (the node holding it is left out). A path of a root that is
/// not given (`item` outside a list repeat, `form`) stays as it is.
fn fill(v: &Value, props: Option<&Value>, item: Option<&Value>) -> Option<Value> {
    Some(match v {
        Value::String(s) if s.contains("{{") => {
            let Ok(p) = ExprPath::parse(s) else {
                return Some(v.clone());
            };
            let from = match p.root {
                Root::Props => props,
                Root::Item => item,
                Root::Form => None,
            };
            let Some(from) = from else {
                return Some(v.clone());
            };
            let got = p.segments.iter().try_fold(from, |at, s| at.get(s))?;
            if got.is_null() || got.as_str() == Some("") {
                return None;
            }
            got.clone()
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|x| fill(x, props, item))
                .collect::<Option<_>>()?,
        ),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| Some((k.clone(), fill(x, props, item)?)))
                .collect::<Option<Map<_, _>>>()?,
        ),
        _ => v.clone(),
    })
}

/// `fill` of a node's props, where a path at a top-level key the node's
/// type does not require that is empty removes the key (stage 5d); any
/// other empty path still leaves the node out.
fn fill_props(n: &Node, props: &Value, item: Option<&Value>) -> Option<Value> {
    use super::blocks::{block_def, module_block};
    let piece = n
        .version
        .and_then(|v| piece(&n.type_, v))
        .map(|p| p.schema.clone());
    let block = || block_def(&n.type_).or_else(|| module_block(&n.type_).map(|m| m.0));
    let schema = piece
        .or_else(|| block().map(|d| d.schema.clone()))
        .unwrap_or_default();
    let required = schema["required"].as_array().cloned().unwrap_or_default();
    let mut kept = n.props.clone();
    for (k, v) in n.props.as_object().into_iter().flatten() {
        if v.is_string()
            && !required.contains(&k.as_str().into())
            && fill(v, Some(props), item).is_none()
        {
            kept.as_object_mut().map(|o| o.remove(k));
        }
    }
    fill(&kept, Some(props), item)
}

fn body_nodes(n: &Node, at: &str, cx: &Cx) -> Vec<Node> {
    if n.type_ == SLOT {
        let name = &n.props["name"];
        let fill = cx
            .fills
            .iter()
            .find(|f| f.type_ == SLOT && f.props["name"] == *name);
        let kids = fill.map(|f| f.children.clone()).unwrap_or_default();
        return kids.into_iter().flat_map(|k| deep(k, cx)).collect();
    }
    let item = cx.item.map(|(v, _)| v);
    let Some(props) = fill_props(n, cx.props, item) else {
        return vec![];
    };
    let suffix = cx.item.map(|(_, k)| format!("-{k}")).unwrap_or_default();
    let name = |id: &str, at: &str| match (cx.origins, cx.prefix) {
        (Some(o), _) => {
            o.borrow_mut().push(at.to_owned());
            format!("n{}", o.borrow().len() - 1)
        }
        (None, Some(p)) => format!("{p}-{id}{suffix}"),
        (None, None) => format!("{RAW}{id}{suffix}"),
    };
    let kids = |c: &[Node], at: &str| {
        let each = c.iter().enumerate();
        let all = each.flat_map(|(i, c)| body_nodes(c, &format!("{at}/children/{i}"), cx));
        all.collect::<Vec<_>>()
    };
    let mut out = Node {
        id: name(&n.id, at),
        props,
        children: vec![],
        ..n.clone()
    };
    let instance = n.version.is_some() && is_piece(&n.type_);
    let each = n.bind.as_ref().and_then(|b| b["each"].as_str());
    if instance {
        // Its children are its own slot fills, whose blocks are this body's.
        for (i, f) in n.children.iter().enumerate() {
            let at = format!("{at}/children/{i}");
            let (id, children) = (name(&f.id, &at), kids(&f.children, &at));
            out.children.push(Node {
                id,
                children,
                ..f.clone()
            });
        }
        return deep(out, cx);
    } else if let Some(each) = each {
        out.bind = None;
        let list = fill(&Value::String(each.to_owned()), Some(cx.props), None);
        let items = list.as_ref().and_then(Value::as_array).cloned();
        for (k, it) in items.iter().flatten().enumerate() {
            let cx = Cx {
                item: Some((it, k + 1)),
                ..*cx
            };
            let t = n.children.first();
            let at = format!("{at}/children/0");
            out.children
                .extend(t.map(|t| body_nodes(t, &at, &cx)).unwrap_or_default());
        }
    } else {
        out.children = kids(&n.children, at);
    }
    vec![out]
}

/// A page node with every instance inside it expanded (render), or as it is.
fn deep(mut n: Node, cx: &Cx) -> Vec<Node> {
    if !cx.deep {
        return vec![n];
    }
    if is_instance(&n.type_, n.version.is_some()) && cx.depth < MAX_NESTING {
        return expand_at(&n, cx.depth + 1, true).unwrap_or_else(|| vec![n]);
    }
    let kids = std::mem::take(&mut n.children);
    n.children = kids.into_iter().flat_map(|k| deep(k, cx)).collect();
    vec![n]
}

fn expand_at(inst: &Node, depth: usize, deep: bool) -> Option<Vec<Node>> {
    let p = piece(&inst.type_, inst.version?)?;
    let variant = p.variant(inst.variant.as_deref())?;
    let cx = Cx {
        prefix: deep.then_some(inst.id.as_str()),
        props: &inst.props,
        fills: &inst.children,
        item: None,
        deep,
        depth,
        origins: None,
    };
    let mut out = body_nodes(&variant.body, "", &cx);
    // The instance's own style (room after it, hidden on some screens, where it
    // stands in its parent) is its body root's.
    if let (Some(root), Some(s)) = (out.first_mut(), inst.style) {
        let mut style = root.style.unwrap_or_default();
        style.space_after = s.space_after.or(style.space_after);
        style.hide_below = s.hide_below.or(style.hide_below);
        style.hide_from = s.hide_from.or(style.hide_from);
        (style.span, style.span_rows, style.stay) = (
            s.span.or(style.span),
            s.span_rows.or(style.span_rows),
            s.stay.or(style.stay),
        );
        root.style = Some(style);
    }
    Some(out)
}

/// The instance as plain nodes (usually one): ids `<instance>-<body id>`,
/// `-<n>` per list item, slot fills with their own ids, pieces inside
/// expanded too. `None` when its piece or version is unknown.
pub fn expand(instance: &Node) -> Option<Vec<Node>> {
    expand_at(instance, 0, true)
}

/// A node as a stored block, unchecked (the expansion was checked as a page).
pub(crate) fn plain_block(n: &Node) -> Block {
    Block {
        id: n.id.clone(),
        type_: n.type_.clone(),
        variant: n.variant.clone(),
        props: n.props.clone(),
        version: n.version,
        style: n.style,
        bind: n.bind.clone(),
        on: n.on.clone(),
        children: n.children.iter().map(plain_block).collect(),
    }
}

/// The page with every instance expanded at any depth. A page without one
/// is returned as it is; an instance of an unknown version stays (the
/// renderer leaves it out).
pub fn expanded(page: &Page) -> Page {
    let mut out = page.clone();
    if !page
        .doc
        .blocks()
        .any(|b| is_instance(&b.type_, b.version.is_some()))
    {
        return out;
    }
    let cx = Cx {
        prefix: None,
        props: &Value::Null,
        fills: &[],
        item: None,
        deep: true,
        depth: 0,
        origins: None,
    };
    for s in &mut out.doc.sections {
        let nodes = s.blocks.iter().flat_map(|b| deep(block_node(b), &cx));
        s.blocks = nodes.map(|n| plain_block(&n)).collect();
    }
    out
}

/// A piece's variant expanded with `props` to check it: ids `n<k>`, each
/// node's pointer under the body at `k` of the list; pieces inside stay.
pub(crate) fn for_check(
    p: &super::composition::PieceDef,
    body: &Node,
    props: &Value,
) -> (Vec<Node>, Vec<String>) {
    let origins = RefCell::new(vec![]);
    let cx = Cx {
        prefix: Some(&p.type_),
        props,
        fills: &[],
        item: None,
        deep: false,
        depth: 0,
        origins: Some(&origins),
    };
    let out = body_nodes(body, "", &cx);
    (out, origins.into_inner())
}

/// One source item into a repeat's template: `{{item.<field>}}` replaced,
/// each id given `-<n>`. `None` when a path of the template's own props is
/// empty; a child with one is left out.
pub fn fill_item(template: &Block, item: &Value, n: usize) -> Option<Block> {
    let props = fill(&template.props, None, Some(item))?;
    let children = template.children.iter();
    Some(Block {
        id: format!("{}-{n}", template.id),
        props,
        children: children.filter_map(|c| fill_item(c, item, n)).collect(),
        ..template.clone()
    })
}

/// Each repeat over a public source on the page gets one child per item
/// `items(repeat id, its bind)` gives, filled from its template
/// ([`fill_item`]), and no `bind`; without items, no child (the renderer's).
pub fn unroll(page: &mut Page, items: &dyn Fn(&str, &super::source::Bind) -> Option<Vec<Value>>) {
    fn walk(b: &mut Block, items: &dyn Fn(&str, &super::source::Bind) -> Option<Vec<Value>>) {
        let Some(bind) = super::source::repeat_source(&b.type_, b.bind.as_ref()) else {
            return b.children.iter_mut().for_each(|c| walk(c, items));
        };
        let template = b.children.first().cloned();
        let all = items(&b.id, &bind).unwrap_or_default();
        let each = all.iter().enumerate();
        let filled = each.filter_map(|(k, it)| fill_item(template.as_ref()?, it, k + 1));
        b.children = filled.collect();
        b.bind = None;
    }
    for s in &mut page.doc.sections {
        s.blocks.iter_mut().for_each(|b| walk(b, items));
    }
}

/// The instance as stored nodes the page owns, for `detach`: its body at
/// one level (pieces inside stay linked), each body node with its body id if
/// it is free in `tree`, else `<id>-<k>` with the smallest free k from 2,
/// cut to 40 characters.
pub fn detached(tree: &Node, instance: &Node) -> Option<Vec<Node>> {
    let mut out = expand_at(instance, 0, false)?;
    let mut taken: HashSet<String> = tree.walk().map(|(_, n)| n.id.clone()).collect();
    fn rename(n: &mut Node, taken: &mut HashSet<String>) {
        if let Some(raw) = n.id.strip_prefix(RAW) {
            let base: String = raw.chars().take(40).collect();
            let mut id = base.clone();
            let mut k = 2;
            while taken.contains(&id) {
                let tail = format!("-{k}");
                id = base.chars().take(40 - tail.len()).collect::<String>() + &tail;
                k += 1;
            }
            n.id = id;
        }
        taken.insert(n.id.clone());
        n.children.iter_mut().for_each(|c| rename(c, taken));
    }
    out.iter_mut().for_each(|n| rename(n, &mut taken));
    Some(out)
}
