//! The weight of a page as Rust renders it: the bytes of the HTML, CSS and
//! script, plus the stored sizes of the fonts, pictures and video it names.
//!
//! Weight never stops a visitor, so it only warns (FD-84). Gathering
//! ([`weigh`]) is apart from judging ([`judge`]): the place where a save
//! measures calls [`judge`], and nothing else decides.

use karb_core::jalali::persian_digits;
use karb_core::storage::media::pick;
use sqlx::SqlitePool;
use std::collections::{BTreeSet, HashMap};

/// The most a page may weigh before a save warns. A proposal: it waits for a
/// yes or another number.
pub const PAGE_BYTES: u64 = 1024 * 1024;

/// The most glass (blurred) surfaces a page may hold before a save warns. A
/// proposal.
pub const GLASS_SURFACES: u64 = 3;

/// The device pixels a picture is asked for: on a phone 390 wide it is shown
/// about 350 wide, two device pixels to each. `sizes` is not read.
const PHONE_PIXELS: u32 = 700;

/// The width `/media/{id}` sends when the address asks for none.
const ROUTE_PIXELS: u32 = 1280;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Html,
    Css,
    Script,
    Font,
    Picture,
    Video,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub kind: Kind,
    /// The address the page names it by; empty for what is written inline.
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, Default, Clone)]
pub struct Weight {
    pub parts: Vec<Part>,
    /// Addresses the page names whose size is not known, so not counted.
    pub unknown: Vec<String>,
    /// Blurred surfaces on the page, as whoever knows the page's format counts
    /// them: [`weigh`] sees none.
    pub glass_surfaces: u32,
}

impl Weight {
    pub fn total(&self) -> u64 {
        self.parts.iter().map(|p| p.bytes).sum()
    }
}

/// What is stored behind an address: its size, and its text for a stylesheet.
pub struct Stored {
    pub bytes: u64,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Refuse,
    Warn,
}

pub const PAGE_WEIGHT: &str = "page_weight";
pub const GLASS: &str = "glass_surfaces";

/// One measure a page does not meet. The shape proposed to whoever owns the
/// type beside the readability measure (`docs/operations/ui-engine/page-weight.md`);
/// this one gives way to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// What to change: here the address of a file the page names.
    pub at: Option<String>,
    /// Which measure.
    pub measured: &'static str,
    pub value: f64,
    pub limit: f64,
    /// The nearest value that passes, as the thing at `at` would write it; for
    /// weight, the most bytes that file may have. `None` when no value of it
    /// alone passes.
    pub nearest: Option<String>,
    pub level: Level,
}

/// Judge a saved page against the page as it was. A save that adds nothing is
/// not warned about what it did not add.
pub fn judge(before: Option<&Weight>, after: &Weight) -> Vec<Finding> {
    let mut findings = Vec::new();
    let found = after.total();
    if found > PAGE_BYTES && before.is_none_or(|b| found > b.total()) {
        let over = found - PAGE_BYTES;
        let part = to_change(after, over);
        findings.push(Finding {
            at: part.map(|p| p.name.clone()),
            measured: PAGE_WEIGHT,
            value: found as f64,
            limit: PAGE_BYTES as f64,
            nearest: part
                .and_then(|p| p.bytes.checked_sub(over))
                .map(|most| most.to_string()),
            level: Level::Warn,
        });
    }
    let glass = u64::from(after.glass_surfaces);
    if glass > GLASS_SURFACES && before.is_none_or(|b| after.glass_surfaces > b.glass_surfaces) {
        findings.push(Finding {
            at: None,
            measured: GLASS,
            value: glass as f64,
            limit: GLASS_SURFACES as f64,
            nearest: Some(GLASS_SURFACES.to_string()),
            level: Level::Warn,
        });
    }
    findings
}

/// The smallest file that alone brings the page under, else the largest. Only
/// what an owner chooses: the markup, style, script and what the theme ships
/// under `/static/` are ours.
fn to_change(page: &Weight, over: u64) -> Option<&Part> {
    let owned = || {
        page.parts
            .iter()
            .filter(|p| matches!(p.kind, Kind::Font | Kind::Picture | Kind::Video))
            .filter(|p| !p.name.starts_with("/static/"))
    };
    owned()
        .filter(|p| p.bytes >= over)
        .min_by_key(|p| p.bytes)
        .or_else(|| owned().max_by_key(|p| p.bytes))
}

/// The warning for one finding on `page`, in the owner's language (`fa`, `pt`,
/// else English): what is heavy, how heavy, and what to change.
pub fn warning(finding: &Finding, page: &Weight, lang: &str) -> String {
    let number = |n: u64| match lang {
        "fa" => persian_digits(&n.to_string()),
        _ => n.to_string(),
    };
    // Rounded up, so a page just over never reads as equal to the limit.
    let kib = |bytes: f64| number((bytes as u64).div_ceil(1024));
    if finding.measured == GLASS {
        let (n, max) = (number(finding.value as u64), number(finding.limit as u64));
        return match lang {
            "fa" => format!(
                "این صفحه {n} سطح شیشه‌ای دارد، بیشتر از {max}، و روی گوشی ارزان کند می‌شود. چند سطح را ساده کنید."
            ),
            "pt" => format!(
                "Esta página tem {n} superfícies de vidro, mais de {max}, e fica lenta num telemóvel barato. Torne algumas opacas."
            ),
            _ => format!(
                "This page has {n} glass surfaces, more than {max}, and will be slow on a cheap phone. Make some of them solid."
            ),
        };
    }
    let (total, max) = (kib(finding.value), kib(finding.limit));
    let mut text = match lang {
        "fa" => format!("این صفحه سنگین است: {total} کیلوبایت، بیشتر از {max}."),
        "pt" => format!("Esta página é pesada: {total} KB, mais de {max}."),
        _ => format!("This page is heavy: {total} KB, more than {max}."),
    };
    let Some(part) = page
        .parts
        .iter()
        .find(|p| Some(&p.name) == finding.at.as_ref())
    else {
        return text;
    };
    let (change, kind) = match (part.kind, lang) {
        (Kind::Video, "fa") => ("این ویدئو را کوتاه‌تر کنید یا بردارید", "ویدئو"),
        (Kind::Video, "pt") => ("Encurte ou retire este vídeo", "vídeo"),
        (Kind::Video, _) => ("Shorten or remove this video", "video"),
        (Kind::Font, "fa") => ("یک قلم کمتر به کار ببرید", "قلم"),
        (Kind::Font, "pt") => ("Use menos um tipo de letra", "letra"),
        (Kind::Font, _) => ("Use one typeface fewer", "font"),
        (_, "fa") => ("این عکس را کوچک‌تر کنید یا بردارید", "عکس"),
        (_, "pt") => ("Reduza ou retire esta imagem", "imagem"),
        (_, _) => ("Make this picture smaller or remove it", "picture"),
    };
    let (size, name) = (kib(part.bytes as f64), &part.name);
    text.push_str(&match lang {
        "fa" => format!(" {change} ({kind}، {size} کیلوبایت: {name})."),
        _ => format!(" {change} ({kind}, {size} KB: {name})."),
    });
    if finding.nearest.is_none() {
        text.push_str(match lang {
            "fa" => " این به‌تنهایی کافی نیست.",
            "pt" => " Só isto não chega.",
            _ => " That alone is not enough.",
        });
    }
    text
}

/// Weigh a rendered page. `stored` answers for an address the page names.
pub fn weigh(html: &str, stored: impl Fn(&str) -> Option<Stored>) -> Weight {
    let mut page = Gather {
        stored: &stored,
        seen: BTreeSet::new(),
        weight: Weight::default(),
    };
    let mut markup = html.len() as u64;
    let mut rest = html;
    // The first source of a `<video>` is the one a browser takes.
    let mut video_has_source = false;
    while let Some(open) = rest.find('<') {
        rest = &rest[open + 1..];
        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        let Some(end) = tag_end(rest) else { break };
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        let name = tag
            .split(|c: char| c.is_ascii_whitespace() || c == '/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match name.as_str() {
            "style" | "script" => {
                let close = format!("</{name}");
                let at = rest.find(&close).unwrap_or(rest.len());
                let body = &rest[..at];
                rest = &rest[at..];
                let data = attr(tag, "type").is_some_and(|t| t.ends_with("json"));
                if name == "style" {
                    markup -= body.len() as u64;
                    page.inline(Kind::Css, body.len());
                    page.styles(body);
                } else if let Some(src) = attr(tag, "src") {
                    page.named(Kind::Script, &src);
                } else if !data {
                    markup -= body.len() as u64;
                    page.inline(Kind::Script, body.len());
                }
            }
            "link" => {
                let rel = attr(tag, "rel").unwrap_or_default();
                let as_ = attr(tag, "as").unwrap_or_default();
                if let Some(href) = attr(tag, "href") {
                    if rel == "stylesheet" {
                        page.named(Kind::Css, &href);
                    } else if rel == "preload" && as_ == "font" {
                        page.named(Kind::Font, &href);
                    }
                }
            }
            "img" => {
                if let Some(url) = attr(tag, "srcset")
                    .and_then(|set| for_a_phone(&set))
                    .or_else(|| attr(tag, "src"))
                {
                    page.named(Kind::Picture, &url);
                }
            }
            "video" => {
                if let Some(poster) = attr(tag, "poster") {
                    page.named(Kind::Picture, &poster);
                }
                video_has_source = false;
                if let Some(src) = attr(tag, "src") {
                    page.named(Kind::Video, &src);
                    video_has_source = true;
                }
            }
            "source" => {
                // A `<source>` of a video has `src`; a picture's has `srcset`.
                if let Some(src) = attr(tag, "src")
                    && !video_has_source
                {
                    page.named(Kind::Video, &src);
                    video_has_source = true;
                }
            }
            _ => {
                if let Some(style) = attr(tag, "style") {
                    page.styles(&style);
                }
            }
        }
    }
    page.inline(Kind::Html, markup as usize);
    page.weight
}

/// [`weigh`], with the site's uploaded pictures (`/media/{id}?w=`) counted at
/// the stored size of the copy the media route would send. `stored` answers
/// for every other address.
pub async fn weigh_with_uploads(
    pool: &SqlitePool,
    html: &str,
    stored: impl Fn(&str) -> Option<Stored>,
) -> Result<Weight, sqlx::Error> {
    let mut uploads = HashMap::new();
    for url in weigh(html, &stored).unknown {
        if let Some(bytes) = upload_size(pool, &url).await? {
            uploads.insert(url, bytes);
        }
    }
    Ok(weigh(html, |url| match uploads.get(url) {
        Some(bytes) => Some(Stored {
            bytes: *bytes,
            text: None,
        }),
        None => stored(url),
    }))
}

/// The stored size behind `/media/{id}`: the same pick as the public route,
/// which serves only ready media, never a private file.
async fn upload_size(pool: &SqlitePool, url: &str) -> Result<Option<u64>, sqlx::Error> {
    let Some(rest) = url.strip_prefix("/media/") else {
        return Ok(None);
    };
    let (id, query) = rest.split_once('?').unwrap_or((rest, ""));
    let want = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("w="))
        .and_then(|w| w.parse().ok())
        .unwrap_or(ROUTE_PIXELS)
        .min(4096);
    let rows: Vec<(String, u32, i64)> = sqlx::query_as(
        "SELECT v.name, v.width, v.size_bytes FROM storage_variant v
         JOIN storage_object o ON o.id = v.object_id
         WHERE o.id = ? AND o.kind = 'media' AND o.state = 'ready'",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let names: Vec<(String, u32)> = rows.iter().map(|r| (r.0.clone(), r.1)).collect();
    Ok(pick(&names, want).and_then(|name| {
        rows.iter()
            .find(|r| r.0 == name)
            .and_then(|r| u64::try_from(r.2).ok())
    }))
}

struct Gather<'a, F> {
    stored: &'a F,
    seen: BTreeSet<String>,
    weight: Weight,
}

impl<F: Fn(&str) -> Option<Stored>> Gather<'_, F> {
    fn inline(&mut self, kind: Kind, bytes: usize) {
        self.weight.parts.push(Part {
            kind,
            name: String::new(),
            bytes: bytes as u64,
        });
    }

    /// Count an address once, however often the page names it.
    fn named(&mut self, kind: Kind, url: &str) {
        // Written into the page already (`data:`), or only a place in it.
        if url.is_empty() || url.starts_with("data:") || url.starts_with('#') {
            return;
        }
        if !self.seen.insert(url.to_owned()) {
            return;
        }
        let Some(found) = (self.stored)(url) else {
            self.weight.unknown.push(url.to_owned());
            return;
        };
        self.weight.parts.push(Part {
            kind,
            name: url.to_owned(),
            bytes: found.bytes,
        });
        if kind == Kind::Css
            && let Some(text) = found.text
        {
            self.styles(&text);
        }
    }

    /// The files a stylesheet names. Every face it declares is counted, so
    /// fonts are an upper bound.
    fn styles(&mut self, css: &str) {
        for after in css.split("url(").skip(1) {
            let Some((inside, _)) = after.split_once(')') else {
                continue;
            };
            let url = inside.trim().trim_matches(['"', '\'']);
            let path = url.split(['?', '#']).next().unwrap_or_default();
            let font = [".woff2", ".woff", ".ttf", ".otf"]
                .iter()
                .any(|end| path.ends_with(end));
            self.named(if font { Kind::Font } else { Kind::Picture }, url);
        }
    }
}

/// Where a tag ends: the first `>` outside a quoted value.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i),
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
    }
    None
}

/// The value of an attribute in the text of one tag, with `&amp;` and `&#x2f;`
/// read back, as the templates write addresses.
fn attr(tag: &str, wanted: &str) -> Option<String> {
    let mut rest = tag.trim_start_matches(|c: char| !c.is_ascii_whitespace());
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '/');
        if rest.is_empty() {
            return None;
        }
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len());
        let name = &rest[..end];
        rest = rest[end..].trim_start();
        let mut value = "";
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            match after.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let (v, tail) = after[1..].split_once(q)?;
                    (value, rest) = (v, tail);
                }
                _ => {
                    let at = after
                        .find(|c: char| c.is_ascii_whitespace())
                        .unwrap_or(after.len());
                    (value, rest) = after.split_at(at);
                }
            }
        }
        if name.eq_ignore_ascii_case(wanted) {
            return Some(value.replace("&#x2f;", "/").replace("&amp;", "&"));
        }
    }
}

/// From `a 320w, b 640w`: the smallest candidate that fills a phone, else the
/// largest.
fn for_a_phone(srcset: &str) -> Option<String> {
    let mut all: Vec<(u32, &str)> = srcset
        .split(',')
        .filter_map(|one| {
            let mut words = one.split_whitespace();
            let url = words.next()?;
            let width = words.next()?.strip_suffix('w')?.parse().ok()?;
            Some((width, url))
        })
        .collect();
    all.sort();
    all.iter()
        .find(|(width, _)| *width >= PHONE_PIXELS)
        .or(all.last())
        .map(|(_, url)| (*url).to_owned())
}
