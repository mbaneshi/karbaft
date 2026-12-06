//! Template rendering: the default theme is embedded in the binary; a theme
//! directory under the data dir can override any template or static file.

use minijinja::{Environment, Value};
use rust_embed::RustEmbed;
use std::path::{Component, Path, PathBuf};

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
