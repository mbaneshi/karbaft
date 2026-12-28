//! Rendering a page's node tree: blocks, containers and their bound data.

use super::*;

/// What every block that reads shows, by block id, from one read-only
/// snapshot: each node of the page's tree at any depth, with its binding
/// (`source::binding_of`), read through the kernel (declared fields, the
/// limit), identical bindings once, each within [`SOURCE_READ_LIMIT`]. A
/// block whose module or whose source's module is off, whose binding is
/// invalid, or whose read fails or is late is left out (and so skipped). A
/// module block that reads nothing maps to null, as before.
pub(super) async fn bound_data(
    state: &AppState,
    page: &Page,
    lang: Option<karb_core::text::Lang>,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    let mut done: Vec<(source::Bind, Option<serde_json::Value>)> = vec![];
    let mut read = None;
    let tree = page.doc.to_node();
    for (_, n) in tree.walk() {
        let module = karb_core::site::module_block(&n.type_).map(|m| m.1);
        if module.as_ref().is_some_and(|m| !state.modules.shows(m)) {
            continue;
        }
        let reads = karb_core::site::reads_of(&n.type_);
        // A repeat over a public source reads like a block that reads (stage 5c).
        let own = source::binding_of(&n.props, n.bind.as_ref(), reads.as_ref());
        let Some(bind) = own.or_else(|| source::repeat_source(&n.type_, n.bind.as_ref())) else {
            if module.is_some() && reads.is_none() {
                out.insert(n.id.clone(), serde_json::Value::Null);
            }
            continue;
        };
        let on = source::source(&bind.from).is_some_and(|(owner, _)| state.modules.shows(&owner));
        if !on {
            continue;
        }
        if let Some((_, got)) = done.iter().find(|(b, _)| *b == bind) {
            if let Some(v) = got {
                out.insert(n.id.clone(), v.clone());
            }
            continue;
        }
        if read.is_none() {
            read = karb_core::sdk::Read::begin(&state.read_pool).await.ok();
        }
        let Some(r) = read.as_mut() else { continue };
        let got = match tokio::time::timeout(SOURCE_READ_LIMIT, source::read(r, &bind, lang)).await
        {
            Ok(Ok(v)) => Some(v),
            Ok(Err(e)) => {
                tracing::warn!(page = %page.slug, block = %n.id, error = ?e, "bound data failed; skipped");
                None
            }
            Err(_) => {
                tracing::warn!(page = %page.slug, block = %n.id, "bound data timed out; skipped");
                None
            }
        };
        if let Some(v) = &got {
            out.insert(n.id.clone(), v.clone());
        }
        done.push((bind, got));
    }
    out
}

/// Per-block data, by block id, at any depth: form state, booking views,
/// bound data, and the site the block templates read.
pub(super) struct RenderCx<'a> {
    form: &'a FormState,
    bookings: &'a BTreeMap<String, Value>,
    bound: &'a BTreeMap<String, serde_json::Value>,
    site: &'a Value,
}

/// One page block and what it holds (UI primitives stage 5b). A leaf is
/// [`render_block`] exactly as before; a container renders its children
/// first and, if any renders, its own template with `children` (safe
/// strings) and `block.attrs` (the data attributes of its layout keys).
/// Pushes the style a rendered node uses: a nested block's own keys
/// (`Nested`; a section's own blocks are pushed by the section loop), a
/// container's layout keys and the primitives' base rules. Stops at
/// `node::MAX_NODES` rendered blocks (logged; never a 500).
pub(super) fn render_node<'a>(
    state: &AppState,
    page: &Page,
    b: &'a Block,
    cx: &RenderCx,
    uses: &mut Vec<StyleUse<'a>>,
    nested: bool,
    count: &mut usize,
) -> Option<String> {
    *count += 1;
    if *count > karb_core::site::node::MAX_NODES {
        if *count == karb_core::site::node::MAX_NODES + 1 {
            tracing::warn!(page = %page.slug, "too many blocks; the rest skipped");
        }
        return None;
    }
    let html = if karb_core::site::is_container(&b.type_) {
        render_container(state, page, b, cx, uses, count)?
    } else {
        let html = render_block(state, page, b, cx.form, cx.bookings, cx.bound, cx.site)?;
        match b.type_.as_str() {
            "divider" => uses.push(StyleUse::Primitive { type_: "divider" }),
            "paragraph" => uses.push(StyleUse::Primitive { type_: "paragraph" }),
            "icon" => uses.push(StyleUse::Primitive { type_: "icon" }),
            "facts" => {
                uses.push(StyleUse::Primitive { type_: "facts" });
                match b.variant.as_deref() {
                    Some("line") => uses.push(StyleUse::Primitive {
                        type_: "facts_line",
                    }),
                    Some("cells") => uses.push(StyleUse::Primitive {
                        type_: "facts_cells",
                    }),
                    _ => {}
                }
            }
            "button" if b.props["kind"] == "brand" => uses.push(StyleUse::Primitive {
                type_: "button_brand",
            }),
            "drawing" => uses.push(StyleUse::Primitive { type_: "drawing" }),
            "steps" => uses.push(StyleUse::Primitive { type_: "steps" }),
            _ => {}
        }
        html
    };
    // A block that writes nothing draws nothing: neither does a container
    // or a section holding only such blocks.
    if html.trim().is_empty() {
        return None;
    }
    if nested {
        if b.type_ == "form" && b.variant.as_deref() == Some("compact") {
            uses.push(StyleUse::CompactFormInColumn);
        }
        let st = b.style.unwrap_or_default();
        for (key, step) in crate::style::block_steps(&st) {
            uses.push(StyleUse::Nested {
                id: &b.id,
                key,
                step,
            });
        }
    }
    Some(html)
}

/// A container whose children render: its template, and its style uses.
pub(super) fn render_container<'a>(
    state: &AppState,
    page: &Page,
    b: &'a Block,
    cx: &RenderCx,
    uses: &mut Vec<StyleUse<'a>>,
    count: &mut usize,
) -> Option<String> {
    // A stage draws only frames, at most five; anything else is left out.
    let stage = b.type_ == "stage";
    let children: Vec<Value> = b
        .children
        .iter()
        .filter(|c| !stage || c.type_ == "frame")
        .take(if stage { 5 } else { usize::MAX })
        .filter_map(|c| render_node(state, page, c, cx, uses, true, count))
        .map(Value::from_safe_string)
        .collect();
    if children.is_empty() {
        return None;
    }
    let def = block_def(&b.type_)?;
    if props_valid(&b.type_, &b.props) != Some(true) {
        tracing::warn!(page = %page.slug, block = %b.id, "block props invalid; skipped");
        return None;
    }
    let variant = def.variant(b.variant.as_deref()).or(def.variant(None))?;
    let steps = crate::style::layout_steps(&b.style.unwrap_or_default());
    let attrs: Vec<[String; 2]> = steps
        .iter()
        .map(|(key, screen, step)| [crate::style::layout_attr(key, screen), (*step).to_owned()])
        .collect();
    // What a stage's template needs from its frames: their chip, sentence and tone.
    let frames: Vec<Value> = if stage {
        b.children
            .iter()
            .filter(|c| c.type_ == "frame")
            .take(5)
            .map(|c| {
                let text = |k: &str| c.props.get(k).and_then(serde_json::Value::as_str);
                context! { label => text("label"), chip => text("chip"), note => text("note"), tone => text("tone") }
            })
            .collect()
    } else {
        vec![]
    };
    let ctx = context! {
        block => context! { id => &b.id, type => &b.type_, variant => variant.id,
            props => Value::from(Serde(&b.props)), attrs => Value::from(Serde(&attrs)), frames => frames },
        children => children,
        site => cx.site.clone(),
    };
    let html = match state.renderer.render(variant.template, ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::warn!(page = %page.slug, block = %b.id, error = %e, "block render failed; skipped");
            return None;
        }
    };
    uses.push(StyleUse::Primitive { type_: def.type_ });
    // Where each child stands in this container (kind `place`).
    let me = b.style.unwrap_or_default();
    for c in &b.children {
        let cell = crate::style::placed(Some((def.type_, &me)), &c.style.unwrap_or_default());
        for (screen, decl) in crate::style::place_steps(&cell) {
            uses.push(StyleUse::Place {
                id: &c.id,
                screen,
                decl,
            });
        }
    }
    if def.type_ == "rail"
        && b.props.get("edge").and_then(serde_json::Value::as_str) == Some("bleed")
    {
        uses.push(StyleUse::Primitive {
            type_: "rail_bleed",
        });
    }
    if stage && b.props.get("ground").and_then(serde_json::Value::as_str) == Some("stripes") {
        uses.push(StyleUse::Primitive {
            type_: "stage_stripes",
        });
    }
    if stage && b.props.get("choose").and_then(serde_json::Value::as_bool) == Some(true) {
        uses.push(StyleUse::Primitive {
            type_: "stage_choose",
        });
    }
    if def.type_ == "rail" && variant.id == "slider" {
        uses.push(StyleUse::Primitive {
            type_: "rail_slider",
        });
    }
    if b.props
        .get("backdrop")
        .and_then(serde_json::Value::as_str)
        .is_some()
    {
        uses.push(StyleUse::Primitive { type_: "backdrop" });
    }
    for (key, screen, step) in steps {
        let type_ = def.type_;
        uses.push(StyleUse::Layout {
            type_,
            key,
            screen,
            step,
        });
    }
    Some(html)
}

/// Renders one block; any problem skips the block (never a 500).
pub(super) fn render_block(
    state: &AppState,
    page: &Page,
    block: &Block,
    form: &FormState,
    bookings: &BTreeMap<String, Value>,
    bound: &BTreeMap<String, serde_json::Value>,
    site: &Value,
) -> Option<String> {
    let module = karb_core::site::module_block(&block.type_).map(|m| m.0);
    let def = karb_core::site::builtin_blocks()
        .into_iter()
        .find(|b| b.type_ == block.type_)
        .or(module);
    let Some(def) = def else {
        // An instance still here after expansion is a saved piece this build
        // could not read, or a version it does not have. A preview says that
        // something is missing; a visitor's page leaves it out.
        if block.version.is_some() {
            tracing::warn!(block = %block.id, version = block.version, "saved piece not available; left out");
            let signed_in = site.get_attr("signed_in").is_ok_and(|v| v.is_true());
            return signed_in.then(|| {
                let code = site.get_attr("lang").ok();
                let code = code.as_ref().and_then(|v| v.as_str()).unwrap_or("");
                let text = crate::wording::t(crate::wording::lang_of(code), "piece_unread");
                format!("<p class=\"piece-unread\" role=\"status\">{text}</p>")
            });
        }
        tracing::warn!(page = %page.slug, block = %block.id, type_ = %block.type_, "unknown block type; skipped");
        return None;
    };
    // A block that reads, and a module's block, render only with their data
    // (see `bound_data`).
    let reads = def.data.reads.is_some();
    let data = bound.get(&block.id);
    if (reads || module.is_some()) && data.is_none() {
        return None;
    }
    if props_valid(&block.type_, &block.props) != Some(true) {
        tracing::warn!(page = %page.slug, block = %block.id, "block props invalid; skipped");
        return None;
    }
    // A variant this build does not know (a page from a newer build) falls
    // back to the default layout rather than dropping the content.
    let variant = match def.variant(block.variant.as_deref()) {
        Some(v) => v,
        None => {
            tracing::warn!(page = %page.slug, block = %block.id, "unknown variant; default used");
            def.variant(None)?
        }
    };
    let mine = form.block_id.as_deref() == Some(block.id.as_str());
    let empty = BTreeMap::new();
    let data_value = data
        .map(|v| Value::from(Serde(v)))
        .unwrap_or(Value::UNDEFINED);
    let own = context! {
        block => context! { id => &block.id, type => &block.type_, variant => variant.id, props => Value::from(Serde(&block.props)), data => data_value },
        page => context! { slug => &page.slug, title => &page.title },
        // The wording function `t()` reads the language from `site`.
        site => site.clone(),
        booking => bookings.get(&block.id).cloned().unwrap_or(Value::UNDEFINED),
        sent => form.sent,
        qv => crate::action::questions_mark(&block.props),
        errors => if mine { &form.errors } else { &empty },
        values => if mine { &form.values } else { &empty },
    };
    // A block that reads also gets its items under the source's key (`posts`
    // for `site.posts`), as its template and theme copies read them.
    let ctx = match data.and_then(serde_json::Value::as_object) {
        Some(named) if reads => {
            let mut all: BTreeMap<String, Value> = named
                .iter()
                .map(|(k, v)| (k.clone(), Value::from(Serde(v))))
                .collect();
            for key in own.try_iter().into_iter().flatten() {
                let v = own.get_item(&key).unwrap_or_default();
                all.insert(key.to_string(), v);
            }
            Value::from(all)
        }
        _ => own,
    };
    match state.renderer.render(variant.template, ctx) {
        // A template that writes nothing draws nothing.
        Ok(html) => Some(html).filter(|h| !h.trim().is_empty()),
        Err(e) => {
            tracing::warn!(page = %page.slug, block = %block.id, error = %e, "block render failed; skipped");
            None
        }
    }
}

/// The visible marker of a private preview.
pub const PREVIEW_BANNER: &str = "پیش‌نمایش — هنوز منتشر نشده";

/// `html` with its first lazy picture loaded at once, or `None` when it has
/// no lazy picture. Only `<img>`: a lazy frame stays lazy.
pub(super) fn first_picture_eager(html: &str) -> Option<String> {
    const LAZY: &str = " loading=\"lazy\"";
    let at = html.match_indices("<img ").find_map(|(start, _)| {
        let tag = &html[start..start + html[start..].find('>')?];
        tag.find(LAZY).map(|i| start + i)
    })?;
    Some(format!("{}{}", &html[..at], &html[at + LAZY.len()..]))
}

/// Puts the preview banner right after `<body …>` (or first, if a theme has
/// no body tag), so no theme can render a preview that looks published.
pub(super) fn with_banner(html: String) -> String {
    // Tokens with fallbacks: a theme override may not load the token CSS.
    let banner = format!(
        "<div class=\"preview-banner\" role=\"status\" style=\"position:sticky;top:0;z-index:1000;\
         padding:.6rem 1rem;background:var(--color-state-danger,#b3261e);\
         color:var(--color-text-on-state,#fff);text-align:center;font-weight:700\">\
         {PREVIEW_BANNER}</div>"
    );
    let at = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(0);
    let mut out = html;
    out.insert_str(at, &banner);
    out
}

#[cfg(test)]
mod first_picture_tests {
    use super::first_picture_eager;

    #[test]
    fn only_the_first_picture_loads_at_once() {
        let html = r#"<iframe loading="lazy"></iframe><img src="a" alt="" loading="lazy"><img src="b" loading="lazy">"#;
        let want =
            r#"<iframe loading="lazy"></iframe><img src="a" alt=""><img src="b" loading="lazy">"#;
        assert_eq!(first_picture_eager(html).as_deref(), Some(want));
        assert_eq!(first_picture_eager("<p>no picture</p>"), None);
        assert_eq!(first_picture_eager(r#"<img src="a">"#), None);
    }
}
