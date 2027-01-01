//! The renderer of the public side, with what the host alone knows handed in:
//! the words, a Portuguese day in words and whose name the site shows. The
//! templates and their filters are `karb-public`'s.

pub use karb_public::render::{Host, jalali_filter};
use minijinja::{Value, context};
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;

/// The server's own: `karb_words`, its dates and the installed brand.
pub const HOST: Host = Host {
    words: crate::wording::t,
    lang_of: crate::wording::lang_of,
    full_date: crate::dates::full_text,
    brand: brand_value,
};

/// [`karb_public::render::Renderer`], built with [`HOST`].
pub struct Renderer(karb_public::render::Renderer);

impl Renderer {
    pub fn new(theme_override: Option<PathBuf>) -> Renderer {
        Renderer::with_modules(theme_override, &[])
    }

    /// With the modules' templates (ADR 0026), added after the theme's.
    pub fn with_modules(
        theme_override: Option<PathBuf>,
        modules: &[(&'static str, &'static str)],
    ) -> Renderer {
        let renderer = karb_public::render::Renderer::with_modules(HOST, theme_override, modules);
        Renderer(renderer)
    }
}

impl Deref for Renderer {
    type Target = karb_public::render::Renderer;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Renderer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// `brand` as every template sees it.
fn brand_value() -> Value {
    let b = crate::brand::current();
    let credit = b.credit().map(|c| {
        context! { name => c.name.clone(), href => c.href.clone() }
    });
    context! {
        name => b.name(),
        local => b.local_name("fa"),
        credit => credit,
        touch_icon => b.has_touch_icon(),
    }
}
