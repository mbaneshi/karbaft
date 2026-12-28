//! Rendering one whole page (with drafts or a preview banner).

use super::*;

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
        form,
        bookings: &bookings,
        bound: &bound,
        site: &block_site,
    };
    let mut count = 0;
    let mut uses = vec![];
    let mut surfaces: BTreeSet<Surface> = BTreeSet::new();
    // The first picture of the page's sections loads at once; the templates
    // mark every one lazy.
    let mut eager_done = false;
    // A section whose blocks all draw nothing is left out whole, its style
    // too. A preview (of a changeset, or of a draft) keeps it.
    let keep_empty = preview || theme.is_some();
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
                .filter_map(|b| render_node(state, page, b, &cx, &mut uses, false, &mut count))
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
    let resolved = match theme {
        Some(t) => t.clone(),
        None => self::theme(state).await,
    };
    // Only the style this page uses, sized by the site's own scales; then
    // the scheme of each palette step the page names.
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
                    karb_core::theme::scale::Tone::ALL
                        .into_iter()
                        .find(|x| x.name() == n)
                })
                .or(karb_core::theme::scale::Tone::ALL.get(i).copied());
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
                karb_core::theme::scale::Tone::ALL
                    .into_iter()
                    .find(|x| x.name() == t)
            })
            .map(Surface::Tone),
    );
    let mut page_css = crate::style::node_css(&resolved.scales(), &uses);
    page_css += &crate::style::schemes_css(&resolved, &surfaces);
    page_css += &crate::style::joins_css(&resolved.scales(), &drawn);
    let (site, theme) = base_ctx_in(state, Some(&resolved), site_draft, pl).await;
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
