//! The theme's live verdict (#82, FD-27): the dashboard sends a draft
//! `theme` value and gets back what the site would render, from the same
//! Rust derivation the renderer and the CI contrast gate use. Writes
//! nothing; saving stays `settings.update` (or a changeset).

use crate::{
    api::auth::CurrentUser,
    app::AppState,
    problem::Problem,
    public::{self, FormState},
};
use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::post,
};
use karb_core::command::{CommandError, FieldErrors};
use karb_core::entity::Entity;
use karb_core::site::Page;
use karb_core::{policy::Decision, settings::SettingsError, site::theme::ThemeSettings};
use karb_pages::settings::site::SiteSettings;
use karb_pages::settings::theme::ThemeGroup;
use karb_theme::{DeriveError, shown_ratio};
use minijinja::context;
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/theme/derive", post(derive))
        .route("/theme/preview", post(preview))
}

/// `200 {ok: true, derivation_version, modes, bands, statics, verdict, css}`
/// for a theme that derives; `200 {ok: false, refusal: {field, scope, text,
/// surface, ratio, min, suggestion, message}}` when an exact colour cannot
/// serve its role; `422` for a value the schema refuses. Needs
/// `settings:write` (it is the brand screen's helper).
async fn derive(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "settings:write") {
        return Err(Problem::forbidden());
    }
    let Json(body) = body?;
    let lang = state
        .settings
        .base_lang()
        .await
        .map_err(|e| Problem::internal(&e))?;
    let theme: ThemeSettings = match state.settings.check("theme", body.clone(), lang) {
        Ok(v) => serde_json::from_value(v).map_err(|e| Problem::internal(&e.into()))?,
        // The schema passed and only the contrast rule refused: answer
        // with the refusal's details.
        Err(SettingsError::Invalid(e)) if e.codes.values().all(|c| c == "contrast") => {
            serde_json::from_value(ThemeSettings::upgrade_value(body))
                .map_err(|e| Problem::internal(&e.into()))?
        }
        Err(e) => return Err(e.into()),
    };
    match theme.derive() {
        Ok(d) => {
            let mut out = d.to_json();
            out["ok"] = json!(true);
            out["css"] = json!(d.css());
            Ok(Json(out))
        }
        Err(DeriveError::Refused(r)) => Ok(Json(json!({
            "ok": false,
            "refusal": {
                "field": r.field,
                "scope": r.scope,
                "text": r.text,
                "surface": r.surface,
                "ratio": shown_ratio(r.ratio),
                "min": r.min,
                "suggestion": r.suggestion.to_string(),
                "message": r.to_string(),
            },
        }))),
        Err(e) => Err(Problem::invalid_field(
            "/derivation_version",
            "maximum",
            &e.to_string(),
        )),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviewBody {
    /// A draft `theme` value; the saved one when absent.
    theme: Option<Value>,
    /// A draft `site` value; the saved one when absent.
    site: Option<Value>,
    /// The page to draw, by slug; the home page when absent.
    page: Option<String>,
    /// A page as it is being edited (`{slug, title, doc}`), drawn instead of
    /// the stored one; checked like a save, stored nowhere.
    draft_page: Option<Value>,
}

/// The draft page as a published `Page`, or the field codes a save would give.
fn draft_page(mut v: Value) -> Result<Page, Problem> {
    let Some(o) = v.as_object_mut() else {
        return Err(Problem::invalid_field(
            "/draft_page",
            "invalid",
            "a page is an object",
        ));
    };
    o.insert("published".into(), Value::Bool(true));
    let mut errors = FieldErrors::default();
    for (ptr, code) in Page::check(&v) {
        errors.insert(ptr, code.clone(), code);
    }
    if !errors.is_empty() {
        return Err(Problem::from(CommandError::Invalid(errors)));
    }
    // The same lenient reader the public site uses for stored pages, after the checks above.
    let complete = v["slug"].is_string()
        && v["title"].as_str().is_some_and(|t| !t.is_empty())
        && v["doc"].is_object();
    let needs = || {
        Problem::invalid_field(
            "/draft_page",
            "required",
            "a page needs a slug, a title and a doc",
        )
    };
    if !complete {
        return Err(needs());
    }
    Page::lenient(&v).ok_or_else(needs)
}

/// `POST /v1/theme/preview` (FD-27 faithful preview): one of the site's own
/// pages as the public renderer draws it, with the draft `theme` and `site`
/// values in place of the saved ones. Writes nothing and counts no visit
/// (the public routes count; this is an API call). `200 {html, pages,
/// colors}`: the page's HTML, the pages that can be previewed (`{slug,
/// title}`, home first) and the brand colours in effect. `422` for a draft
/// the schema (or the contrast rule) refuses, `404 page.not_found` for an
/// unknown or unpublished page. Needs `settings:write`.
async fn preview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<PreviewBody>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    // Drawing a page over the saved theme and site is also for who may write
    // pages; a draft theme or site is the brand screen's.
    let may = |perm| matches!(state.policy.check(&user, perm), Decision::Allow);
    let draws_pages =
        may("page:write") && matches!(&body, Ok(Json(b)) if b.theme.is_none() && b.site.is_none());
    if !may("settings:write") && !draws_pages {
        return Err(Problem::forbidden());
    }
    let Json(b) = body?;
    let lang = state
        .settings
        .base_lang()
        .await
        .map_err(|e| Problem::internal(&e))?;
    let theme: ThemeSettings = match b.theme {
        Some(v) => serde_json::from_value(state.settings.check("theme", v, lang)?)
            .map_err(|e| Problem::internal(&e.into()))?,
        None => {
            state
                .settings
                .get_typed::<ThemeGroup>()
                .await
                .unwrap_or_default()
                .0
        }
    };
    let site: Option<SiteSettings> = b
        .site
        .map(|v| {
            state
                .settings
                .check("site", v, lang)
                .map_err(Problem::from)
                .and_then(|v| serde_json::from_value(v).map_err(|e| Problem::internal(&e.into())))
        })
        .transpose()?;
    let drafted = b.draft_page.map(draft_page).transpose()?;
    let slug = match &drafted {
        Some(p) => p.slug.as_str(),
        None => b.page.as_deref().unwrap_or("home"),
    };
    let page = match drafted.clone() {
        Some(p) => Some(p),
        None => public::load_page(&state, slug)
            .await
            .map_err(|e| Problem::internal(&e))?,
    };
    let res = match page {
        Some(page) => {
            public::render_page_drafts(
                &state,
                &page,
                &FormState::default(),
                false,
                Some(&theme),
                site.as_ref(),
                drafted.is_some(),
            )
            .await
        }
        // A site without a stored home page shows the theme's own.
        None if slug == "home" => {
            let (site, theme) = public::base_ctx_drafts(&state, Some(&theme), site.as_ref()).await;
            match state.renderer.render("home.html", context! { site, theme }) {
                Ok(html) => Html(html).into_response(),
                Err(e) => return Err(Problem::internal(&anyhow::anyhow!("home.html: {e}"))),
            }
        }
        None => {
            return Err(Problem::new(
                StatusCode::NOT_FOUND,
                "page.not_found",
                "no published page with this slug",
            ));
        }
    };
    if !res.status().is_success() {
        return Err(Problem::internal(&anyhow::anyhow!(
            "preview render failed ({})",
            res.status()
        )));
    }
    let bytes = axum::body::to_bytes(res.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|e| Problem::internal(&anyhow::anyhow!("preview body: {e}")))?;
    let html = String::from_utf8_lossy(&bytes).into_owned();
    let mut pages = vec![json!({ "slug": "home", "title": HOME_TITLE })];
    for p in public::nav_pages(&state).await {
        pages.push(json!({
            "slug": p.get_attr("slug").ok().map(|v| v.to_string()),
            "title": p.get_attr("title").ok().map(|v| v.to_string()),
        }));
    }
    let colors = theme
        .colors()
        .map(|(p, a)| json!({ "primary": p.to_string(), "accent": a.to_string() }));
    Ok(Json(
        json!({ "html": html, "pages": pages, "colors": colors }),
    ))
}

/// The home page's name in the preview's page list.
const HOME_TITLE: &str = "صفحهٔ اول";
