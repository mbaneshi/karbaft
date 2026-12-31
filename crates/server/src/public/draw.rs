//! Drawing the nodes of a page, and the whole page around them.

use super::*;
use crate::render::Renderer;
use crate::style::StyleUse;
use crate::{
    app::AppState,
    booking::{self},
    language::{self, PageLang},
};
use axum::{
    http::header,
    response::{Html, IntoResponse, Response},
};
use karb_core::settings::site::SiteSettings;
use karb_core::site::source;
use karb_core::site::{
    Block, Page, Spacing, Surface, block_def, props_valid, theme::ThemeSettings,
};
use karb_theme::scale::{Screen, SpaceStep, WidthStep};
use minijinja::{Value, context, value::Serde};
use std::collections::{BTreeMap, BTreeSet};

/// How long a source's read may take before its block is skipped.
pub(crate) const SOURCE_READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

/// What every block that reads shows, by block id, from one read-only
/// snapshot: each node of the page's tree at any depth, with its binding
/// (`source::binding_of`), read through the kernel (declared fields, the
/// limit), identical bindings once, each within [`SOURCE_READ_LIMIT`]. A
/// block whose module or whose source's module is off, whose binding is
/// invalid, or whose read fails or is late is left out (and so skipped). A
/// module block that reads nothing maps to null, as before.
async fn bound_data(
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

/// What a form block shows when it is drawn again.
struct Filled<'a> {
    sent: bool,
    block_id: Option<&'a str>,
    errors: &'a BTreeMap<String, String>,
    values: &'a BTreeMap<String, String>,
}

impl<'a> From<&'a FormState> for Filled<'a> {
    fn from(form: &'a FormState) -> Self {
        Filled {
            sent: form.sent,
            block_id: form.block_id.as_deref(),
            errors: &form.errors,
            values: &form.values,
        }
    }
}

/// Per-block data, by block id, at any depth: form state, booking views,
/// bound data, and the site the block templates read; the renderer and the
/// mark of a form's questions.
struct RenderCx<'a> {
    renderer: &'a Renderer,
    mark: fn(&serde_json::Value) -> String,
    form: Filled<'a>,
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
fn render_node<'a>(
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
        render_container(page, b, cx, uses, count)?
    } else {
        let html = render_block(page, b, cx)?;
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
fn render_container<'a>(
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
        .filter_map(|c| render_node(page, c, cx, uses, true, count))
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
    let html = match cx.renderer.render(variant.template, ctx) {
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
fn render_block(page: &Page, block: &Block, cx: &RenderCx) -> Option<String> {
    let RenderCx {
        form,
        bookings,
        bound,
        site,
        ..
    } = cx;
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
                let host = cx.renderer.host;
                let text = (host.words)((host.lang_of)(code), "piece_unread");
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
    let mine = form.block_id == Some(block.id.as_str());
    let empty = BTreeMap::new();
    let data_value = data
        .map(|v| Value::from(Serde(v)))
        .unwrap_or(Value::UNDEFINED);
    let own = context! {
        block => context! { id => &block.id, type => &block.type_, variant => variant.id, props => Value::from(Serde(&block.props)), data => data_value },
        page => context! { slug => &page.slug, title => &page.title },
        // The wording function `t()` reads the language from `site`.
        site => (*site).clone(),
        booking => bookings.get(&block.id).cloned().unwrap_or(Value::UNDEFINED),
        sent => form.sent,
        qv => (cx.mark)(&block.props),
        errors => if mine { form.errors } else { &empty },
        values => if mine { form.values } else { &empty },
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
    match cx.renderer.render(variant.template, ctx) {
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
fn first_picture_eager(html: &str) -> Option<String> {
    const LAZY: &str = " loading=\"lazy\"";
    let at = html.match_indices("<img ").find_map(|(start, _)| {
        let tag = &html[start..start + html[start..].find('>')?];
        tag.find(LAZY).map(|i| start + i)
    })?;
    Some(format!("{}{}", &html[..at], &html[at + LAZY.len()..]))
}

/// Puts the preview banner right after `<body …>` (or first, if a theme has
/// no body tag), so no theme can render a preview that looks published.
fn with_banner(html: String) -> String {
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

/// A page's sections as drawn, and what their style needs.
struct Sections<'a> {
    sections: Vec<Value>,
    uses: Vec<StyleUse<'a>>,
    surfaces: BTreeSet<Surface>,
    drawn: Vec<karb_core::site::Section>,
}

/// Every section of the page. `keep_empty`: one whose blocks all draw nothing
/// stays, its style too.
fn draw_sections<'a>(page: &'a Page, cx: &RenderCx, keep_empty: bool) -> Sections<'a> {
    let mut count = 0;
    let mut uses = vec![];
    let mut surfaces: BTreeSet<Surface> = BTreeSet::new();
    // The first picture of the page's sections loads at once; the templates
    // mark every one lazy.
    let mut eager_done = false;
    let mut drawn = vec![];
    let sections: Vec<Value> = page
        .doc
        .sections
        .iter()
        .filter_map(|s| {
            let mark = uses.len();
            let gap = s.gap.map(SpaceStep::name);
            let width = s.width.map(WidthStep::name);
            let (below, from) = (
                s.hide_below.map(Screen::name),
                s.hide_from.map(Screen::name),
            );
            for (key, step) in [
                ("gap", gap),
                ("width", width),
                ("hide_below", below),
                ("hide_from", from),
            ] {
                uses.extend(step.map(|step| StyleUse::Section { key, step }));
            }
            for b in &s.blocks {
                let st = b.style.unwrap_or_default();
                for (key, step) in crate::style::block_steps(&st) {
                    uses.push(StyleUse::Block {
                        id: &b.id,
                        key,
                        step,
                    });
                }
                for (screen, decl) in crate::style::place_steps(&crate::style::placed(None, &st)) {
                    uses.push(StyleUse::Place {
                        id: &b.id,
                        screen,
                        decl,
                    });
                }
            }
            let blocks: Vec<Value> = s
                .blocks
                .iter()
                .filter_map(|b| render_node(page, b, cx, &mut uses, false, &mut count))
                .map(|mut html| {
                    if !eager_done && let Some(eager) = first_picture_eager(&html) {
                        html = eager;
                        eager_done = true;
                    }
                    Value::from_safe_string(html)
                })
                .collect();
            if blocks.is_empty() && !keep_empty {
                uses.truncate(mark);
                return None;
            }
            surfaces.extend(s.band);
            drawn.push(s.clone());
            Some(context! {
                band => s.band.map(Surface::name),
                spacing => s.spacing.map(Spacing::name),
                anchor => &s.anchor,
                gap, width, hide_below => below, hide_from => from,
                blocks => blocks,
            })
        })
        .collect();
    Sections {
        sections,
        uses,
        surfaces,
        drawn,
    }
}

/// The page's own CSS. Only the style this page uses, sized by the site's own
/// scales; then the scheme of each palette step the page names.
fn page_css(
    page: &Page,
    resolved: &ThemeSettings,
    uses: &[StyleUse],
    mut surfaces: BTreeSet<Surface>,
    drawn: &[karb_core::site::Section],
) -> String {
    surfaces.extend(page.doc.blocks().filter_map(|b| b.style?.surface));
    // A stage's stripes: each frame's tone, or the site's tones in order when it names none.
    for b in page.doc.blocks().filter(|b| {
        b.type_ == "stage" && b.props.get("ground").and_then(|g| g.as_str()) == Some("stripes")
    }) {
        for (i, f) in b
            .children
            .iter()
            .filter(|c| c.type_ == "frame")
            .take(5)
            .enumerate()
        {
            let named = f.props.get("tone").and_then(|t| t.as_str());
            let tone = named
                .and_then(|n| {
                    karb_theme::scale::Tone::ALL
                        .into_iter()
                        .find(|x| x.name() == n)
                })
                .or(karb_theme::scale::Tone::ALL.get(i).copied());
            surfaces.extend(tone.map(Surface::Tone));
        }
    }
    // The tones a stage's frames name for their chip, sentence and ground.
    surfaces.extend(
        page.doc
            .blocks()
            .filter(|b| b.type_ == "frame")
            .filter_map(|b| b.props.get("tone")?.as_str())
            .filter_map(|t| {
                karb_theme::scale::Tone::ALL
                    .into_iter()
                    .find(|x| x.name() == t)
            })
            .map(Surface::Tone),
    );
    let mut page_css = crate::style::node_css(&resolved.scales(), uses);
    page_css += &crate::style::schemes_css(resolved, &surfaces);
    page_css += &crate::style::joins_css(&resolved.scales(), drawn);
    page_css
}

/// Renders a whole page. `form` carries the sent/error state of form blocks
/// (`FormState::default()` for a plain view). `preview` marks a private,
/// unpublished render: a banner, `X-Robots-Tag: noindex` and
/// `Cache-Control: no-store`. `theme` is a draft theme for the preview
/// (`None` renders with the live one).
pub async fn render_page(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
) -> Response {
    render_page_drafts(state, page, form, preview, theme, None, false).await
}

/// [`render_page`] with a draft `site` value too. `draft` marks the page
/// editor's render of an unsaved page: blocks see it as `site.draft`.
pub(crate) async fn render_page_drafts(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
    draft: bool,
) -> Response {
    let pl = language::for_base(state, Some(&page.slug)).await;
    render_page_in(state, page, form, preview, theme, site_draft, draft, &pl).await
}

/// [`render_page_drafts`] in a given language.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn render_page_in(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
    draft: bool,
    pl: &PageLang,
) -> Response {
    // Pieces become the nodes of their bodies (UI primitives stage 5c).
    let mut expanded = karb_core::site::expand::expanded(page);
    let page = &expanded;
    // Each booking block reads the free times for the visitor's choices.
    let mut bookings = BTreeMap::new();
    for b in page.doc.blocks() {
        if b.type_ == "booking" {
            let view = booking::with_lang(
                pl.lang,
                !pl.prefix.is_empty(),
                booking::block_view(state, page, b, &form.booking),
            )
            .await;
            bookings.insert(b.id.clone(), view);
        }
    }
    let lang = (!pl.prefix.is_empty()).then_some(pl.lang);
    let bound = bound_data(state, page, lang).await;
    // Each repeat over a source gets one child per item it read.
    karb_core::site::expand::unroll(&mut expanded, &|id, bind| {
        let key = source::source(&bind.from).map(|(_, d)| d.key)?;
        bound.get(id)?[key].as_array().cloned()
    });
    let page = &expanded;
    // A form's consent line links the privacy notice only once it is published.
    let privacy_page = privacy_published(state).await;
    let block_site = context! {
        lang => pl.lang.as_str(),
        privacy_page => privacy_page,
        home => if pl.prefix.is_empty() { "/" } else { pl.prefix.as_str() },
        // The page is in a second language of the site (it has a prefix).
        second => !pl.prefix.is_empty(),
        // The editor's private preview: a block may say why it is empty.
        preview => preview,
        // The page editor's render of an unsaved page: the same, and nothing else.
        draft => draft,
        // Someone signed in is drawing the page, never a visitor.
        signed_in => preview || draft || theme.is_some(),
    };
    let cx = RenderCx {
        renderer: &state.renderer,
        mark: crate::action::questions_mark,
        form: form.into(),
        bookings: &bookings,
        bound: &bound,
        site: &block_site,
    };
    // A section whose blocks all draw nothing is left out whole, its style
    // too. A preview (of a changeset, or of a draft) keeps it.
    let keep_empty = preview || theme.is_some();
    let Sections {
        sections,
        uses,
        surfaces,
        drawn,
    } = draw_sections(page, &cx, keep_empty);
    let mut seen = look(state).await;
    if let Some(t) = theme {
        seen.theme = t.clone();
    }
    let resolved = &seen.theme;
    let page_css = page_css(page, resolved, &uses, surfaces, &drawn);
    let (site, theme) = base_ctx_of(state, &seen, site_draft, pl).await;
    let page_css = Value::from_safe_string(page_css);
    match state.renderer.render(
        "page.html",
        context! { site, theme, page => context! { slug => &page.slug, title => &page.title }, sections, page_css },
    ) {
        Ok(html) if preview => (
            [
                (header::HeaderName::from_static("x-robots-tag"), "noindex"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            Html(with_banner(html)),
        )
            .into_response(),
        Ok(html) => ok_html(html),
        Err(e) => server_error(state, "page.html", &e),
    }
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
