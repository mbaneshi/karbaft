//! `GET /v1/onboarding`: the owner's first steps, drawn by the dashboard as a
//! checklist card. For the owner (`site:status`, the permission behind the
//! overview). Read-only: it answers from the site's own stored state, never
//! writes, and returns only yes/no per step plus a dashboard path. It never
//! carries a chat id, a phone number or an address.
//!
//! The skip lives in the browser, so the answer only says which step may be
//! skipped (`skippable`). Seeded content does not count: a post ticks the
//! first-post step only when its last writer is a person, not `system`.

use crate::{
    api::{auth::CurrentUser, overview::PERMISSION},
    app::AppState,
    problem::Problem,
    public::lenient_page,
};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::{notify::NotifySettings, policy::Decision, settings::site::SiteSettings};
use serde::Serialize;
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new().route("/onboarding", get(onboarding))
}

const SITE_SETTINGS: &str = "/settings/site";
const NOTIFY_SETTINGS: &str = "/settings/notify";
const NEW_PAGE: &str = "/e/page/new";
const NEW_POST: &str = "/e/post/new";

#[derive(Debug, Serialize)]
pub struct Onboarding {
    pub steps: Vec<Step>,
    pub done: usize,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub key: &'static str,
    pub done: bool,
    /// A dashboard path without the `/admin` base.
    pub href: String,
    pub skippable: bool,
}

/// What the checklist needs to know about one stored page.
struct PageFacts {
    id: String,
    slug: String,
    published: bool,
    has_contact_block: bool,
    has_contact_details: bool,
}

fn filled(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn page_facts(id: String, data: &str) -> Option<PageFacts> {
    let value: Value = serde_json::from_str(data).ok()?;
    let page = lenient_page(&value)?;
    let contacts: Vec<_> = page
        .doc
        .sections
        .iter()
        .flat_map(|s| &s.blocks)
        .filter(|b| b.type_ == "contact")
        .collect();
    Some(PageFacts {
        id,
        slug: page.slug,
        published: page.published,
        has_contact_block: !contacts.is_empty(),
        has_contact_details: contacts.iter().any(|b| {
            ["phone", "mobile", "address"]
                .iter()
                .any(|k| filled(&b.props[k]))
        }),
    })
}

fn editor(page: Option<&PageFacts>) -> String {
    match page {
        Some(p) => format!("/e/page/{}", p.id),
        None => NEW_PAGE.to_owned(),
    }
}

async fn onboarding(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Onboarding>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, PERMISSION) {
        return Err(Problem::forbidden());
    }
    let internal = |e: anyhow::Error| Problem::internal(&e);

    // The stored settings, not the live copy (which may lag another process).
    let site: SiteSettings = state.settings.get_typed().await.map_err(internal)?;
    let notify: NotifySettings = state.settings.get_typed().await.map_err(internal)?;

    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT id, data FROM site_page ORDER BY created_at, id")
            .fetch_all(&state.pool)
            .await
            .map_err(|e| internal(e.into()))?;
    // A row that cannot be read is skipped, never an error.
    let pages: Vec<PageFacts> = rows
        .into_iter()
        .filter_map(|(id, data)| page_facts(id, &data))
        .collect();
    let by_slug = |slug: &str| pages.iter().find(|p| p.slug == slug);

    let contact_page = pages
        .iter()
        .find(|p| p.has_contact_block)
        .or_else(|| by_slug("contact"))
        .or_else(|| by_slug("home"));
    let privacy_page = by_slug("privacy");

    let first_post: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM site_post \
         WHERE json_extract(data, '$.published') = 1 \
         AND COALESCE(updated_by, created_by) IS NOT NULL \
         AND COALESCE(updated_by, created_by) <> 'system')",
    )
    .fetch_one(&state.pool)
    .await
    .map_err(|e| internal(e.into()))?;

    let step = |key, done, href: String, skippable| Step {
        key,
        done,
        href,
        skippable,
    };
    let mut steps = vec![
        step(
            "name",
            !site.name.trim().is_empty() && site.name.trim() != SiteSettings::default().name,
            SITE_SETTINGS.into(),
            false,
        ),
        step(
            "contact",
            pages.iter().any(|p| p.published && p.has_contact_details),
            editor(contact_page),
            false,
        ),
        step(
            "logo",
            site.logo_file.as_deref().is_some_and(|f| !f.is_empty()),
            SITE_SETTINGS.into(),
            false,
        ),
        step(
            "privacy",
            privacy_page.is_some_and(|p| p.published),
            editor(privacy_page),
            false,
        ),
    ];
    // Without its own Bale bot the notifications screen has nothing to set up
    // yet, so the step could never be ticked: leave it out.
    if state.config.bale.is_some() {
        steps.push(step(
            "bale",
            notify
                .bale_chat_id
                .as_deref()
                .is_some_and(|c| !c.is_empty()),
            NOTIFY_SETTINGS.into(),
            false,
        ));
    }
    steps.push(step("first_post", first_post, NEW_POST.into(), true));
    let done = steps.iter().filter(|s| s.done).count();
    let total = steps.len();
    Ok(Json(Onboarding { steps, done, total }))
}
