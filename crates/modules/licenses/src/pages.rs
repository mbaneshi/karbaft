//! The licences on the public site (ADR 0026): `/licenses` (the finder:
//! search and filters in the address, thirty a page), `/licenses/{id}` (one
//! licence with its items) and their sitemap entries. Loaders only read, on
//! a read-only snapshot.

use karb_core::sdk::{
    ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read, SitemapEntry, SitemapFuture,
    Value, json, sqlx,
};

/// Licences on one page of the list.
pub const PAGE_SIZE: i64 = 30;

/// Item kinds in the order a licence page shows them, with the heading.
const GROUPS: [(&str, &str); 4] = [
    ("condition", "شرایط"),
    ("document", "مدارک"),
    ("inquiry", "استعلام‌ها"),
    ("cost", "هزینه‌ها"),
];

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.public_page(PublicPage {
        path: "/licenses",
        load: list_page,
        template: "licenses/list.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/licenses/{id}",
        load: detail_page,
        template: "licenses/detail.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/licenses/compare",
        load: crate::compare_page::compare_page,
        template: "licenses/compare.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/sectors",
        load: crate::sector_pages::sectors_page,
        template: "licenses/sectors.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/sectors/{slug}",
        load: crate::sector_pages::sector_page,
        template: "licenses/sector.html",
        intake: None,
    });
    m.templates(&[
        (
            "licenses/search_block.html",
            include_str!("../templates/search_block.html"),
        ),
        ("licenses/list.html", include_str!("../templates/list.html")),
        (
            "licenses/detail.html",
            include_str!("../templates/detail.html"),
        ),
        (
            "licenses/compare.html",
            include_str!("../templates/compare.html"),
        ),
        (
            "licenses/sectors.html",
            include_str!("../templates/sectors.html"),
        ),
        (
            "licenses/sector.html",
            include_str!("../templates/sector.html"),
        ),
    ]);
    m.block(crate::block::search_section());
    m.sitemap(addresses);
}

fn failed(e: sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

/// A blank or missing text is `None`, so a template shows nothing for it.
fn text(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// The longest query the finder reads (characters).
const MAX_QUERY_CHARS: usize = 80;

/// Stated issuance time: fast is up to a working week, mid up to 30 working days.
const FAST_DAYS: i64 = 7;
const MID_DAYS: i64 = 30;

/// What a visitor asked the finder for. Its whole state is in the address, so
/// a filtered view can be shared as a link and works without any script.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Wanted {
    q: String,
    sector: Option<String>,
    who: Option<&'static str>,
    speed: Option<&'static str>,
    offline: Option<&'static str>,
    page: i64,
}

fn one_of(v: Option<&String>, allowed: &[&'static str]) -> Option<&'static str> {
    let v = v?.trim();
    allowed.iter().copied().find(|a| *a == v)
}

impl Wanted {
    /// `?p=` is the page (as on rah-andaz); `?page=` still works. A page that
    /// is not a positive number is page 1.
    fn of(input: &PageInput) -> Wanted {
        let page = ["p", "page"]
            .iter()
            .find_map(|k| input.query.get(*k))
            .and_then(|p| p.trim().parse::<i64>().ok())
            .filter(|p| *p >= 1)
            .unwrap_or(1);
        Wanted {
            q: input
                .query
                .get("q")
                .map(|q| q.trim().chars().take(MAX_QUERY_CHARS).collect())
                .unwrap_or_default(),
            sector: input
                .query
                .get("sector")
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty() && s.chars().count() <= 40),
            who: one_of(input.query.get("who"), &["person", "company", "foreign"]),
            speed: one_of(input.query.get("speed"), &["fast", "mid", "slow"]),
            offline: one_of(input.query.get("offline"), &["none", "some"]),
            page,
        }
    }

    fn filtered(&self) -> bool {
        !self.q.is_empty()
            || self.sector.is_some()
            || self.who.is_some()
            || self.speed.is_some()
            || self.offline.is_some()
    }

    /// The address of page `page` of this view.
    fn href(&self, page: i64) -> String {
        let mut parts = vec![];
        if !self.q.is_empty() {
            parts.push(format!("q={}", encode(&self.q)));
        }
        if let Some(s) = &self.sector {
            parts.push(format!("sector={}", encode(s)));
        }
        for (name, value) in [
            ("who", self.who),
            ("speed", self.speed),
            ("offline", self.offline),
        ] {
            if let Some(v) = value {
                parts.push(format!("{name}={v}"));
            }
        }
        if page > 1 {
            parts.push(format!("p={page}"));
        }
        if parts.is_empty() {
            "/licenses".to_owned()
        } else {
            format!("/licenses?{}", parts.join("&"))
        }
    }
}

/// Percent-encoding of a query value or a path segment.
pub(crate) fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// One licence as the finder reads it.
struct Found {
    id: String,
    title: String,
    issuer: Option<String>,
    sector: String,
    /// The title's place in the alphabet.
    order: Vec<u32>,
    requirements: Option<i64>,
    offline_checks: Option<i64>,
    days: Option<i64>,
    score: f64,
}

const FINDER_ROWS: &str = "SELECT l.id, l.title, l.issuer, l.sector, f.title_n, NULL, NULL,
        f.requirement_count, f.offline_check_count, f.issue_working_days,
        COALESCE(m.for_person, 0), COALESCE(m.for_company, 0), COALESCE(m.for_foreign, 0)
     FROM licenses_license l
     LEFT JOIN licenses_finder f ON f.license_id = l.id
     LEFT JOIN licenses_license_meta m ON m.license_id = l.id";

const FINDER_ROWS_WITH_TEXTS: &str =
    "SELECT l.id, l.title, l.issuer, l.sector, f.title_n, f.tags_n, f.issuer_n,
        f.requirement_count, f.offline_check_count, f.issue_working_days,
        COALESCE(m.for_person, 0), COALESCE(m.for_company, 0), COALESCE(m.for_foreign, 0)
     FROM licenses_license l
     LEFT JOIN licenses_finder f ON f.license_id = l.id
     LEFT JOIN licenses_license_meta m ON m.license_id = l.id";

type FinderRow = (
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    i64,
    i64,
    i64,
);

/// The finder: `/licenses` with `?q=` (search in title, tags and issuing
/// body), `?sector=`, `?who=person|company|foreign`, `?speed=fast|mid|slow`,
/// `?offline=none|some` and `?p=` (thirty a page). With a query the results
/// keep their relevance order; without one the lightest come first (fewest
/// real requirements, then the shortest stated time, then the title). A view
/// that matches nothing is a page that says so; a page past the last is not
/// found, and so is a store with no licence unless something is searched.
pub fn list_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let want = Wanted::of(&input);
        let query = crate::search::normalize_fa(&want.q);
        // Tags are read only when there is something to look for in them.
        let sql = if query.is_empty() {
            FINDER_ROWS
        } else {
            FINDER_ROWS_WITH_TEXTS
        };
        let rows: Vec<FinderRow> = sqlx::query_as(sql)
            .fetch_all(read.conn())
            .await
            .map_err(failed)?;
        let catalogue = rows.len() as i64;
        // A search on an empty store still answers «nothing found»: the search
        // section may sit on a page before anything is imported.
        if catalogue == 0 && query.is_empty() {
            return Err(PageError::NotFound);
        }
        let mut found = vec![];
        for (id, title, issuer, sector, title_n, tags_n, issuer_n, req, off, days, p, c, f) in rows
        {
            if want.sector.as_deref().is_some_and(|s| s != sector) {
                continue;
            }
            let applies = match want.who {
                Some("person") => p != 0,
                Some("company") => c != 0,
                Some("foreign") => f != 0,
                _ => true,
            };
            let quick = match (want.speed, days) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some("fast"), Some(d)) => d <= FAST_DAYS,
                (Some("mid"), Some(d)) => d > FAST_DAYS && d <= MID_DAYS,
                (Some(_), Some(d)) => d > MID_DAYS,
            };
            let online = match (want.offline, off) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some("none"), Some(n)) => n == 0,
                (Some(_), Some(n)) => n > 0,
            };
            if !(applies && quick && online) {
                continue;
            }
            let title_n = title_n.unwrap_or_else(|| crate::search::normalize_fa(&title));
            let score = if query.is_empty() {
                0.0
            } else {
                let entry = crate::search::Folded {
                    title: &title_n,
                    tags: tags_n.as_deref().unwrap_or_default(),
                    issuer: issuer_n.as_deref().unwrap_or_default(),
                };
                match crate::search::score(entry, &query) {
                    Some(s) => s,
                    None => continue,
                }
            };
            found.push(Found {
                id,
                order: crate::search::sort_key(&title),
                title,
                issuer,
                sector,
                requirements: req,
                offline_checks: off,
                days,
                score,
            });
        }
        if query.is_empty() {
            found.sort_by(|a, b| {
                (
                    a.requirements.unwrap_or(999),
                    a.days.unwrap_or(9999),
                    &a.order,
                    &a.id,
                )
                    .cmp(&(
                        b.requirements.unwrap_or(999),
                        b.days.unwrap_or(9999),
                        &b.order,
                        &b.id,
                    ))
            });
        } else {
            found.sort_by(|a, b| {
                b.score
                    .partial_cmp(&a.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.order.cmp(&b.order))
                    .then_with(|| a.id.cmp(&b.id))
            });
        }
        let total = found.len() as i64;
        let pages = ((total + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
        if want.page > pages {
            return Err(PageError::NotFound);
        }
        let sectors: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT l.sector, COALESCE(s.name, l.sector), count(*)
             FROM licenses_license l LEFT JOIN licenses_sector s ON s.slug = l.sector
             GROUP BY l.sector ORDER BY count(*) DESC, l.sector",
        )
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let name_of = |slug: &str| {
            sectors
                .iter()
                .find(|s| s.0 == slug)
                .map_or_else(|| slug.to_owned(), |s| s.1.clone())
        };
        let licenses: Vec<Value> = found
            .into_iter()
            .skip(((want.page - 1) * PAGE_SIZE) as usize)
            .take(PAGE_SIZE as usize)
            .map(|l| {
                json!({"id": l.id, "title": l.title, "issuer": text(l.issuer),
                       "sector": l.sector, "sector_name": name_of(&l.sector),
                       "requirements": l.requirements, "days": l.days,
                       "offline": l.offline_checks.map(|n| n > 0)})
            })
            .collect();
        let (prev, next) = (
            (want.page > 1).then(|| want.page - 1),
            (want.page < pages).then(|| want.page + 1),
        );
        Ok(json!({
            "licenses": licenses, "page": want.page, "pages": pages, "total": total,
            "catalogue": catalogue, "prev": prev, "next": next,
            "prev_href": prev.map(|p| want.href(p)), "next_href": next.map(|p| want.href(p)),
            "q": want.q, "sector": want.sector, "who": want.who, "speed": want.speed,
            "offline": want.offline, "filtered": want.filtered(),
            "sectors": sectors.iter().map(|(slug, name, count)| {
                json!({"slug": slug, "name": name, "count": count})
            }).collect::<Vec<_>>(),
        }))
    })
}

type LicenseRow = (
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    String,
);

/// One licence, its facts and its items grouped by kind (`groups`: only the
/// kinds that have items, each `{heading, items}`).
pub fn detail_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let id = input.params.get("id").cloned().unwrap_or_default();
        let row: Option<LicenseRow> = sqlx::query_as(
            "SELECT id, code, title, official_title, issuer, sector, introduction, guide,
                    receive_method, issue_duration, validity, source_url, retrieved_at
             FROM licenses_license WHERE id = ?",
        )
        .bind(&id)
        .fetch_optional(read.conn())
        .await
        .map_err(failed)?;
        let (
            id,
            code,
            title,
            official,
            issuer,
            sector,
            introduction,
            guide,
            receive_method,
            issue_duration,
            validity,
            source_url,
            retrieved_at,
        ) = row.ok_or(PageError::NotFound)?;
        let items: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT kind, label, description, amount FROM licenses_item
             WHERE license_id = ? ORDER BY kind, seq",
        )
        .bind(&id)
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let sector_name: Option<String> =
            sqlx::query_scalar("SELECT name FROM licenses_sector WHERE slug = ?")
                .bind(&sector)
                .fetch_optional(read.conn())
                .await
                .map_err(failed)?;
        let sector_name = sector_name.unwrap_or_else(|| sector.clone());
        let mut groups = vec![];
        for (kind, heading) in GROUPS {
            let of_kind: Vec<Value> = items
                .iter()
                .filter(|i| i.0 == kind)
                .map(|(_, label, description, amount)| {
                    json!({"label": label, "description": text(description.clone()),
                           "amount": text(amount.clone())})
                })
                .collect();
            if !of_kind.is_empty() {
                groups.push(json!({"kind": kind, "heading": heading, "items": of_kind}));
            }
        }
        Ok(json!({
            "id": id, "code": text(code), "title": title,
            "official_title": text(official).filter(|o| *o != title),
            "issuer": text(issuer), "sector": sector, "sector_name": sector_name,
            "introduction": text(introduction),
            "guide": text(guide), "receive_method": text(receive_method),
            "issue_duration": text(issue_duration), "validity": text(validity),
            "source_url": source_url, "retrieved_at": retrieved_at, "groups": groups,
        }))
    })
}

/// `/licenses` (dated by its newest retrieval), the sectors and every
/// licence. Nothing while the store has no licence.
pub fn addresses(read: &mut Read) -> SitemapFuture<'_> {
    Box::pin(async move {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, retrieved_at FROM licenses_license ORDER BY id")
                .fetch_all(read.conn())
                .await
                .map_err(failed)?;
        let Some(newest) = rows.iter().map(|(_, at)| at.clone()).max() else {
            return Ok(vec![]);
        };
        let mut out = vec![SitemapEntry {
            path: "/licenses".to_owned(),
            lastmod: newest.clone(),
        }];
        // The sectors and each sector that has a page, dated like the list.
        let sectors = crate::sector_pages::public_sectors(read)
            .await
            .map_err(failed)?;
        if !sectors.is_empty() {
            out.push(SitemapEntry {
                path: "/sectors".to_owned(),
                lastmod: newest.clone(),
            });
        }
        out.extend(sectors.into_iter().map(|(slug, _, _)| SitemapEntry {
            path: format!("/sectors/{}", encode(&slug)),
            lastmod: newest.clone(),
        }));
        out.extend(rows.into_iter().map(|(id, lastmod)| SitemapEntry {
            path: format!("/licenses/{id}"),
            lastmod,
        }));
        Ok(out)
    })
}
