//! `GET /v1/onboarding`: the owner's first steps, drawn by the dashboard as a
//! checklist card. For the owner (`site:status`, the permission behind the
//! overview). Read-only: it answers from the site's own stored state, never
//! writes, and returns only yes/no per step plus a dashboard path. It never
//! carries a chat id, a phone number or an address.
//!
//! The skip lives in the browser, so the answer only says which step may be
//! skipped (`skippable`).
//!
//! **Sample content (#365).** What a pack seeded is not the owner's yet: a
//! step whose content was last written by the system actor (a pack apply)
//! is `review` ("sample — review it"), not `done`. It ticks once the owner
//! saves it (a person becomes its last writer), replaces it, or confirms it
//! as it is: `POST /v1/onboarding/confirm/{step}`, recorded in the event
//! log as `onboarding.confirmed`. The privacy text is a legal promise made in
//! the owner's name, so it ticks only after that explicit confirmation, on a
//! published page, whoever wrote it.
//!
//! **Sample text.** A template marks what is still to be replaced
//! ([`crate::sample_text`]). The step `sample_text` lists the published pages
//! and the site and footer settings that still carry a mark, each with its
//! editor. It ticks when none does, or when the owner keeps them as they are.
//! A sample site ([`crate::sample_site`]) does not show it: there the text
//! is meant to stay. Once the site stops being a sample, the step appears.

use crate::{
    api::{auth::CurrentUser, overview::PERMISSION},
    app::AppState,
    problem::Problem,
    sample_site,
    sample_text::holds_sample_text,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use karb_core::site::Page;
use karb_core::{
    agent::Brain,
    ctx::Ctx,
    eventlog::{self, NewEvent},
    notify::NotifySettings,
    policy::Decision,
    settings::{SettingsGroup, site::SiteSettings},
    site::ChromeSettings,
};
use serde::Serialize;
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/onboarding", get(onboarding))
        .route("/onboarding/confirm/{step}", post(confirm))
}

/// The event an owner's "keep as is" writes (entity `onboarding`, id = step).
const CONFIRMED: &str = "onboarding.confirmed";
/// Confirming writes in the owner's name: it needs a write grant too.
const CONFIRM_PERMISSION: &str = "settings:write";

const SITE_SETTINGS: &str = "/settings/site";
const CHROME_SETTINGS: &str = "/settings/chrome";
const NOTIFY_SETTINGS: &str = "/settings/notify";
const BOOKING_SETTINGS: &str = "/appointments/settings";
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
    /// The content is there but not the owner's yet (a pack's sample, or a
    /// privacy text not confirmed): edit it, or confirm it as it is.
    pub review: bool,
    /// A dashboard path without the `/admin` base.
    pub href: String,
    pub skippable: bool,
    /// Where the sample text is, for the step `sample_text`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<Place>,
}

#[derive(Debug, Serialize)]
pub struct Place {
    /// The page's title; empty for a settings screen, which the dashboard
    /// names by its `href`.
    pub title: String,
    pub href: String,
}

/// What the checklist needs to know about one stored page.
struct PageFacts {
    id: String,
    /// The system actor wrote it last (a pack seeded it, no one saved it since).
    seeded: bool,
    slug: String,
    published: bool,
    has_contact_block: bool,
    has_contact_details: bool,
}

fn filled(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn page_facts(id: String, data: &str, writer: Option<&str>) -> Option<PageFacts> {
    let value: Value = serde_json::from_str(data).ok()?;
    let page = Page::lenient(&value)?;
    let contacts: Vec<_> = page.doc.blocks().filter(|b| b.type_ == "contact").collect();
    Some(PageFacts {
        id,
        seeded: writer == Some(SYSTEM),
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

/// The `sub` the system actor writes under (`created_by` / `updated_by`).
const SYSTEM: &str = "system";

async fn onboarding(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Onboarding>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, PERMISSION) {
        return Err(Problem::forbidden());
    }
    let steps = steps(&state, &user).await?;
    let done = steps.iter().filter(|s| s.done).count();
    let total = steps.len();
    Ok(Json(Onboarding { steps, done, total }))
}

/// `POST /v1/onboarding/confirm/{step}`: the owner keeps a step's content as
/// it is ("keep as is"; for privacy "I have read it"). Only a step in
/// `review` can be confirmed (409 otherwise); answers the new checklist.
async fn confirm(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(step): Path<String>,
) -> Result<Json<Onboarding>, Problem> {
    for perm in [PERMISSION, CONFIRM_PERMISSION] {
        if let Decision::Deny { .. } = state.policy.check(&user, perm) {
            return Err(Problem::forbidden());
        }
    }
    let internal = |e: anyhow::Error| Problem::internal(&e);
    let current = steps(&state, &user).await?;
    let Some(found) = current.iter().find(|s| s.key == step) else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "onboarding.step_unknown",
            "no such step",
        ));
    };
    if !found.review {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "onboarding.nothing_to_confirm",
            "this step has nothing to confirm",
        ));
    }
    let key = found.key;
    let ctx = Ctx {
        lang: None,
        actor: user.clone(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut tx = karb_core::db::begin_write_in(&state.pool)
        .await
        .map_err(|e| internal(e.into()))?;
    eventlog::append(
        &mut tx,
        &ctx,
        None,
        NewEvent {
            entity_type: "onboarding",
            entity_id: key,
            event: CONFIRMED,
            before: None,
            after: None,
            changed: None,
        },
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(|e| internal(e.into()))?;
    let steps = steps(&state, &user).await?;
    let done = steps.iter().filter(|s| s.done).count();
    let total = steps.len();
    Ok(Json(Onboarding { steps, done, total }))
}

/// Whether the owner confirmed `step` as it is.
async fn confirmed(state: &AppState, step: &str) -> anyhow::Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM event_log \
         WHERE entity_type = 'onboarding' AND entity_id = ? AND event = ?)",
    )
    .bind(step)
    .bind(CONFIRMED)
    .fetch_one(&state.pool)
    .await?)
}

/// Whether the last write of `field` in settings group `group` was the
/// system actor's (a pack). A field no event names (older sites) counts as
/// the owner's.
async fn seeded_setting(state: &AppState, group: &str, field: &str) -> anyhow::Result<bool> {
    let kind: Option<Option<String>> = sqlx::query_scalar(
        "SELECT actor_kind FROM event_log \
         WHERE entity_type = 'settings' AND entity_id = ? \
         AND EXISTS (SELECT 1 FROM json_each(COALESCE(changed, '[]')) WHERE value = ?) \
         ORDER BY seq DESC LIMIT 1",
    )
    .bind(group)
    .bind(field)
    .fetch_optional(&state.pool)
    .await?;
    Ok(kind.flatten().as_deref() == Some(SYSTEM))
}

/// `done` and `review` from whether the content is there, whether the system
/// seeded it, and whether the owner confirmed it.
fn judged(present: bool, seeded: bool, confirmed: bool) -> (bool, bool) {
    let done = present && (!seeded || confirmed);
    (done, present && !done)
}

async fn steps(state: &AppState, user: &karb_core::auth::User) -> Result<Vec<Step>, Problem> {
    let internal = |e: anyhow::Error| Problem::internal(&e);

    // The stored settings, not the live copy (which may lag another process).
    let site: SiteSettings = state.settings.get_typed().await.map_err(internal)?;
    let notify: NotifySettings = state.settings.get_typed().await.map_err(internal)?;

    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, data, COALESCE(updated_by, created_by) FROM site_page ORDER BY created_at, id",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| internal(e.into()))?;
    let mut places: Vec<Place> = rows
        .iter()
        .filter_map(|(id, data, _)| {
            let page: Value = serde_json::from_str(data).ok()?;
            (page["published"] == true && holds_sample_text(&page)).then(|| Place {
                title: page["title"].as_str().unwrap_or_default().to_owned(),
                href: format!("/e/page/{id}"),
            })
        })
        .collect();
    let chrome: ChromeSettings = state.settings.get_typed().await.map_err(internal)?;
    for (value, href) in [
        (serde_json::to_value(&site), SITE_SETTINGS),
        (serde_json::to_value(&chrome), CHROME_SETTINGS),
    ] {
        if holds_sample_text(&value.map_err(|e| internal(e.into()))?) {
            places.push(Place {
                title: String::new(),
                href: href.to_owned(),
            });
        }
    }

    // A row that cannot be read is skipped, never an error.
    let pages: Vec<PageFacts> = rows
        .into_iter()
        .filter_map(|(id, data, writer)| page_facts(id, &data, writer.as_deref()))
        .collect();
    let by_slug = |slug: &str| pages.iter().find(|p| p.slug == slug);

    let contact_page = pages
        .iter()
        .find(|p| p.has_contact_block)
        .or_else(|| by_slug("contact"))
        .or_else(|| by_slug("home"));
    let privacy_page = by_slug("privacy");

    // (owner's published post, system's published post)
    let (owner_post, sample_post): (bool, bool) = sqlx::query_as(
        "SELECT \
           EXISTS (SELECT 1 FROM site_post WHERE json_extract(data, '$.published') = 1 \
             AND COALESCE(updated_by, created_by) IS NOT NULL \
             AND COALESCE(updated_by, created_by) <> 'system'), \
           EXISTS (SELECT 1 FROM site_post WHERE json_extract(data, '$.published') = 1 \
             AND COALESCE(updated_by, created_by) = 'system')",
    )
    .fetch_one(&state.pool)
    .await
    .map_err(|e| internal(e.into()))?;

    let ok = |r: anyhow::Result<bool>| r.map_err(internal);
    let has_name = !site.name.trim().is_empty() && site.name.trim() != SiteSettings::default().name;
    let has_logo = site.logo_file.as_deref().is_some_and(|f| !f.is_empty());
    let contacts: Vec<&PageFacts> = pages
        .iter()
        .filter(|p| p.published && p.has_contact_details)
        .collect();
    let privacy_published = privacy_page.is_some_and(|p| p.published);

    let name = judged(
        has_name,
        has_name && ok(seeded_setting(state, SiteSettings::GROUP, "name").await)?,
        ok(confirmed(state, "name").await)?,
    );
    let contact = judged(
        !contacts.is_empty(),
        contacts.iter().all(|p| p.seeded),
        ok(confirmed(state, "contact").await)?,
    );
    let logo = judged(
        has_logo,
        has_logo && ok(seeded_setting(state, SiteSettings::GROUP, "logo_file").await)?,
        ok(confirmed(state, "logo").await)?,
    );
    // Always the owner's explicit word, whoever wrote the text.
    let privacy = judged(
        privacy_published,
        true,
        ok(confirmed(state, "privacy").await)?,
    );
    let first_post = if owner_post {
        (true, false)
    } else {
        judged(sample_post, true, ok(confirmed(state, "first_post").await)?)
    };

    let step = |key, (done, review): (bool, bool), href: String, skippable| Step {
        key,
        done,
        review,
        href,
        skippable,
        places: Vec::new(),
    };
    let mut steps = vec![
        step("name", name, SITE_SETTINGS.into(), false),
        step("contact", contact, editor(contact_page), false),
        step("logo", logo, SITE_SETTINGS.into(), false),
        step("privacy", privacy, editor(privacy_page), false),
    ];
    // A pack's providers and hours take bookings from the first minute, so
    // the owner is asked to check them. Not on a sample site.
    if !sample_site::is_sample(&state.config.data_dir)
        && state.modules.is_enabled(crate::booking::MODULE)
        && let (rules, seeded, providers) = booking_as_seeded(state).await.map_err(internal)?
        && (rules || providers)
    {
        steps.push(step(
            "booking_hours",
            // Providers with no hours: the step is open until some are set.
            judged(rules, seeded, ok(confirmed(state, "booking_hours").await)?),
            BOOKING_SETTINGS.into(),
            false,
        ));
    }
    // Shown while there is sample text, and as done on a site a pack built;
    // a site written by hand never sees it.
    let built_by_a_pack: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM site_page WHERE created_by = 'system')")
            .fetch_one(&state.pool)
            .await
            .map_err(|e| internal(e.into()))?;
    if !sample_site::is_sample(&state.config.data_dir) && (!places.is_empty() || built_by_a_pack) {
        let judged = judged(
            true,
            !places.is_empty(),
            ok(confirmed(state, "sample_text").await)?,
        );
        if judged.0 {
            places.clear();
        }
        let href = places
            .first()
            .map_or_else(|| SITE_SETTINGS.to_owned(), |p| p.href.clone());
        let mut s = step("sample_text", judged, href, false);
        s.places = places;
        steps.push(s);
    }
    // Without its own Bale bot the notifications screen has nothing to set up
    // yet, so the step could never be ticked: leave it out.
    if state.config.bale.is_some() {
        let linked = notify
            .bale_chat_id
            .as_deref()
            .is_some_and(|c| !c.is_empty());
        steps.push(step("bale", (linked, false), NOTIFY_SETTINGS.into(), false));
    } else {
        // #321: without its own bot the site still takes requests, and they
        // must reach someone. The one target the owner can set here is the
        // SMS mobile, so the step shows only where the site can send SMS.
        let alerts = crate::status::alerts(&state.pool, &state.config)
            .await
            .map_err(internal)?;
        if alerts.takes_requests && !state.config.sms.is_empty() {
            let heard = !alerts.unheard();
            steps.push(step(
                "alerts",
                (heard, false),
                NOTIFY_SETTINGS.into(),
                false,
            ));
        }
    }
    // #192: where the site can send SMS, the owner adds a phone to sign in
    // with a code. Done for whoever looks once their own phone is verified.
    if state.phone_codes.sms.configured() {
        let has_phone = karb_core::phone_signin::phone_of(&state.pool, &user.sub)
            .await
            .map_err(internal)?
            .is_some();
        steps.push(step("phone", (has_phone, false), "/account".into(), false));
    }
    steps.extend(first_product(state).await.map_err(internal)?);
    // A dentist's site is advertising under the Medical Council's directive
    // (28 Dey 1402): a permit comes before the address is given out. Only the
    // owner can say they hold it, so the step is a confirmation, shown first.
    let brain: Brain = state.settings.get_typed().await.map_err(internal)?;
    if brain.industry.as_str() == "دندانپزشکی" {
        let held = confirmed(state, "permit").await.map_err(internal)?;
        steps.insert(
            0,
            step("permit", (held, !held), "/settings/chrome".into(), false),
        );
    }
    // What only the owner knows, which a pack therefore never writes on a page.
    let facts = match brain.industry.as_str() {
        "رستوران و کافه" => Some("food_facts"),
        "صنایع دستی و کسب‌وکار خانگی" => Some("craft_facts"),
        _ => None,
    };
    if let Some(key) = facts {
        let written = confirmed(state, key).await.map_err(internal)?;
        steps.push(step(key, (written, !written), "/e/page".into(), false));
    }
    steps.extend(delivery_step(state).await.map_err(internal)?);
    let post_href = match (first_post.1, sample_post_id(state).await.map_err(internal)?) {
        (true, Some(id)) => format!("/e/post/{id}"),
        _ => NEW_POST.into(),
    };
    steps.push(step("first_post", first_post, post_href, true));
    Ok(steps)
}

/// A shop takes orders only with a delivery method and a way to pay (none is
/// on until the owner turns one on): the step is there while the shop is on,
/// done once both are, and leads to the one still missing.
async fn delivery_step(state: &AppState) -> anyhow::Result<Option<Step>> {
    if !state.modules.is_enabled("shop") {
        return Ok(None);
    }
    let (delivers, paid): (bool, bool) = sqlx::query_as(
        "SELECT \
           EXISTS (SELECT 1 FROM shop_shop_delivery_method \
             WHERE json_extract(data, '$.active') = 1), \
           EXISTS (SELECT 1 FROM shop_shop_settings \
             WHERE json_extract(data, '$.key') = 'site' \
               AND (json_extract(data, '$.on_delivery') = 1 \
                 OR json_extract(data, '$.card') = 1))",
    )
    .fetch_one(&state.pool)
    .await?;
    // Done, or with nothing to deliver by: the delivery methods.
    let href = if delivers && !paid {
        "/shop/settings"
    } else {
        "/shop/delivery"
    };
    Ok(Some(Step {
        key: "delivery",
        done: delivers && paid,
        review: false,
        href: href.into(),
        skippable: true,
        places: Vec::new(),
    }))
}

/// Whether the site has booking hours at all, whether any provider or any of
/// those hours is still as a pack wrote it, and whether it has a provider.
/// A direct call into the appointments module, which asks its own tables (a
/// hook the module declares would replace it). Only asked while booking is on,
/// which a build without the module never is: its answer there is "nothing".
#[cfg(feature = "appointments")]
async fn booking_as_seeded(state: &AppState) -> anyhow::Result<(bool, bool, bool)> {
    let mut conn = state.pool.acquire().await?;
    Ok(karb_module_appointments::hours_as_seeded(&mut conn).await?)
}

#[cfg(not(feature = "appointments"))]
async fn booking_as_seeded(_: &AppState) -> anyhow::Result<(bool, bool, bool)> {
    Ok((false, false, false))
}

/// On a site whose shop is on: done once a product of the owner's own is
/// published; a pack's sample does not count.
async fn first_product(state: &AppState) -> anyhow::Result<Option<Step>> {
    let on: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM site_modules WHERE module = 'shop' AND enabled = 1)",
    )
    .fetch_one(&state.pool)
    .await?;
    if !on {
        return Ok(None);
    }
    let done: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM shop_shop_product p
           LEFT JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
           WHERE json_extract(p.data, '$.published') = 1
             AND COALESCE(json_extract(c.data, '$.published'), 1) = 1
             AND COALESCE(p.updated_by, p.created_by) <> 'system')",
    )
    .fetch_one(&state.pool)
    .await?;
    Ok(Some(Step {
        key: "first_product",
        done,
        review: false,
        href: "/shop/products/new".into(),
        skippable: true,
        places: vec![],
    }))
}

/// The newest published post the system wrote: the sample to review.
async fn sample_post_id(state: &AppState) -> anyhow::Result<Option<String>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM site_post WHERE json_extract(data, '$.published') = 1 \
         AND COALESCE(updated_by, created_by) = 'system' ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .fetch_optional(&state.pool)
    .await?)
}
