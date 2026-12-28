//! The `/v1` API. Each module owns one route group and exposes
//! `pub fn routes() -> Router<AppState>`, with paths relative to `/v1`.
//!
//! **Adding a route group** (the registry seam, W0): create
//! `api/<feature>.rs` with its `routes()`, then add one `pub mod <feature>;`
//! line and one `<feature>::routes,` line to [`GROUPS`]. Nothing else in the
//! server changes. Bazdid and Daftar are registered already, with no routes
//! yet: their lanes only fill in their own files.

pub mod agent;
pub mod ai_usage;
pub mod analytics;
pub mod auth;
pub mod bazdid;
pub mod bot;
pub mod brief;
pub mod changesets;
pub mod colleagues;
pub mod commands;
pub mod compositions;
pub mod daftar;
pub mod end_users;
pub mod entities;
pub mod fleet;
pub mod inbound;
pub mod inbox;
#[cfg(feature = "mcp")]
pub mod keyed;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod modules;
pub mod offer_preview;
pub mod onboarding;
pub mod outbox;
pub mod overview;
#[cfg(feature = "mcp")]
pub mod partial;
pub mod plans;
pub mod reads;
pub mod settings;
pub mod site;
pub mod storage;
#[cfg(feature = "studio")]
pub mod studio;
pub mod theme;
pub mod translations;
pub mod views;
pub mod wallet;

use crate::app::AppState;
use axum::{Router, middleware};

/// Every `/v1` route group, merged in this order. Paths must not overlap.
const GROUPS: &[fn() -> Router<AppState>] = &[
    auth::routes,
    analytics::routes,
    agent::routes,
    changesets::routes,
    compositions::routes,
    settings::routes,
    commands::routes,
    modules::routes,
    entities::routes,
    reads::routes,
    crate::pay::api_routes,
    wallet::routes,
    outbox::routes,
    site::routes,
    bazdid::routes,
    daftar::routes,
    theme::routes,
    storage::routes,
    #[cfg(feature = "studio")]
    studio::routes,
    plans::routes,
    end_users::routes,
    bot::routes,
    ai_usage::routes,
    overview::routes,
    brief::routes,
    onboarding::routes,
    fleet::routes,
    translations::routes,
    inbox::routes,
    inbound::routes,
    views::routes,
    colleagues::routes,
    #[cfg(feature = "mcp")]
    mcp::routes,
    #[cfg(feature = "mcp")]
    keyed::routes,
    offer_preview::routes,
];

/// All `/v1` routes, behind the same-origin guard for mutations.
pub fn api_router() -> Router<AppState> {
    let v1 = GROUPS
        .iter()
        .fold(Router::new(), |router, group| router.merge(group()));
    Router::new().nest(
        "/v1",
        v1.layer(middleware::from_fn(crate::origin::same_origin)),
    )
}
