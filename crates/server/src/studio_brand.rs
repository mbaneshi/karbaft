//! What a studio template takes from the site (#617): the saved name, logo
//! and theme, and the address the site is served at. The colours come from
//! the same derivation the public pages use, in its light mode.

use crate::{app::AppState, problem::Problem};
use axum::http::StatusCode;
use karb_core::site::theme::FaceId;
use karb_files::Scope;
use karb_module_studio::{Brand, Composition, LOGO_BYTES, SiteLook, small_logo};
use karb_pages::settings::site::SiteSettings;
use karb_pages::settings::theme::ThemeGroup;
use karb_theme::{Mode, scale};

fn logo_refused() -> Problem {
    Problem::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "studio.render.logo",
        "the site's logo cannot be read as a picture",
    )
}

/// The site's look, or the neutral one for a composition that reads none.
pub async fn of(state: &AppState, composition: &Composition) -> Result<Brand, Problem> {
    if !composition.uses_template() {
        return Ok(Brand::default());
    }
    let internal = |e: anyhow::Error| Problem::internal(&e);
    let site = state
        .settings
        .get_typed::<SiteSettings>()
        .await
        .map_err(internal)?;
    let theme = state
        .settings
        .get_typed::<ThemeGroup>()
        .await
        .map_err(internal)?
        .0;

    let logo = match site.logo_file.as_deref().filter(|id| !id.is_empty()) {
        None => None,
        Some(id) => {
            let (_, bytes) = state
                .files
                .storage
                .read(id, Scope::All, LOGO_BYTES)
                .await
                .map_err(|_| logo_refused())?;
            let png = tokio::task::spawn_blocking(move || small_logo(bytes))
                .await
                .map_err(|e| Problem::internal(&e.into()))?;
            Some(png.ok_or_else(logo_refused)?)
        }
    };

    let pair = &scale::data().type_pairs[&scale::row_id(theme.type_pair)];
    let derived = theme.derive_or_default();
    let tokens = &derived.modes[&Mode::Light];
    let look = SiteLook {
        name: site.name,
        address: state
            .config
            .base_url
            .host_str()
            .unwrap_or_default()
            .to_owned(),
        logo,
        heading: theme
            .heading_face
            .as_ref()
            .map_or(pair.heading.as_str(), FaceId::as_str),
        body: theme
            .body_face
            .as_ref()
            .map_or(pair.body.as_str(), FaceId::as_str),
        weight: pair.weight.as_str(),
    };
    Ok(Brand::of_site(look, |name| tokens.colors[name].to_string()))
}
