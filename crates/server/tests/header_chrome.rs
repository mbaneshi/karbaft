//! The public header's call-to-action button (chrome settings
//! `header_cta_label` / `header_cta_href`): the two colours it draws with
//! are read from the page's own CSS, by the cascade, and held to WCAG AA
//! for every brand the repository ships, in both colour modes.
//! And the coloured edge under the header: one short pass, then it rests.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use karb_theme::settings::ThemeSettings;
use karb_theme::{Mode, PRESETS, Rgb, contrast, css_name, scale};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

#[path = "common/motion.rs"]
mod motion_check;
use motion_check::all_styles;

/// A throwaway password made at run time: nothing secret is written in the source.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    versions: std::sync::Mutex<std::collections::BTreeMap<&'static str, i64>>,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &test_password(), "admin")
            .await
            .unwrap(),
    );
    T {
        app,
        state,
        admin,
        versions: Default::default(),
        _dir: dir,
    }
}

impl T {
    async fn set(&self, group: &'static str, value: Value) {
        let version = {
            let mut v = self.versions.lock().unwrap();
            let at = v.entry(group).or_insert(0);
            *at += 1;
            *at - 1
        };
        let input = json!({"group": group, "value": value, "version": version});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .unwrap();
    }

    /// The header in `variant` with a button and a two-link menu.
    async fn set_header(&self, variant: &str) {
        self.set(
            "chrome",
            json!({"header_variant": variant,
                "menu": [{"label": "خدمات", "href": "/services"}, {"label": "تماس", "href": "/contact"}],
                "header_cta_label": "نوبت بگیرید", "header_cta_href": "/contact"}),
        )
        .await;
    }

    async fn get(&self, uri: &str) -> String {
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }
}

// ------------------------------------------------------------- the cascade
//
// A small reader for the CSS we emit, not a CSS engine: enough to say which
// declaration of a property wins for one element whose ancestors are known.
// A selector it cannot judge for that element is a panic, never a pass.

/// An element: its tag, its classes and whether it is the current page's link.
#[derive(Clone, Copy)]
struct El<'a> {
    tag: &'a str,
    classes: &'a [&'a str],
    current: bool,
}

type Spec = (u32, u32, u32);

fn add(a: Spec, b: Spec) -> Spec {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

/// Splits at `seps` outside brackets, parentheses and quotes.
fn split_top(s: &str, seps: &[char]) -> Vec<(Option<char>, String)> {
    let (mut out, mut cur, mut depth, mut quote, mut sep) =
        (vec![], String::new(), 0i32, None::<char>, None);
    for c in s.chars() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                }
                cur.push(c);
                continue;
            }
            None if c == '"' || c == '\'' => quote = Some(c),
            None => {}
        }
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 && seps.contains(&c) {
            out.push((sep, std::mem::take(&mut cur)));
            sep = Some(c);
        } else {
            cur.push(c);
        }
    }
    out.push((sep, cur));
    out
}

/// One compound selector's parts: `a`, `.btn`, `[x]`, `:hover`, `:not(..)`, `::before`.
fn parts(compound: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (Vec::<String>::new(), String::new(), 0i32);
    let chars: Vec<char> = compound.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let starts = depth == 0
            && (c == '.' || c == '#' || c == '[' || (c == ':' && (i == 0 || chars[i - 1] != ':')));
        if starts && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A complex selector as compounds, right to left, each with the
/// combinator on its left.
fn compounds(selector: &str) -> Vec<(char, String)> {
    let spaced = selector
        .trim()
        .replace(" > ", ">")
        .replace(" + ", "+")
        .replace(" ~ ", "~");
    let mut out: Vec<(char, String)> = split_top(&spaced, &[' ', '>', '+', '~'])
        .into_iter()
        .filter(|(_, s)| !s.is_empty())
        .map(|(sep, s)| (sep.unwrap_or(' '), s))
        .collect();
    out.reverse();
    out
}

/// The specificity of a selector list's most specific selector.
fn list_specificity(list: &str) -> Spec {
    split_top(list, &[','])
        .iter()
        .map(|(_, s)| {
            compounds(s)
                .iter()
                .fold((0, 0, 0), |acc, (_, c)| add(acc, compound_specificity(c)))
        })
        .max()
        .unwrap_or((0, 0, 0))
}

fn compound_specificity(compound: &str) -> Spec {
    parts(compound).iter().fold((0, 0, 0), |acc, p| {
        let one = if p.starts_with("::") {
            (0, 0, 1)
        } else if p.starts_with('#') {
            (1, 0, 0)
        } else if p.starts_with('.') || p.starts_with('[') {
            (0, 1, 0)
        } else if let Some(pseudo) = p.strip_prefix(':') {
            match pseudo.split_once('(') {
                Some(("where", _)) => (0, 0, 0),
                Some(("not" | "is" | "has", args)) => list_specificity(args.trim_end_matches(')')),
                _ => (0, 1, 0),
            }
        } else if p == "*" {
            (0, 0, 0)
        } else {
            (0, 0, 1)
        };
        add(acc, one)
    })
}

/// Whether `compound` selects `el` at rest (not hovered, focused or
/// pressed). `strict` is for the element itself: every part must be judged.
/// An ancestor is judged by tag, class and id alone: its attributes and
/// states (`html[data-look]`, `:root:not(..)`, `body:has(..)`) may hold.
fn selects(compound: &str, el: El, strict: bool, whole: &str) -> bool {
    for p in parts(compound) {
        let ok = if p.starts_with("::") {
            false
        } else if let Some(class) = p.strip_prefix('.') {
            el.classes.contains(&class)
        } else if p.starts_with('#') {
            false
        } else if !strict && (p.starts_with('[') || p.starts_with(':')) {
            true
        } else if let Some(attr) = p.strip_prefix('[') {
            // The button carries `class`, `href` and, when current, `aria-current="page"`.
            let name = attr
                .split(['=', '~', '|', '^', '$', '*', ']'])
                .next()
                .unwrap();
            match (name, p.as_str()) {
                (
                    "aria-current",
                    "[aria-current=\"page\"]" | "[aria-current='page']" | "[aria-current]",
                ) => el.current,
                ("aria-current" | "class" | "href", _) => {
                    panic!("cannot judge {p} for the header button in: {whole}")
                }
                _ => false,
            }
        } else if let Some(pseudo) = p.strip_prefix(':') {
            match pseudo.split_once('(') {
                None => match pseudo {
                    "hover" | "focus" | "focus-visible" | "focus-within" | "active" => false,
                    "link" | "any-link" => el.tag == "a",
                    "root" => el.tag == "html",
                    // Its place among its siblings is not modelled: it may hold.
                    "first-child" | "last-child" | "only-child" | "first-of-type"
                    | "last-of-type" => true,
                    _ => panic!("cannot judge {p} for the header button in: {whole}"),
                },
                Some((f @ ("not" | "is" | "where"), args)) => {
                    let any = split_top(args.trim_end_matches(')'), &[','])
                        .iter()
                        .any(|(_, s)| selects(s.trim(), el, strict, whole));
                    if f == "not" { !any } else { any }
                }
                Some((f, _)) if f.starts_with("nth-") => true,
                Some(_) => panic!("cannot judge {p} for the header button in: {whole}"),
            }
        } else {
            p == "*" || p == el.tag
        };
        if !ok {
            return false;
        }
    }
    true
}

/// Whether `selector` selects the last element of `chain` (outermost first).
fn matches(selector: &str, chain: &[El]) -> bool {
    let cs = compounds(selector);
    let (el, ancestors) = chain.split_last().unwrap();
    if !selects(&cs[0].1, *el, true, selector) {
        return false;
    }
    let mut left = ancestors.len();
    for (i, (_, compound)) in cs.iter().enumerate().skip(1) {
        let combinator = cs[i - 1].0;
        // Siblings are not modelled: one that the compound selects may exist.
        if combinator == '+' || combinator == '~' {
            continue;
        }
        match (0..left)
            .rev()
            .find(|&j| selects(compound, ancestors[j], false, selector))
        {
            Some(j) => left = j,
            None => return false,
        }
    }
    true
}

/// Every style rule of `css` as (selector list, declarations), in order;
/// rules inside `@media` / `@supports` count, `@keyframes` and `@font-face`
/// bodies do not.
fn rules(css: &str) -> Vec<(String, String)> {
    let mut clean = String::new();
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        clean.push_str(&rest[..at]);
        rest = rest[at..]
            .find("*/")
            .map_or("", |end| &rest[at + end + 2..]);
    }
    clean.push_str(rest);
    let (mut out, mut prelude, mut skip, mut body) = (vec![], String::new(), 0u32, None::<String>);
    for c in clean.chars() {
        if skip > 0 {
            match c {
                '{' => skip += 1,
                '}' => skip -= 1,
                _ => {}
            }
            continue;
        }
        match (c, &mut body) {
            ('{', None) => {
                let p = prelude.trim().to_owned();
                prelude.clear();
                if p.starts_with("@keyframes") || p.starts_with("@font-face") {
                    skip = 1;
                } else if !p.starts_with('@') {
                    out.push((p, String::new()));
                    body = Some(String::new());
                }
            }
            ('{', Some(_)) => panic!("a nested rule in: {}", out.last().unwrap().0),
            ('}', Some(b)) => {
                out.last_mut().unwrap().1 = std::mem::take(b);
                body = None;
            }
            ('}' | ';', None) => prelude.clear(),
            (c, Some(b)) => b.push(c),
            (c, None) => prelude.push(c),
        }
    }
    out
}

/// The value the cascade gives `el` (the last of `chain`) for the first of
/// `props` that any matching rule declares, and the selector that set it.
fn winner(css: &str, chain: &[El], props: &[&str]) -> (String, String) {
    let mut best: Option<((bool, Spec, usize), String, String)> = None;
    for (order, (list, body)) in rules(css).iter().enumerate() {
        for (_, selector) in split_top(list, &[',']) {
            let selector = selector.trim();
            if selector.is_empty() || !matches(selector, chain) {
                continue;
            }
            let spec = compounds(selector)
                .iter()
                .fold((0, 0, 0), |acc, (_, c)| add(acc, compound_specificity(c)));
            for (_, decl) in split_top(body, &[';']) {
                let Some((prop, value)) = decl.split_once(':') else {
                    continue;
                };
                if !props.contains(&prop.trim()) {
                    continue;
                }
                let value = value.trim();
                let important = value.ends_with("!important");
                let key = (important, spec, order);
                if best.as_ref().is_none_or(|(k, ..)| key >= *k) {
                    let value = value.trim_end_matches("!important").trim();
                    best = Some((key, value.to_owned(), selector.to_owned()));
                }
            }
        }
    }
    let (_, value, selector) =
        best.unwrap_or_else(|| panic!("no rule sets {props:?} for the header button"));
    (value, selector)
}

/// `var(--color-x-y)` → `--color-x-y`; anything else is not one token.
fn token(value: &str, what: &str) -> String {
    value
        .strip_prefix("var(")
        .and_then(|v| v.strip_suffix(')'))
        .filter(|v| v.starts_with("--") && !v.contains(','))
        .unwrap_or_else(|| panic!("{what} is not one token: {value}"))
        .to_owned()
}

/// The header button's ancestors and itself, per header variant.
fn button_chain<'a>(variant: &str, current: bool) -> Vec<El<'a>> {
    let el = |tag, classes, current| El {
        tag,
        classes,
        current,
    };
    let mut chain = vec![el("html", &[][..], false), el("body", &[], false)];
    if variant == "centered" {
        chain.push(el("nav", &["site-nav", "site-nav-centered"], false));
        chain.push(el("div", &["site-menu"], false));
        chain.push(el("a", &["btn"], current));
    } else {
        chain.push(el("nav", &["site-nav"], false));
        chain.push(el("a", &["btn", "nav-cta"], current));
    }
    chain
}

/// The tokens the header button's label and fill resolve to on `html`'s CSS.
fn button_tokens(html: &str, variant: &str, current: bool) -> (String, String) {
    let css = all_styles(html);
    let chain = button_chain(variant, current);
    let (text, _) = winner(&css, &chain, &["color"]);
    let (fill, _) = winner(&css, &chain, &["background", "background-color"]);
    (
        token(&text, "the header button's colour"),
        token(&fill, "the header button's background"),
    )
}

/// Every brand the repository ships, as theme settings: the default theme,
/// the built-in presets, the packs' themes and directions, and the
/// conformance brands of the browser suite.
fn shipped_brands() -> Vec<(String, ThemeSettings)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let read = |path: String| -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")),
        )
        .unwrap()
    };
    let parse = |name: String, v: &Value| -> (String, ThemeSettings) {
        let t = serde_json::from_value(ThemeSettings::upgrade_value(v.clone()))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        (name, t)
    };
    let mut out = vec![("default".to_owned(), ThemeSettings::default())];
    let stored = serde_json::to_value(ThemeSettings::default()).unwrap();
    for p in PRESETS {
        let mut v = stored.clone();
        v["preset"] = json!(p.id);
        out.push(parse(format!("preset {}", p.id), &v));
    }
    let mut packs: Vec<_> = std::fs::read_dir(format!("{root}/packs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").exists())
        .collect();
    packs.sort();
    assert!(packs.len() >= 9, "{packs:?}");
    for dir in packs {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pack = read(format!("{}/pack.json", dir.display()));
        out.push(parse(format!("pack {name}"), &pack["theme"]));
        for (i, d) in pack["directions"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            out.push(parse(format!("pack {name} direction {i}"), &d["theme"]));
        }
    }
    let brands = read(format!("{root}/web/dashboard/e2e-site/brands.json"));
    for (name, b) in brands.as_object().unwrap() {
        if b.get("theme").is_some() {
            out.push(parse(format!("brand {name}"), &b["theme"]));
        }
    }
    out
}

#[test]
fn the_cascade_reader_picks_the_winning_declaration() {
    let chain = button_chain("bar", false);
    let css = "a{color:red}.btn,button{background:var(--f);color:var(--on)}\
        .site-nav a{color:var(--menu)}@media (min-width:1px){.x .btn{color:blue}}\
        .site-nav a:not(.brand,.btn):hover,.site-nav a[aria-current=\"page\"]{color:var(--brand)}\
        .btn:hover{color:green}.site-nav a::before{color:pink}@keyframes k{to{color:black}}";
    assert_eq!(winner(css, &chain, &["color"]).0, "var(--menu)");
    assert_eq!(
        winner(css, &chain, &["background", "background-color"]).0,
        "var(--f)"
    );
    let current = button_chain("bar", true);
    assert_eq!(winner(css, &current, &["color"]).0, "var(--brand)");
    let fixed = format!("{css}.site-nav a.btn{{color:var(--on)}}");
    for chain in [&chain, &current, &button_chain("centered", true)] {
        assert_eq!(winner(&fixed, chain, &["color"]).0, "var(--on)");
    }
    // A later rule of the same weight wins; a heavier earlier one holds.
    assert_eq!(
        winner(
            &format!("{fixed}html .site-nav .btn{{color:var(--z)}}"),
            &chain,
            &["color"]
        )
        .0,
        "var(--z)"
    );
    assert_eq!(
        winner(
            &format!("{fixed}.site-nav .btn{{color:var(--z)}}"),
            &chain,
            &["color"]
        )
        .0,
        "var(--on)"
    );
}

/// The header button is a filled button: in both header variants, under
/// every look, and whether or not it links to the current page, its label
/// is `accent.on-accent` on a fill of `accent.default`, never the menu
/// links' colour.
#[tokio::test]
async fn the_header_button_draws_with_the_accent_pair_under_every_look() {
    let t = setup().await;
    let looks: Vec<&str> = karb_theme::scale::looks()
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    assert!(looks.len() >= 10, "{looks:?}");
    let mut theme = serde_json::to_value(ThemeSettings::default()).unwrap();
    for variant in ["bar", "centered"] {
        t.set_header(variant).await;
        for look in &looks {
            theme["look"] = json!(look);
            t.set("theme", theme.clone()).await;
            let html = t.get("/").await;
            assert!(html.contains(">نوبت بگیرید</a>"), "{variant} {look}");
            for current in [false, true] {
                let (text, fill) = button_tokens(&html, variant, current);
                let at = format!("{variant} {look} current={current}");
                assert_eq!(text, "--color-accent-on-accent", "{at}");
                assert_eq!(fill, "--color-accent-default", "{at}");
                assert_ne!(text, "--color-text-default", "{at}");
            }
        }
    }
}

/// WCAG AA for text (4.5:1) between the two tokens the header button
/// resolves to, as each shipped brand derives them, in light and in dark.
#[tokio::test]
async fn the_header_button_label_meets_aa_on_every_shipped_brand_in_both_modes() {
    let t = setup().await;
    t.set_header("bar").await;
    let brands = shipped_brands();
    assert!(brands.len() >= 20, "{}", brands.len());
    let mut checked = 0;
    for (name, theme) in &brands {
        t.set("theme", serde_json::to_value(theme).unwrap()).await;
        let (text, fill) = button_tokens(&t.get("/").await, "bar", false);
        let derived = theme.derive().unwrap_or_else(|e| panic!("{name}: {e}"));
        for mode in Mode::ALL {
            let colour = |var: &str| {
                derived.modes[&mode]
                    .colors
                    .iter()
                    .find(|(k, _)| css_name(k) == var)
                    .map(|(_, c)| *c)
                    .unwrap_or_else(|| panic!("{name}: {var} is not a derived colour"))
            };
            let (fg, bg) = (colour(&text), colour(&fill));
            let ratio = contrast(fg, bg);
            assert!(
                ratio >= 4.5,
                "{name} {}: {text} {fg} on {fill} {bg} = {ratio:.2}",
                mode.name()
            );
            checked += 1;
        }
    }
    assert_eq!(checked, brands.len() * 2);
}

/// The storefront package keeps its own pair: its look, appended after the
/// engine's CSS as its build does, still gives the header button the white
/// label it had on its own fill.
#[tokio::test]
async fn the_storefront_look_keeps_its_white_header_button_label() {
    let t = setup().await;
    t.set_header("bar").await;
    let look = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../themes/storefront/css/look.css"
    ))
    .unwrap();
    let css = format!("{}{look}", all_styles(&t.get("/").await));
    for current in [false, true] {
        let chain = button_chain("bar", current);
        assert_eq!(
            winner(&css, &chain, &["color"]).0,
            "#fff",
            "current: {current}"
        );
        assert_eq!(
            winner(&css, &chain, &["background", "background-color"]).0,
            "var(--orange)",
            "current: {current}"
        );
    }
    // The white label meets AA on that fill, as this look sets it; the look
    // has one set of colours for both modes.
    let fill = look
        .split("--orange:")
        .nth(1)
        .and_then(|v| v.split([';', '}']).next())
        .and_then(|v| Rgb::parse(v.trim()))
        .expect("the look's --orange");
    let ratio = contrast(Rgb(255, 255, 255), fill);
    assert!(ratio >= 4.5, "white on {fill} = {ratio:.2}");
}

/// The coloured edge under the header makes one pass and rests: within 4
/// seconds at the default motion choice and within 5 at the largest value a
/// site may set for the motion step its duration follows; it holds its last
/// frame, which is its first (the gradient is three header-widths wide and
/// repeats, and `300%` moves it by six); under `prefers-reduced-motion:
/// reduce`, and with a site's motion off, it does not move.
#[tokio::test]
async fn the_header_edge_makes_one_pass_within_five_seconds() {
    let t = setup().await;
    let css = all_styles(&t.get("/").await);
    let edge: Vec<String> = rules(&css)
        .into_iter()
        .filter(|(selector, _)| selector == ".site-nav::after")
        .map(|(_, body)| body)
        .collect();
    let declared = |body: &str, prop: &str| -> Option<String> {
        split_top(body, &[';']).iter().find_map(|(_, d)| {
            let (p, v) = d.split_once(':')?;
            (p.trim() == prop).then(|| v.trim().to_owned())
        })
    };
    // Two rules: the edge itself, then the reduced-motion one.
    assert_eq!(edge.len(), 2, "{edge:?}");
    let animation = declared(&edge[0], "animation").expect("the edge is animated");
    let multiplier: f64 = animation
        .strip_prefix("site-edge calc(var(--motion-base) * ")
        .and_then(|rest| rest.strip_suffix(") linear 1 forwards"))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("one pass that holds its last frame: {animation}"));

    let range = scale::range("motion", "base").expect("the step a site may set");
    assert_eq!(range.unit.as_deref(), Some("ms"));
    assert!(
        range.max * multiplier <= 5000.0,
        "{}",
        range.max * multiplier
    );
    assert!(range.min >= 0.0);
    let shortest = range.min * multiplier;
    assert!(shortest <= 4000.0, "{shortest}");
    // The default motion choice, as the page carries it.
    let default_ms: f64 = css
        .split("--motion-base:")
        .nth(1)
        .and_then(|v| v.split("ms").next())
        .and_then(|v| v.trim().parse().ok())
        .expect("the page's --motion-base");
    assert!(
        default_ms * multiplier <= 4000.0,
        "{}",
        default_ms * multiplier
    );

    assert_eq!(
        css.matches("site-edge").count(),
        2,
        "one use, one @keyframes"
    );
    assert_eq!(
        declared(&edge[0], "background-size").as_deref(),
        Some("300% 100%")
    );
    assert!(css.contains("@keyframes site-edge { to { background-position: 300% 0; } }"));

    assert_eq!(declared(&edge[1], "animation").as_deref(), Some("none"));
    let gate = "@media (prefers-reduced-motion: reduce) {";
    let reduced = &css[css.find(gate).expect("the reduced-motion block")..];
    let reduced = &reduced[..reduced.find("\n}").unwrap()];
    assert!(reduced.contains(".site-nav::after { animation: none; }"));

    let mut theme = serde_json::to_value(karb_theme::settings::ThemeSettings::default()).unwrap();
    theme["motion"] = json!("none");
    t.set("theme", theme).await;
    let still = all_styles(&t.get("/").await);
    assert!(still.contains("--motion-base:0ms"), "a site's motion off");
}
