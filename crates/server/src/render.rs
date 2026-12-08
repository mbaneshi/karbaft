//! Template rendering: the default theme is embedded in the binary; a theme
//! directory under the data dir can override any template or static file.

use minijinja::{Environment, Value};
use rust_embed::RustEmbed;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

#[derive(RustEmbed)]
#[folder = "../../themes/default/"]
struct DefaultTheme;

const FUEL: u64 = 50_000;
const FALLBACK_ERROR: &str = "<!doctype html><html lang=\"fa\" dir=\"rtl\"><meta charset=\"utf-8\"><title>خطا</title><h1>خطای داخلی</h1></html>";

pub struct Renderer {
    env: Environment<'static>,
    /// Embedded error page only (never the override), same fuel limit.
    error_env: Environment<'static>,
    theme_override: Option<PathBuf>,
}

impl Renderer {
    pub fn new(theme_override: Option<PathBuf>) -> Renderer {
        let theme_override = theme_override.filter(|d| d.is_dir());
        let mut env = Environment::new();
        env.set_fuel(Some(FUEL));
        load_templates(&mut env, theme_override.as_deref());
        env.add_filter("markdown", markdown_filter);
        env.add_filter("safe_url", crate::markdown::safe_href);
        env.add_function("icon", icon_function);
        let mut error_env = Environment::new();
        error_env.set_fuel(Some(FUEL));
        load_templates(&mut error_env, None);
        error_env.add_filter("markdown", markdown_filter);
        error_env.add_filter("safe_url", crate::markdown::safe_href);
        env.add_filter("safe_url", crate::markdown::safe_href);
        Renderer {
            env,
            error_env,
            theme_override,
        }
    }

    pub fn render(&self, name: &str, ctx: Value) -> Result<String, minijinja::Error> {
        self.env.get_template(name)?.render(ctx)
    }

    /// HTML for a 500 response. Never fails.
    pub fn render_error(&self) -> String {
        self.error_env
            .get_template("error.html")
            .and_then(|t| t.render(Value::UNDEFINED))
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, "error.html failed to render");
                FALLBACK_ERROR.to_owned()
            })
    }

    /// A theme static file as `(bytes, content_type)`; the override dir wins.
    pub fn static_file(&self, path: &str) -> Option<(Vec<u8>, String)> {
        let rel = Path::new(path);
        if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
            return None;
        }
        let mime = mime_guess::from_path(rel)
            .first_or_octet_stream()
            .to_string();
        if let Some(dir) = &self.theme_override
            && let Ok(bytes) = std::fs::read(dir.join("static").join(rel))
        {
            return Some((bytes, mime));
        }
        let key = format!("static/{}", rel.to_string_lossy());
        DefaultTheme::get(&key).map(|f| (f.data.into_owned(), mime))
    }
}

/// The sprite's symbols: id → mirrored in RTL. Read once from the embedded
/// `static/icons.svg` (generated from `design/icons/icons.json`).
fn sprite_symbols() -> &'static BTreeMap<String, bool> {
    static SYMBOLS: OnceLock<BTreeMap<String, bool>> = OnceLock::new();
    SYMBOLS.get_or_init(|| {
        let Some(f) = DefaultTheme::get("static/icons.svg") else {
            return BTreeMap::new();
        };
        let text = String::from_utf8_lossy(&f.data).into_owned();
        text.split("<symbol ")
            .skip(1)
            .filter_map(|tag| {
                let tag = &tag[..tag.find('>')?];
                let id = tag.split("id=\"").nth(1)?.split('"').next()?;
                Some((id.to_owned(), tag.contains("data-flip")))
            })
            .collect()
    })
}

/// `{{ icon("arrow-forward") }}`, `{{ icon("check-circle", weight="fill",
/// label="انجام شد") }}`: an inline `<svg>` using the shared sprite.
/// Decorative (hidden from assistive tech) unless `label` is given. An
/// unknown name or weight renders nothing and logs a warning.
fn icon_function(name: &str, kwargs: minijinja::value::Kwargs) -> Result<Value, minijinja::Error> {
    let weight: Option<String> = kwargs.get("weight")?;
    let label: Option<String> = kwargs.get("label")?;
    kwargs.assert_all_used()?;
    let id = match weight.as_deref() {
        None | Some("regular") => name.to_owned(),
        Some(w @ ("fill" | "duotone")) => format!("{name}-{w}"),
        Some(other) => {
            tracing::warn!(icon = name, weight = other, "unknown icon weight");
            return Ok(Value::from_safe_string(String::new()));
        }
    };
    let Some(flip) = sprite_symbols().get(&id) else {
        tracing::warn!(icon = %id, "unknown icon");
        return Ok(Value::from_safe_string(String::new()));
    };
    let class = if *flip { "icon icon-flip" } else { "icon" };
    let a11y = match label {
        Some(l) => format!("role=\"img\" aria-label=\"{}\"", minijinja::HtmlEscape(&l)),
        None => "aria-hidden=\"true\"".to_owned(),
    };
    Ok(Value::from_safe_string(format!(
        "<svg class=\"{class}\" width=\"1.25em\" height=\"1.25em\" {a11y} focusable=\"false\"><use href=\"/static/icons.svg#{id}\"></use></svg>"
    )))
}

/// `{{ text|markdown }}`: sanitised HTML, marked safe for autoescape.
fn markdown_filter(src: &str) -> Value {
    Value::from_safe_string(crate::markdown::markdown_to_html(src))
}

fn load_templates(env: &mut Environment<'static>, theme_override: Option<&Path>) {
    for file in DefaultTheme::iter() {
        let Some(name) = file.strip_suffix(".html").map(|_| file.to_string()) else {
            continue;
        };
        let source = override_source(theme_override, &name).or_else(|| {
            let f = DefaultTheme::get(&name)?;
            String::from_utf8(f.data.into_owned()).ok()
        });
        if let Some(src) = source
            && let Err(e) = env.add_template_owned(name.clone(), src)
        {
            tracing::error!(template = %name, error = %e, "template failed to compile");
        }
    }
}

fn override_source(dir: Option<&Path>, name: &str) -> Option<String> {
    std::fs::read_to_string(dir?.join(name)).ok()
}

#[cfg(test)]
mod icon_tests {
    use super::*;
    use minijinja::context;

    fn render(src: &str) -> String {
        let mut env = Environment::new();
        env.add_function("icon", icon_function);
        env.render_str(src, context! {}).unwrap()
    }

    #[test]
    fn the_sprite_has_every_icon_and_marks_mirrored_ones() {
        let s = sprite_symbols();
        for id in [
            "menu",
            "arrow-forward",
            "check-circle-fill",
            "empty-duotone",
        ] {
            assert!(s.contains_key(id), "{id}");
        }
        assert_eq!(s.get("arrow-forward"), Some(&true));
        assert_eq!(s.get("menu"), Some(&false));
    }

    #[test]
    fn icon_renders_a_sprite_reference() {
        let html = render(r#"{{ icon("arrow-forward") }}"#);
        assert!(
            html.contains(r##"<use href="/static/icons.svg#arrow-forward">"##),
            "{html}"
        );
        assert!(html.contains("aria-hidden=\"true\""));
        assert!(html.contains("icon-flip"));
        let html = render(r#"{{ icon("check-circle", weight="fill", label="<ok>") }}"#);
        assert!(html.contains("#check-circle-fill"), "{html}");
        assert!(
            html.contains("role=\"img\" aria-label=\"&lt;ok&gt;\""),
            "{html}"
        );
        assert_eq!(render(r#"{{ icon("nope") }}"#), "");
        assert_eq!(render(r#"{{ icon("menu", weight="bold") }}"#), "");
    }
}
