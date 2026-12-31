//! What a studio template takes from the site (#617): the saved name, logo
//! and theme, and the address the site is served at. The colours come from
//! the same derivation the public pages use, in its light mode.

use crate::{app::AppState, problem::Problem};
use axum::http::StatusCode;
use karb_core::{settings::site::SiteSettings, site::theme::FaceId};
use karb_files::Scope;
use karb_module_studio::{Brand, Composition, Face, Ground, Plate};
use karb_pages::settings::theme::ThemeGroup;
use karb_theme::{Mode, scale};

/// The largest stored logo read, and the side it is drawn from.
const LOGO_BYTES: u64 = 8 * 1024 * 1024;
const LOGO_SIDE: u32 = 320;

fn logo_refused() -> Problem {
    Problem::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "studio.render.logo",
        "the site's logo cannot be read as a picture",
    )
}

/// A logo as a small PNG.
fn small_png(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let small = reader.decode().ok()?.thumbnail(LOGO_SIDE, LOGO_SIDE);
    let mut png = std::io::Cursor::new(Vec::new());
    small.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

fn face(id: &str) -> Face {
    match id {
        "estedad" => Face::Estedad,
        "markazi" => Face::Markazi,
        "lalezar" => Face::Lalezar,
        _ => Face::Vazirmatn,
    }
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
            let png = tokio::task::spawn_blocking(move || small_png(bytes))
                .await
                .map_err(|e| Problem::internal(&e.into()))?;
            Some(png.ok_or_else(logo_refused)?)
        }
    };

    let pair = &scale::data().type_pairs[&scale::row_id(theme.type_pair)];
    let heading = face(
        theme
            .heading_face
            .as_ref()
            .map_or(pair.heading.as_str(), FaceId::as_str),
    );
    let body = face(
        theme
            .body_face
            .as_ref()
            .map_or(pair.body.as_str(), FaceId::as_str),
    );
    let heading_weight = match heading {
        Face::Lalezar => 400,
        Face::Markazi => 700,
        _ => pair.weight.as_str().parse().unwrap_or(800),
    };

    let derived = theme.derive_or_default();
    let tokens = &derived.modes[&Mode::Light];
    let color = |name: &str| tokens.colors[name].to_string();
    let ground = |bg: &str, ink: &str, title: &str, muted: &str, accent: &str| Ground {
        bg: color(bg),
        ink: color(ink),
        title: color(title),
        muted: color(muted),
        accent: color(accent),
    };
    let on_inverse = "color.text.on-inverse";
    let on_accent = "color.accent.on-accent";
    let address = state.config.base_url.host_str().unwrap_or_default();

    Ok(Brand {
        name: site.name,
        address: address.to_owned(),
        logo,
        heading,
        heading_weight,
        body,
        page: ground(
            "color.surface.page",
            "color.text.default",
            "color.text.brand",
            "color.text.muted",
            "color.accent.edge",
        ),
        primary: ground(
            "color.surface.inverse",
            on_inverse,
            on_inverse,
            on_inverse,
            "color.accent.default",
        ),
        accent: ground(
            "color.accent.default",
            on_accent,
            on_accent,
            on_accent,
            on_accent,
        ),
        plate: Plate {
            bg: color("color.surface.raised"),
            line: color("color.text.brand"),
            accent: color("color.accent.edge"),
            tint: color("color.surface.selected"),
        },
    })
}
