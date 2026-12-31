//! Facts about this site and this binary for the dashboard (signed-in):
//!
//! - `GET /v1/site/info` (S2): the site's name and its operator's name, so
//!   dashboard copy never hard-codes who runs the site.
//! - `GET /v1/version` (S4): the running version (what `karb --version`
//!   prints) and the build (the commit), for the frame's version indicator.

use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::{settings::languages::Languages, text::Lang};
use karb_docs::sandbox::Sandbox;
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
    /// The language the site is written in (`languages.base`): what visitors
    /// read, whatever language the dashboard is in.
    #[serde(default)]
    pub language: Lang,
    /// `[operator] name` from the site config (a neutral default if unset).
    pub operator_name: String,
    /// True when the site config has its own Bale bot (`[bale]`): only then
    /// can the owner link a chat for site notifications from this site.
    #[serde(default)]
    pub bale_bot: bool,
    /// True when this site is the control room (`[control_room]` in its
    /// config): only then does the dashboard show the fleet page.
    #[serde(default)]
    pub control_room: bool,
    /// True when the assistant can answer on this site right now: a model
    /// provider is configured and the site's `ai` setting lets a call
    /// through. The page editor opens on the chat only then.
    #[serde(default)]
    pub assistant: bool,
    /// True when this person may attach a document to a question: the
    /// assistant answers here, on the engine, documents are switched on and
    /// they may upload and read files.
    #[serde(default)]
    pub documents: bool,
    /// With `documents`: the largest file read now. It follows the memory
    /// that is free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_max_bytes: Option<usize>,
    /// The site's currency code (`IRR`, `EUR`): what every amount on its
    /// screens is counted in. The dashboard reads it once; until it is known
    /// it shows amounts without a unit and keeps money inputs off.
    #[serde(default)]
    pub currency: String,
    /// The site's IANA time zone from its config: which day it is there, for
    /// every signed-in person whatever they may read.
    #[serde(default)]
    pub timezone: String,
    /// The site's country from its config (ISO 3166-1, `IR`): never guessed
    /// from its zone or its language. A map of the site's own country needs it.
    #[serde(default)]
    pub country: String,
}

/// `GET /v1/version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    /// The release, e.g. `0.3.0` or `0.3.0-5-gabc1234` past a tag.
    pub version: String,
    /// The commit the binary was built from, or `unknown`.
    pub build: String,
}

/// The running binary's version, as `karb --version` reports it.
pub const VERSION: &str = env!("KARB_VERSION");
/// The running binary's build id (see `build.rs`).
pub const BUILD: &str = env!("KARB_BUILD");

async fn info(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<SiteInfo> {
    let assistant = state.agent.gate.has_provider() && state.agent.gate.check().await.is_ok();
    let documents = assistant && crate::api::agent::documents_offered(&state, &user).await;
    // A read that fails answers rial, what a site without the row is.
    let currency = match state.read_pool.acquire().await {
        Ok(mut conn) => karb_core::settings::currency_in(&mut conn)
            .await
            .unwrap_or(karb_core::money::Currency::IRR),
        Err(_) => karb_core::money::Currency::IRR,
    };
    Json(SiteInfo {
        currency: currency.code().to_owned(),
        timezone: state.config.timezone.clone(),
        country: <&'static str>::from(state.config.country).to_owned(),
        site_name: state.live.site().name.clone(),
        language: state
            .settings
            .get_typed::<Languages>()
            .await
            .unwrap_or_default()
            .base,
        operator_name: state.config.operator.name.clone(),
        bale_bot: state.config.bale.is_some(),
        control_room: state.config.control_room.is_some(),
        assistant,
        documents,
        document_max_bytes: documents.then(|| {
            let readers = *state.readers.get_or_init(Sandbox::this_program);
            readers.limits().max_input_bytes
        }),
    })
}

async fn version(CurrentUser(_): CurrentUser) -> Json<VersionInfo> {
    Json(VersionInfo {
        version: VERSION.to_owned(),
        build: BUILD.to_owned(),
    })
}
