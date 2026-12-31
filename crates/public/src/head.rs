//! The head tags of one public page, and where they go in its HTML. Pure:
//! no database and no request, so every rule is a unit test.

use serde_json::{Value, json};

/// What the owner set for one address (`seo_meta`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Meta {
    pub title: String,
    pub description: String,
    /// Id of a stored media file.
    pub image: String,
    pub noindex: bool,
    /// A site path; empty = this address.
    pub canonical: String,
    /// `service` or `none`; empty = automatic.
    pub kind: String,
    /// The owner's JSON-LD objects, served as they are; replaces the
    /// generated ones.
    pub jsonld: Vec<Value>,
}

/// The site-wide row (`seo_site`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Site {
    /// Defaults (canonical, Open Graph, JSON-LD) on every address.
    pub defaults: bool,
    pub name: String,
    pub logo: String,
    pub phone: String,
    pub address: String,
    pub same_as: Vec<String>,
    pub seal_image: String,
    pub seal_link: String,
}

/// A post at `/blog/<slug>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub published: String,
    pub modified: String,
}

#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// The matching key of the request path (`/` for home).
    pub path: String,
    /// `https://example.ir`, no trailing slash.
    pub origin: String,
    pub meta: Option<Meta>,
    pub site: Option<Site>,
    pub tags: Vec<(String, String)>,
    pub post: Option<Post>,
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// A JSON value for a `<script>`: `<`, `>` and `&` are escaped so no string
/// can close the tag.
fn json_script(v: &Value) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    s.replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

fn between<'a>(html: &'a str, open: &str, close: &str) -> Option<(usize, usize, &'a str)> {
    let start = html.find(open)? + open.len();
    let end = start + html[start..].find(close)?;
    Some((start, end, &html[start..end]))
}

/// The `content` of `<meta name="description" content="...">`, and the span
/// of the whole tag.
fn description_tag(html: &str) -> Option<(usize, usize, String)> {
    let at = html.find("<meta name=\"description\"")?;
    let end = at + html[at..].find('>')? + 1;
    let tag = &html[at..end];
    let (_, _, content) = between(tag, "content=\"", "\"")?;
    Some((at, end, unescape(content)))
}

fn abs(origin: &str, path: &str) -> String {
    format!("{origin}{path}")
}

fn image_url(origin: &str, id: &str) -> String {
    let id = id.strip_prefix("/media/").unwrap_or(id);
    format!("{origin}/media/{id}?w=1200")
}

/// `html` with the owner's title and description in place and the extra head
/// tags before `</head>`; the trust seal goes before `</body>`. Unchanged
/// when nothing applies.
pub fn apply(html: &str, f: &Facts) -> String {
    let defaults = f.site.as_ref().is_some_and(|s| s.defaults);
    let meta = f.meta.as_ref();
    if !defaults
        && meta.is_none()
        && f.tags.is_empty()
        && f.site.as_ref().is_none_or(|s| s.seal_image.is_empty())
    {
        return html.to_owned();
    }
    let mut out = html.to_owned();

    // Title: the owner's wins over the template's.
    if let Some(m) = meta.filter(|m| !m.title.is_empty())
        && let Some((start, end, _)) = between(&out, "<title>", "</title>")
    {
        out.replace_range(start..end, &escape(&m.title));
    }
    let title = between(&out, "<title>", "</title>")
        .map(|(_, _, t)| unescape(t))
        .unwrap_or_default();

    // Description: the owner's wins, then the page's, then none.
    let existing = description_tag(&out);
    let description = match (meta.map(|m| m.description.as_str()), &existing) {
        (Some(d), _) if !d.is_empty() => d.to_owned(),
        (_, Some((_, _, d))) => d.clone(),
        _ => String::new(),
    };
    if let Some(m) = meta.filter(|m| !m.description.is_empty()) {
        let tag = format!(
            "<meta name=\"description\" content=\"{}\">",
            escape(&m.description)
        );
        match existing {
            Some((a, b, _)) => out.replace_range(a..b, &tag),
            None => {
                if let Some(at) = out.find("</title>") {
                    out.insert_str(at + "</title>".len(), &format!("\n{tag}"));
                }
            }
        }
    }

    let mut head = String::new();
    for (name, content) in &f.tags {
        head += &format!(
            "<meta name=\"{}\" content=\"{}\">\n",
            escape(name),
            escape(content)
        );
    }
    if meta.is_some_and(|m| m.noindex) {
        head += "<meta name=\"robots\" content=\"noindex\">\n";
    }
    if defaults || meta.is_some() {
        let url = match meta.map(|m| m.canonical.as_str()).filter(|c| !c.is_empty()) {
            // A full address is kept exactly (a moved site's home canonical
            // may have no trailing slash), but only on this site's own host.
            Some(c) if c.starts_with("https://") || c.starts_with("http://") => {
                if c == f.origin || c.starts_with(&format!("{}/", f.origin)) {
                    c.to_owned()
                } else {
                    abs(&f.origin, &f.path)
                }
            }
            Some(c) => abs(&f.origin, c),
            None => abs(&f.origin, &f.path),
        };
        if !out.contains("rel=\"canonical\"") {
            head += &format!("<link rel=\"canonical\" href=\"{}\">\n", escape(&url));
        }
        let page_url = abs(&f.origin, &f.path);
        let site_name = f.site.as_ref().map_or("", |s| s.name.as_str());
        let og_type = if f.post.is_some() {
            "article"
        } else {
            "website"
        };
        let image_id = meta
            .map(|m| m.image.as_str())
            .filter(|i| !i.is_empty())
            .or_else(|| {
                f.site
                    .as_ref()
                    .map(|s| s.logo.as_str())
                    .filter(|i| !i.is_empty())
            });
        let image = image_id.map(|i| image_url(&f.origin, i));
        let mut og = vec![
            ("og:title", title.clone()),
            ("og:type", og_type.to_owned()),
            ("og:url", page_url),
        ];
        if !description.is_empty() {
            og.push(("og:description", description.clone()));
        }
        if !site_name.is_empty() {
            og.push(("og:site_name", site_name.to_owned()));
        }
        if let Some(i) = &image {
            og.push(("og:image", i.clone()));
        }
        for (k, v) in og {
            head += &format!("<meta property=\"{k}\" content=\"{}\">\n", escape(&v));
        }
        let card = if image.is_some() {
            "summary_large_image"
        } else {
            "summary"
        };
        head += &format!("<meta name=\"twitter:card\" content=\"{card}\">\n");
        let own: Vec<Value> = meta.map(|m| m.jsonld.clone()).unwrap_or_default();
        let lds = if own.is_empty() {
            json_ld(f, &title, &description, image.as_deref())
                .into_iter()
                .collect()
        } else {
            own
        };
        for ld in lds {
            head += &format!(
                "<script type=\"application/ld+json\">{}</script>\n",
                json_script(&ld)
            );
        }
    }
    if !head.is_empty()
        && let Some(at) = out.find("</head>")
    {
        out.insert_str(at, &head);
    }
    if let Some(s) = f.site.as_ref().filter(|s| !s.seal_image.is_empty())
        && let Some(at) = out.find("</body>")
    {
        let img = format!(
            "<img src=\"/media/{}?w=240\" alt=\"\" height=\"60\">",
            escape(
                s.seal_image
                    .strip_prefix("/media/")
                    .unwrap_or(&s.seal_image)
            )
        );
        let seal = if s.seal_link.is_empty() {
            format!("<div class=\"trust-seal\">{img}</div>\n")
        } else {
            format!(
                "<div class=\"trust-seal\"><a href=\"{}\" rel=\"noopener\">{img}</a></div>\n",
                escape(&s.seal_link)
            )
        };
        out.insert_str(at, &seal);
    }
    out
}

fn organization(f: &Facts) -> Option<Value> {
    let s = f.site.as_ref().filter(|s| !s.name.is_empty())?;
    let mut o = json!({"@type": "Organization", "name": s.name, "url": f.origin});
    if !s.logo.is_empty() {
        o["logo"] = json!(image_url(&f.origin, &s.logo));
    }
    if !s.phone.is_empty() {
        o["telephone"] = json!(s.phone);
    }
    if !s.address.is_empty() {
        o["address"] = json!({"@type": "PostalAddress", "streetAddress": s.address});
    }
    if !s.same_as.is_empty() {
        o["sameAs"] = json!(s.same_as);
    }
    Some(o)
}

fn json_ld(f: &Facts, title: &str, description: &str, image: Option<&str>) -> Option<Value> {
    let kind = f.meta.as_ref().map_or("", |m| m.kind.as_str());
    if kind == "none" {
        return None;
    }
    let url = abs(&f.origin, &f.path);
    let mut v = if kind == "service" {
        let mut v = json!({"@type": "Service", "name": title, "url": url});
        if !description.is_empty() {
            v["description"] = json!(description);
        }
        if let Some(o) = organization(f) {
            v["provider"] = o;
        }
        v
    } else if let Some(p) = &f.post {
        let mut v = json!({"@type": "Article", "headline": title, "mainEntityOfPage": url,
            "datePublished": p.published, "dateModified": p.modified});
        if let Some(i) = image {
            v["image"] = json!(i);
        }
        if let Some(o) = organization(f) {
            v["publisher"] = o;
        }
        v
    } else if f.path == "/" {
        organization(f)?
    } else {
        return None;
    };
    v["@context"] = json!("https://schema.org");
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<!doctype html><html><head><title>About · Shop</title>\n<meta name=\"description\" content=\"Tagline\">\n</head><body><p>x</p></body></html>";

    fn facts(path: &str) -> Facts {
        Facts {
            path: path.into(),
            origin: "https://shop.example".into(),
            ..Facts::default()
        }
    }
    fn site() -> Site {
        Site {
            defaults: true,
            name: "Shop".into(),
            ..Site::default()
        }
    }

    #[test]
    fn nothing_set_means_the_page_is_unchanged() {
        assert_eq!(apply(PAGE, &facts("/about")), PAGE);
        let mut f = facts("/about");
        f.site = Some(Site {
            defaults: false,
            name: "Shop".into(),
            ..Site::default()
        });
        assert_eq!(apply(PAGE, &f), PAGE, "defaults are opt-in");
    }

    #[test]
    fn defaults_add_canonical_og_and_twitter_without_touching_title() {
        let mut f = facts("/about");
        f.site = Some(site());
        let out = apply(PAGE, &f);
        assert!(out.contains("<title>About · Shop</title>"));
        assert!(out.contains("<link rel=\"canonical\" href=\"https://shop.example/about\">"));
        assert!(out.contains("<meta property=\"og:title\" content=\"About · Shop\">"));
        assert!(out.contains("<meta property=\"og:description\" content=\"Tagline\">"));
        assert!(out.contains("<meta property=\"og:url\" content=\"https://shop.example/about\">"));
        assert!(out.contains("twitter:card\" content=\"summary\""));
        assert!(
            !out.contains("application/ld+json"),
            "no JSON-LD for a plain page"
        );
    }

    #[test]
    fn an_owner_row_replaces_title_and_description() {
        let mut f = facts("/about");
        f.meta = Some(Meta {
            title: "درباره ما & تیم".into(),
            description: "توضیح \"تازه\"".into(),
            ..Meta::default()
        });
        let out = apply(PAGE, &f);
        assert!(out.contains("<title>درباره ما &amp; تیم</title>"));
        assert!(out.contains("<meta name=\"description\" content=\"توضیح &quot;تازه&quot;\">"));
        assert!(!out.contains("Tagline"));
        assert!(out.contains("og:title\" content=\"درباره ما &amp; تیم\""));
    }

    #[test]
    fn a_page_without_a_description_gets_one_from_the_row() {
        let html = "<html><head><title>T</title>\n</head><body></body></html>";
        let mut f = facts("/x");
        f.meta = Some(Meta {
            description: "D".into(),
            ..Meta::default()
        });
        assert!(
            apply(html, &f).contains("<title>T</title>\n<meta name=\"description\" content=\"D\">")
        );
    }

    #[test]
    fn the_language_layers_canonical_is_never_doubled() {
        let html = "<html><head><title>T</title><link rel=\"canonical\" href=\"https://a/\"></head><body></body></html>";
        let mut f = facts("/x");
        f.site = Some(site());
        assert_eq!(apply(html, &f).matches("rel=\"canonical\"").count(), 1);
    }

    #[test]
    fn canonical_override_and_noindex() {
        let mut f = facts("/old-copy");
        f.meta = Some(Meta {
            canonical: "/original".into(),
            noindex: true,
            ..Meta::default()
        });
        let out = apply(PAGE, &f);
        assert!(out.contains("<link rel=\"canonical\" href=\"https://shop.example/original\">"));
        assert!(out.contains("<meta name=\"robots\" content=\"noindex\">"));
    }

    #[test]
    fn verification_tags_are_escaped_and_always_present() {
        let mut f = facts("/");
        f.tags = vec![("google-site-verification".into(), "a\"b<c".into())];
        let out = apply(PAGE, &f);
        assert!(out.contains("<meta name=\"google-site-verification\" content=\"a&quot;b&lt;c\">"));
    }

    #[test]
    fn home_gets_organization_and_a_post_gets_article() {
        let mut f = facts("/");
        f.site = Some(Site {
            phone: "021".into(),
            same_as: vec!["https://instagram.com/shop".into()],
            logo: "L1".into(),
            ..site()
        });
        let out = apply(PAGE, &f);
        let ld = out
            .split("application/ld+json\">")
            .nth(1)
            .unwrap()
            .split("</script>")
            .next()
            .unwrap();
        let v: Value = serde_json::from_str(ld).unwrap();
        assert_eq!(v["@type"], "Organization");
        assert_eq!(v["telephone"], "021");
        assert_eq!(v["logo"], "https://shop.example/media/L1?w=1200");
        assert_eq!(
            image_url("https://shop.example", "/media/L1"),
            "https://shop.example/media/L1?w=1200"
        );
        assert_eq!(v["sameAs"][0], "https://instagram.com/shop");

        let mut p = facts("/blog/hello");
        p.site = Some(site());
        p.post = Some(Post {
            published: "2026-12-01".into(),
            modified: "2026-12-02".into(),
        });
        let out = apply(PAGE, &p);
        let ld = out
            .split("application/ld+json\">")
            .nth(1)
            .unwrap()
            .split("</script>")
            .next()
            .unwrap();
        let v: Value = serde_json::from_str(ld).unwrap();
        assert_eq!(v["@type"], "Article");
        assert_eq!(v["datePublished"], "2026-12-01");
        assert_eq!(v["headline"], "About · Shop");
        assert!(out.contains("og:type\" content=\"article\""));
    }

    #[test]
    fn json_ld_cannot_close_its_script_tag() {
        let mut f = facts("/svc");
        f.site = Some(Site {
            name: "</script><b>x".into(),
            ..site()
        });
        f.meta = Some(Meta {
            kind: "service".into(),
            description: "a </script> b & c".into(),
            ..Meta::default()
        });
        let out = apply(PAGE, &f);
        let ld = out
            .split("application/ld+json\">")
            .nth(1)
            .unwrap()
            .split("</script>")
            .next()
            .unwrap();
        let v: Value = serde_json::from_str(ld).expect("still valid JSON");
        assert_eq!(v["@type"], "Service");
        assert_eq!(v["provider"]["name"], "</script><b>x");
        assert_eq!(out.matches("</script>").count(), 1);
    }

    #[test]
    fn the_owners_json_ld_replaces_the_generated_one_and_cannot_close_the_tag() {
        let mut f = facts("/about");
        f.site = Some(site());
        f.meta = Some(Meta {
            jsonld: vec![
                json!({"@context": "https://schema.org", "@type": "Dentist", "name": "</script>x"}),
                json!({"@type": "Person", "name": "ب"}),
            ],
            ..Meta::default()
        });
        let out = apply(PAGE, &f);
        assert_eq!(out.matches("application/ld+json").count(), 2);
        assert_eq!(
            out.matches("</script>").count(),
            2,
            "only the two closing tags"
        );
        assert!(out.contains("\"@type\":\"Dentist\""));
        assert!(!out.contains("Organization"));
    }

    #[test]
    fn a_full_canonical_is_kept_exactly_on_the_own_host_only() {
        let mut f = facts("/");
        f.meta = Some(Meta {
            canonical: "https://shop.example".into(),
            ..Meta::default()
        });
        assert!(apply(PAGE, &f).contains("<link rel=\"canonical\" href=\"https://shop.example\">"));
        f.meta = Some(Meta {
            canonical: "https://elsewhere.example/x".into(),
            ..Meta::default()
        });
        assert!(apply(PAGE, &f).contains("href=\"https://shop.example/\""));
    }

    #[test]
    fn kind_none_emits_no_json_ld() {
        let mut f = facts("/");
        f.site = Some(site());
        f.meta = Some(Meta {
            kind: "none".into(),
            ..Meta::default()
        });
        assert!(!apply(PAGE, &f).contains("ld+json"));
    }

    #[test]
    fn the_trust_seal_goes_before_the_end_of_the_body() {
        let mut f = facts("/");
        f.site = Some(Site {
            seal_image: "S1".into(),
            seal_link: "https://enamad.ir/x".into(),
            ..Site::default()
        });
        let out = apply(PAGE, &f);
        assert!(out.contains(
            "<a href=\"https://enamad.ir/x\" rel=\"noopener\"><img src=\"/media/S1?w=240\""
        ));
        assert!(out.find("trust-seal").unwrap() < out.find("</body>").unwrap());
    }
}
