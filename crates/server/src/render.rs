//! Template rendering: the default theme is embedded in the binary; a theme
//! directory under the data dir can override any template or static file.

use minijinja::{Environment, Value, context};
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
    sample: bool,
}

impl Renderer {
    pub fn new(theme_override: Option<PathBuf>) -> Renderer {
        Renderer::with_modules(theme_override, &[])
    }

    /// With the modules' templates (ADR 0026), added after the theme's; a
    /// file of the same name in the override dir (`shop/product.html`) wins.
    pub fn with_modules(
        theme_override: Option<PathBuf>,
        modules: &[(&'static str, &'static str)],
    ) -> Renderer {
        let theme_override = theme_override.filter(|d| d.is_dir());
        let mut env = Environment::new();
        env.set_fuel(Some(FUEL));
        load_templates(&mut env, theme_override.as_deref());
        for (name, source) in modules {
            let src = override_source(theme_override.as_deref(), name)
                .unwrap_or_else(|| (*source).to_owned());
            if let Err(e) = env.add_template_owned(*name, src) {
                tracing::error!(template = %name, error = %e, "module template failed to compile");
            }
        }
        // Money is whole rials (ADR 0003); pages show toman in Persian digits.
        env.add_filter("toman", toman_filter);
        env.add_filter("fa_digits", fa_digits_filter);
        env.add_filter("markdown", markdown_filter);
        env.add_filter("safe_url", safe_url_filter);
        env.add_filter("picture", picture_filter);
        env.add_function("icon", icon_function);
        env.add_function("t", wording_function);
        env.add_function("drawing", drawing_function);
        env.add_filter("jalali", jalali_filter);
        env.add_filter("pt_date", |s: &str| crate::dates::full_text(s));
        env.add_global("brand", brand_value());
        env.add_filter("day", day_filter);
        env.add_filter("iso_day", iso_day_filter);
        env.add_filter("summary", summary_filter);
        env.add_filter("without_excerpt", without_excerpt_filter);
        let mut error_env = Environment::new();
        error_env.set_fuel(Some(FUEL));
        load_templates(&mut error_env, None);
        error_env.add_filter("markdown", markdown_filter);
        error_env.add_filter("safe_url", safe_url_filter);
        error_env.add_filter("picture", picture_filter);
        env.add_filter("safe_url", safe_url_filter);
        error_env.add_global("brand", brand_value());
        Renderer {
            env,
            error_env,
            theme_override,
            sample: false,
        }
    }

    /// Every page says this is a sample site.
    pub fn mark_sample(&mut self) {
        self.sample = true;
        self.env.add_global("sample_site", true);
        self.error_env.add_global("sample_site", true);
    }

    /// Whether the site is a sample ([`crate::sample_site`]).
    pub fn is_sample(&self) -> bool {
        self.sample
    }

    pub fn render(&self, name: &str, ctx: Value) -> Result<String, minijinja::Error> {
        self.env.get_template(name)?.render(ctx)
    }

    /// HTML for a 500 response. Never fails.
    pub fn render_error(&self) -> String {
        self.render_error_in("fa")
    }

    /// [`Renderer::render_error`] in a site's language.
    pub fn render_error_in(&self, lang: &str) -> String {
        self.error_env
            .get_template("error.html")
            .and_then(|t| t.render(minijinja::context! { lang }))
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

/// The generated drawings (`static/drawings.json`, from `design/drawings/`):
/// name → (view box, inner markup).
fn drawings() -> &'static BTreeMap<String, (String, String)> {
    static DRAWINGS: OnceLock<BTreeMap<String, (String, String)>> = OnceLock::new();
    DRAWINGS.get_or_init(|| {
        let all: serde_json::Value = DefaultTheme::get("static/drawings.json")
            .and_then(|f| serde_json::from_slice(&f.data).ok())
            .unwrap_or_default();
        let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
        all.as_object()
            .into_iter()
            .flatten()
            .map(|(name, d)| (name.clone(), (text(&d["viewBox"]), text(&d["body"]))))
            .collect()
    })
}

/// `{{ drawing("tooth", label=.., start="load") }}`: the drawing written into
/// the page, so it takes the site's colours. Decorative unless `label` is
/// given; an unknown name renders nothing and logs a warning.
fn drawing_function(
    name: &str,
    kwargs: minijinja::value::Kwargs,
) -> Result<Value, minijinja::Error> {
    let label: Option<String> = kwargs.get("label")?;
    let start: Option<String> = kwargs.get("start")?;
    let pace: Option<String> = kwargs.get("pace")?;
    kwargs.assert_all_used()?;
    let Some((view_box, body)) = drawings().get(name) else {
        tracing::warn!(drawing = name, "unknown drawing");
        return Ok(Value::from_safe_string(String::new()));
    };
    // Unset: the stylesheet reads it by the section the drawing stands in.
    let start = match start.as_deref() {
        Some("load") => "load",
        Some("view") => "view",
        _ => "auto",
    };
    let pace = if pace.as_deref() == Some("brisk") {
        "brisk"
    } else {
        "calm"
    };
    let a11y = match label {
        Some(l) => format!("role=\"img\" aria-label=\"{}\"", minijinja::HtmlEscape(&l)),
        None => "aria-hidden=\"true\"".to_owned(),
    };
    Ok(Value::from_safe_string(format!(
        "<svg class=\"drawing\" viewBox=\"{view_box}\" data-start=\"{start}\" data-pace=\"{pace}\" {a11y} focusable=\"false\">{body}</svg>"
    )))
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

const JALALI_MONTHS: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

/// Gregorian → Jalali (the arithmetic algorithm valid for 1–3000 AD).
pub(crate) fn to_jalali(gy: i64, gm: i64, gd: i64) -> (i64, i64, i64) {
    const G_D_M: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let gy2 = if gm > 2 { gy + 1 } else { gy };
    let mut days = 355_666 + 365 * gy + (gy2 + 3) / 4 - (gy2 + 99) / 100
        + (gy2 + 399) / 400
        + gd
        + G_D_M[(gm - 1) as usize];
    let mut jy = -1595 + 33 * (days / 12_053);
    days %= 12_053;
    jy += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        jy += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let (jm, jd) = if days < 186 {
        (1 + days / 31, 1 + days % 31)
    } else {
        (7 + (days - 186) / 30, 1 + (days - 186) % 30)
    };
    (jy, jm, jd)
}

fn persian_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32(0x06F0 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// `{{ "2026-12-08T…"|jalali }}` → `۱۷ آذر ۱۴۰۵`. Anything that does not
/// start `YYYY-MM-DD` is returned unchanged.
pub(crate) fn jalali_filter(s: &str) -> String {
    let part = |r: std::ops::Range<usize>| s.get(r).and_then(|p| p.parse::<i64>().ok());
    let ok = s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-';
    match (ok, part(0..4), part(5..7), part(8..10)) {
        (true, Some(y), Some(m @ 1..=12), Some(d @ 1..=31)) => {
            let (jy, jm, jd) = to_jalali(y, m, d);
            persian_digits(&format!("{jd} {} {jy}", JALALI_MONTHS[(jm - 1) as usize]))
        }
        _ => s.to_owned(),
    }
}

const EN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const AR_MONTHS: [&str; 12] = [
    "يناير",
    "فبراير",
    "مارس",
    "أبريل",
    "مايو",
    "يونيو",
    "يوليو",
    "أغسطس",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];

/// `{{ post.published_at|day }}`: the day in the page's language: Jalali on a
/// Persian page, "26 Nov 2026" in English, the Arabic month name in Arabic, the
/// Portuguese long date in Portuguese. An instant is read in the site's zone.
fn day_filter(state: &minijinja::State, s: &str) -> String {
    day_in(&page_lang(state), &local_day(site_zone(state), s))
}

/// `{{ post.published_at|iso_day }}`: the same day as `|day`, `YYYY-MM-DD`,
/// for a `datetime` attribute.
fn iso_day_filter(state: &minijinja::State, s: &str) -> String {
    local_day(site_zone(state), s).chars().take(10).collect()
}

/// The zone the page's context names (`site.tz`).
fn site_zone(state: &minijinja::State) -> chrono_tz::Tz {
    state
        .lookup("site")
        .and_then(|v| v.get_attr("tz").ok())
        .and_then(|v| v.as_str().and_then(|t| t.parse().ok()))
        .unwrap_or(chrono_tz::Asia::Tehran)
}

/// The day of an instant in `tz`, `YYYY-MM-DD`. A time without a zone is UTC,
/// as the feed reads it; anything else (a bare day is a day already) stays as
/// it is.
pub(crate) fn local_day(tz: chrono_tz::Tz, s: &str) -> String {
    let at = chrono::DateTime::parse_from_rfc3339(s)
        .map(|t| t.to_utc())
        .or_else(|_| s.parse::<chrono::NaiveDateTime>().map(|t| t.and_utc()));
    match at {
        Ok(at) => at.with_timezone(&tz).format("%Y-%m-%d").to_string(),
        Err(_) => s.to_owned(),
    }
}

fn day_in(lang: &str, s: &str) -> String {
    let months = match lang {
        "en" => &EN_MONTHS,
        "ar" => &AR_MONTHS,
        "pt" => return crate::dates::full_text(s),
        _ => return jalali_filter(s),
    };
    let part = |r: std::ops::Range<usize>| s.get(r).and_then(|p| p.parse::<usize>().ok());
    let ok = s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-';
    match (ok, part(0..4), part(5..7), part(8..10)) {
        (true, Some(y), Some(m @ 1..=12), Some(d @ 1..=31)) => {
            format!("{d} {} {y}", months[m - 1])
        }
        _ => s.to_owned(),
    }
}

/// `{{ post.body|summary }}`: the excerpt line when the body has one, else
/// the start of its first paragraph, as plain text; empty when neither.
fn summary_filter(body: &str) -> String {
    crate::posts_source::excerpt_of(body)
        .unwrap_or_else(|| crate::markdown::first_paragraph(body, 200))
}

/// `{{ post.body|without_excerpt }}`: the body without a first line that
/// begins with the excerpt mark: that line is for the lists, not the article.
fn without_excerpt_filter(body: &str) -> String {
    let (first, rest) = body.split_once('\n').unwrap_or((body, ""));
    let marked = first.trim().starts_with("<!--excerpt:");
    if marked { rest } else { body }.to_owned()
}

/// `{{ href|safe_url }}`: the allow-listed link (empty when refused),
/// escaped for a quoted attribute. Unlike autoescape it leaves `/` alone,
/// so `/about` stays `/about` in the markup.
fn safe_url_filter(url: &str) -> Value {
    let href = crate::markdown::safe_href(url);
    let mut out = String::with_capacity(href.len());
    for c in href.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    Value::from_safe_string(out)
}

/// The widths a page offers the browser for an uploaded picture: the media
/// route's own (`/media/{id}?w=`).
const PICTURE_WIDTHS: [u32; 3] = [320, 640, 1280];

/// How wide each kind of place draws a picture: the one rule for every
/// template. The page is at most 72rem, stacks under 40rem or 48rem, and
/// keeps about 1.25rem at each side of a phone.
fn picture_sizes(slot: &str) -> &'static str {
    match slot {
        // Half of a split from the tablet up.
        "half" => "(min-width: 48rem) 36rem, calc(100vw - 2.5rem)",
        // One of a before and after pair.
        "pair" => "(min-width: 40rem) 36rem, calc(100vw - 2.5rem)",
        // Inside a card of a grid, which has its own padding.
        "card" => "(min-width: 40rem) 36rem, calc(100vw - 4rem)",
        // A tile of a gallery grid, and of its scrolling strip.
        "tile" => "(min-width: 40rem) 24rem, calc(100vw - 2.5rem)",
        "strip" => "(min-width: 24rem) 18rem, 80vw",
        // The storefront's photo cards: one, two, then four across.
        "shelf" => "(min-width: 64rem) 18rem, (min-width: 40rem) 36rem, calc(100vw - 2.5rem)",
        "avatar" => "4.5rem",
        _ => "(min-width: 75rem) 72rem, calc(100vw - 2.5rem)",
    }
}

/// `{{ src|picture("card") }}`: the `srcset` and `sizes` of an uploaded
/// picture, with a leading space; empty for any other address, and for one
/// that already asks for a width.
fn picture_filter(url: &str, slot: &str) -> Value {
    let uploaded = url.strip_prefix("/media/").is_some_and(|id| {
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    if !uploaded {
        return Value::from_safe_string(String::new());
    }
    let set = PICTURE_WIDTHS
        .map(|w| format!("{url}?w={w} {w}w"))
        .join(", ");
    Value::from_safe_string(format!(
        " srcset=\"{set}\" sizes=\"{}\"",
        picture_sizes(slot)
    ))
}

/// `{{ text|markdown }}`: sanitised HTML, marked safe for autoescape.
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
mod jalali_tests {
    use super::*;

    #[test]
    fn converts_known_dates() {
        assert_eq!(to_jalali(2026, 12, 8), (1405, 9, 17));
        assert_eq!(to_jalali(2024, 3, 20), (1403, 1, 1));
        assert_eq!(to_jalali(2025, 3, 20), (1403, 12, 30));
        assert_eq!(jalali_filter("2026-12-08T10:00:00Z"), "۱۷ آذر ۱۴۰۵");
        assert_eq!(jalali_filter("نامعلوم"), "نامعلوم");
    }

    #[test]
    fn a_day_follows_the_page_language() {
        let at = "2026-11-26T09:00:00Z";
        assert_eq!(day_in("en", at), "26 Nov 2026");
        assert_eq!(day_in("ar", at), "26 نوفمبر 2026");
        assert_eq!(day_in("fa", at), jalali_filter(at));
        assert_eq!(day_in("en", "soon"), "soon");
    }

    #[test]
    fn an_instant_is_the_day_of_its_zone() {
        let (tehran, lisbon) = (chrono_tz::Asia::Tehran, chrono_tz::Europe::Lisbon);
        for (tz, at, day) in [
            (tehran, "2026-12-27T21:00:00Z", "2026-12-28"),
            (tehran, "2026-12-27T20:29:59.999Z", "2026-12-27"),
            (tehran, "2026-12-27T21:00:00", "2026-12-28"),
            (tehran, "2026-12-27", "2026-12-27"),
            (lisbon, "2026-12-27T23:30:00Z", "2026-12-27"),
            (lisbon, "2026-07-14T23:30:00Z", "2026-07-15"),
            (tehran, "soon", "soon"),
        ] {
            assert_eq!(local_day(tz, at), day, "{at} in {tz}");
        }
    }

    #[test]
    fn only_a_first_line_that_begins_with_the_mark_is_dropped() {
        assert_eq!(without_excerpt_filter("<!--excerpt: a -->\nBody"), "Body");
        assert_eq!(without_excerpt_filter(" <!--excerpt: a -->"), "");
        for kept in [
            "Write <!--excerpt: a --> first.\nBody",
            "Body\n<!--excerpt: a -->",
            "",
        ] {
            assert_eq!(without_excerpt_filter(kept), kept);
        }
    }

    #[test]
    fn a_summary_is_the_excerpt_line_or_the_first_paragraph() {
        assert_eq!(summary_filter("<!--excerpt: Short. -->\nBody"), "Short.");
        assert_eq!(
            summary_filter("# Title\n\nThe **first** [paragraph](/a)\ngoes on.\n\nSecond."),
            "The first paragraph goes on."
        );
        assert_eq!(summary_filter("- only\n- a list"), "");
        let long = "word ".repeat(100);
        let cut = summary_filter(&long);
        assert!(cut.ends_with('…') && cut.chars().count() <= 201, "{cut}");
    }
}

/// `t("key")`: the theme's fixed wording in the page's language (`site.lang`;
/// Persian when a template has none).
/// The page's language code (`fa` when the context has none).
fn page_lang(state: &minijinja::State) -> String {
    state
        .lookup("site")
        .and_then(|s| s.get_attr("lang").ok())
        .map(|v| v.to_string())
        .filter(|l| !l.is_empty() && l != "undefined")
        .unwrap_or_else(|| "fa".to_owned())
}

/// `{{ rial|toman }}`: Persian digits and «تومان» on Persian pages, Latin
/// digits with commas and `Toman` on the others.
fn toman_filter(state: &minijinja::State, rial: i64) -> String {
    // A site whose currency is not rial (`site.currency`, written by
    // public.rs): the number is minor units of that currency, shown in major
    // units with the language's own separators.
    let currency = state
        .lookup("site")
        .and_then(|s| s.get_attr("currency").ok())
        .and_then(|v| v.to_string().parse::<karb_core::money::Currency>().ok())
        .filter(|c| *c != karb_core::money::Currency::IRR);
    if let Some(currency) = currency {
        use karb_core::text::Lang;
        let lang = match page_lang(state).as_str() {
            "fa" => Lang::Fa,
            "ar" => Lang::Ar,
            "pt" => Lang::Pt,
            _ => Lang::En,
        };
        return karb_core::money::display(karb_core::money::Money::new(rial, currency), lang);
    }
    match page_lang(state).as_str() {
        "fa" => crate::plans::toman(rial),
        lang => {
            let n = (rial / 10).to_string();
            let mut out = String::new();
            for (i, c) in n.chars().enumerate() {
                if i > 0 && (n.len() - i).is_multiple_of(3) {
                    out.push(',');
                }
                out.push(c);
            }
            format!("{out} {}", if lang == "ar" { "تومان" } else { "Toman" })
        }
    }
}

/// `{{ v|fa_digits }}`: Persian digits on Persian pages, unchanged elsewhere.
fn fa_digits_filter(state: &minijinja::State, v: Value) -> String {
    if page_lang(state) == "fa" {
        crate::plans::fa_digits(&v.to_string())
    } else {
        v.to_string()
    }
}

fn wording_function(state: &minijinja::State, key: &str) -> String {
    let code = state
        .lookup("site")
        .and_then(|s| s.get_attr("lang").ok())
        .map(|v| v.to_string())
        .unwrap_or_default();
    crate::wording::t(crate::wording::lang_of(&code), key).to_owned()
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

#[cfg(test)]
mod picture_tests {
    use super::picture_filter;

    #[test]
    fn only_an_uploaded_picture_offers_widths() {
        let got = picture_filter("/media/01A", "avatar").to_string();
        let want = r#" srcset="/media/01A?w=320 320w, /media/01A?w=640 640w, /media/01A?w=1280 1280w" sizes="4.5rem""#;
        assert_eq!(got, want);
        for other in [
            "",
            "/media/",
            "/media/01A?w=640",
            "/static/a.svg",
            "https://example.com/a.jpg",
            "/media/a\"b",
        ] {
            assert_eq!(picture_filter(other, "full").to_string(), "", "{other}");
        }
    }
}
