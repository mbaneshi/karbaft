//! The notice pages of a visitor's form, and the address of its thank-you note.

use crate::render::Renderer;
use karb_core::sdk::Lang;
use minijinja::{Value, context};

/// What a notice page says: its code, title and sentence.
pub struct Notice {
    pub code: &'static str,
    pub title: &'static str,
    pub message: &'static str,
}

/// A form that is closed or does not exist, in the site's base language.
pub fn closed_notice(base: Lang) -> Notice {
    let (title, message) = if base == Lang::Pt {
        (
            "Este formulário não está disponível",
            "Este formulário foi fechado ou não existe.",
        )
    } else {
        ("این فرم در دسترس نیست", "این فرم بسته شده یا وجود ندارد.")
    };
    Notice {
        code: "intake.closed",
        title,
        message,
    }
}

/// Too many sends, in the site's base language.
pub fn too_many_notice(base: Lang) -> Notice {
    let (title, message) = if base == Lang::Pt {
        (
            "Demasiadas tentativas",
            "Demasiadas tentativas; volte a tentar dentro de alguns minutos.",
        )
    } else {
        (
            "تلاش‌ها زیاد بود",
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
        )
    };
    Notice {
        code: "intake.rate_limited",
        title,
        message,
    }
}

/// `notice.html`: one notice on a page of its own.
pub fn notice_html(
    renderer: &Renderer,
    site: Value,
    theme: Value,
    said: Notice,
) -> Result<String, minijinja::Error> {
    let Notice {
        code,
        title,
        message,
    } = said;
    renderer.render(
        "notice.html",
        context! { site, theme, code, title, message },
    )
}

/// Back to the page (`/` for `home`), scrolled to the form's thank-you note.
/// `Page::check` keeps block ids to `[a-z0-9-]`, so the fragment needs no
/// encoding.
pub fn sent_address(slug: &str, block_id: &str, lang: Option<Lang>) -> String {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let path = match (slug, prefix.as_str()) {
        ("home", "") => "/".to_owned(),
        ("home", p) => p.to_owned(),
        (slug, p) => format!("{p}/{slug}"),
    };
    format!("{path}?sent=1#{block_id}")
}
