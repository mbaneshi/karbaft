//! What a template page takes from the site: its name, address and logo, its
//! fonts and its colours. A template never holds any of these.

/// A vendored face. The site's theme picks one for headings and one for body
/// text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Vazirmatn,
    Estedad,
    Markazi,
    Lalezar,
}

/// The colours of one ground, each `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ground {
    pub bg: String,
    /// Body text.
    pub ink: String,
    /// Headings.
    pub title: String,
    /// The source line, the page number and the address.
    pub muted: String,
    /// Small decoration.
    pub accent: String,
}

/// The card a drawing sits on, and the colours the drawing is painted in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plate {
    pub bg: String,
    pub line: String,
    pub accent: String,
    pub tint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    pub name: String,
    /// The site's web address, without a scheme.
    pub address: String,
    /// PNG bytes.
    pub logo: Option<Vec<u8>>,
    pub heading: Face,
    pub heading_weight: u16,
    pub body: Face,
    /// The grounds an owner chooses from: `page`, `primary`, `accent`.
    pub page: Ground,
    pub primary: Ground,
    pub accent: Ground,
    pub plate: Plate,
}

fn ground(bg: &str, ink: &str, title: &str, muted: &str, accent: &str) -> Ground {
    Ground {
        bg: bg.into(),
        ink: ink.into(),
        title: title.into(),
        muted: muted.into(),
        accent: accent.into(),
    }
}

impl Default for Brand {
    /// Neutral values for a caller without a site, such as a test.
    fn default() -> Brand {
        Brand {
            name: "سایت من".into(),
            address: "example.ir".into(),
            logo: None,
            heading: Face::Vazirmatn,
            heading_weight: 800,
            body: Face::Vazirmatn,
            page: ground("#ffffff", "#111827", "#111827", "#4b5563", "#0f766e"),
            primary: ground("#134e4a", "#ffffff", "#ffffff", "#ffffff", "#5eead4"),
            accent: ground("#9a3412", "#ffffff", "#ffffff", "#ffffff", "#ffffff"),
            plate: Plate {
                bg: "#f8fafc".into(),
                line: "#0f766e".into(),
                accent: "#c2410c".into(),
                tint: "#ccfbf1".into(),
            },
        }
    }
}

/// What the site says of its look, as it stores it.
pub struct SiteLook<'a> {
    pub name: String,
    /// The site's web address, without a scheme.
    pub address: String,
    /// PNG bytes.
    pub logo: Option<Vec<u8>>,
    /// The ids of the theme's faces.
    pub heading: &'a str,
    pub body: &'a str,
    /// The weight of the theme's pair of faces.
    pub weight: &'a str,
}

fn face(id: &str) -> Face {
    match id {
        "estedad" => Face::Estedad,
        "markazi" => Face::Markazi,
        "lalezar" => Face::Lalezar,
        _ => Face::Vazirmatn,
    }
}

impl Brand {
    /// The site's look; `color` gives a colour of its theme by name.
    pub fn of_site(site: SiteLook, color: impl Fn(&str) -> String) -> Brand {
        let heading = face(site.heading);
        let heading_weight = match heading {
            Face::Lalezar => 400,
            Face::Markazi => 700,
            _ => site.weight.parse().unwrap_or(800),
        };

        let ground = |bg: &str, ink: &str, title: &str, muted: &str, accent: &str| Ground {
            bg: color(bg),
            ink: color(ink),
            title: color(title),
            muted: color(muted),
            accent: color(accent),
        };
        let on_inverse = "color.text.on-inverse";
        let on_accent = "color.accent.on-accent";

        Brand {
            name: site.name,
            address: site.address,
            logo: site.logo,
            heading,
            heading_weight,
            body: face(site.body),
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
        }
    }
}
