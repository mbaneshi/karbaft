//! The licences on the public site (ADR 0026): `/licenses` (thirty a page,
//! `?page=N`), `/licenses/{id}` (one licence with its items) and their
//! sitemap entries. Loaders only read, on a read-only snapshot.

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
    m.templates(&[
        ("licenses/list.html", include_str!("../templates/list.html")),
        (
            "licenses/detail.html",
            include_str!("../templates/detail.html"),
        ),
    ]);
    m.sitemap(addresses);
}

fn failed(e: sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

/// A blank or missing text is `None`, so a template shows nothing for it.
fn text(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// One page of the list in title order. `?page=` that is not a positive
/// number shows page 1; a page past the last, or a store with no licence,
/// is not found.
pub fn list_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let wanted = input
            .query
            .get("page")
            .and_then(|p| p.trim().parse::<i64>().ok())
            .filter(|p| *p >= 1)
            .unwrap_or(1);
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM licenses_license")
            .fetch_one(read.conn())
            .await
            .map_err(failed)?;
        let pages = (total + PAGE_SIZE - 1) / PAGE_SIZE;
        if total == 0 || wanted > pages {
            return Err(PageError::NotFound);
        }
        let rows: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
            "SELECT id, title, issuer, sector FROM licenses_license
             ORDER BY title, id LIMIT ?1 OFFSET ?2",
        )
        .bind(PAGE_SIZE)
        .bind((wanted - 1) * PAGE_SIZE)
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let licenses: Vec<Value> = rows
            .into_iter()
            .map(|(id, title, issuer, sector)| {
                json!({"id": id, "title": title, "issuer": text(issuer), "sector": sector})
            })
            .collect();
        Ok(json!({
            "licenses": licenses, "page": wanted, "pages": pages, "total": total,
            "prev": (wanted > 1).then(|| wanted - 1),
            "next": (wanted < pages).then(|| wanted + 1),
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
            "issuer": text(issuer), "sector": sector, "introduction": text(introduction),
            "guide": text(guide), "receive_method": text(receive_method),
            "issue_duration": text(issue_duration), "validity": text(validity),
            "source_url": source_url, "retrieved_at": retrieved_at, "groups": groups,
        }))
    })
}

/// `/licenses` (dated by its newest retrieval) and every licence. Nothing
/// while the store has no licence.
pub fn addresses(read: &mut Read) -> SitemapFuture<'_> {
    Box::pin(async move {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, retrieved_at FROM licenses_license ORDER BY id")
                .fetch_all(read.conn())
                .await
                .map_err(failed)?;
        let newest = rows.iter().map(|(_, at)| at.clone()).max();
        let index = newest.map(|lastmod| SitemapEntry {
            path: "/licenses".to_owned(),
            lastmod,
        });
        let each = rows.into_iter().map(|(id, lastmod)| SitemapEntry {
            path: format!("/licenses/{id}"),
            lastmod,
        });
        Ok(index.into_iter().chain(each).collect())
    })
}
