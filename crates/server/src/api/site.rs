//! Facts about this site and this binary for the dashboard (signed-in):
//!
//! - `GET /v1/site/info` (S2): the site's name and its operator's name, so
//!   dashboard copy never hard-codes who runs the site.
//! - `GET /v1/version` (S4): the running version (what `ground --version`
//!   prints) and the build (the commit), for the frame's version indicator.

use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/site/info", get(info))
        .route("/version", get(version))
}

/// `GET /v1/site/info`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteInfo {
    /// The `site` settings group's name, as live.
    pub site_name: String,
    /// `[operator] name` from the site config (a neutral default if unset).
    pub operator_name: String,
    /// True when the site config has its own Bale bot (`[bale]`): only then
    /// can the owner link a chat for site notifications from this site.
    #[serde(default)]
    pub bale_bot: bool,
}

/// `GET /v1/version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    /// The release, e.g. `0.3.0` or `0.3.0-5-gabc1234` past a tag.
    pub version: String,
    /// The commit the binary was built from, or `unknown`.
    pub build: String,
}

/// The running binary's version, as `ground --version` reports it.
pub const VERSION: &str = env!("GROUND_VERSION");
/// The running binary's build id (see `build.rs`).
pub const BUILD: &str = env!("GROUND_BUILD");

async fn info(State(state): State<AppState>, CurrentUser(_): CurrentUser) -> Json<SiteInfo> {
    Json(SiteInfo {
        site_name: state.live.site().name.clone(),
        operator_name: state.config.operator.name.clone(),
        bale_bot: state.config.bale.is_some(),
    })
}

async fn version(CurrentUser(_): CurrentUser) -> Json<VersionInfo> {
    Json(VersionInfo {
        version: VERSION.to_owned(),
        build: BUILD.to_owned(),
    })
}
