//! The sectors on the public site (ADR 0026; stage 2 of #426): `/sectors`
//! (every sector with its number of licences and median issuing time) and
//! `/sectors/{slug}` (one sector's profile). Loaders only read, on a
//! read-only snapshot. The sector `other` has no page: it would be thin.

use crate::sectors::{self, ItemRow, LicenceRow, OTHER};
use crate::summary::{self, CostRow, SummaryRow};
use karb_core::sdk::{PageError, PageFuture, PageInput, Read, Value, json, sqlx};

fn failed(e: sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

/// Every sector a licence names, largest first: `(slug, name, licences)`.
pub(crate) async fn sector_counts(
    read: &mut Read,
) -> Result<Vec<(String, String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.sector, COALESCE(s.name, l.sector), count(*)
         FROM licenses_license l LEFT JOIN licenses_sector s ON s.slug = l.sector
         GROUP BY l.sector ORDER BY count(*) DESC, l.sector",
    )
    .fetch_all(read.conn())
    .await
}

/// The sector's stored name, if it has one.
pub(crate) async fn sector_name(
    read: &mut Read,
    slug: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM licenses_sector WHERE slug = ?")
        .bind(slug)
        .fetch_optional(read.conn())
        .await
}

/// Every sector that has a page, largest first: `(slug, name, licences)`.
pub(crate) async fn public_sectors(
    read: &mut Read,
) -> Result<Vec<(String, String, i64)>, sqlx::Error> {
    let rows = sector_counts(read).await?;
    // A licence stored with no sector has no page either.
    Ok(rows
        .into_iter()
        .filter(|r| r.0 != OTHER && !r.0.trim().is_empty())
        .collect())
}

/// `/sectors`: the sectors with their number of licences and the median of
/// the stated issuing times. Not found while no licence is in a sector.
pub fn sectors_page(read: &mut Read, _input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let listed = public_sectors(read).await.map_err(failed)?;
        if listed.is_empty() {
            return Err(PageError::NotFound);
        }
        let days: Vec<(String, i64)> = sqlx::query_as(
            "SELECT l.sector, f.issue_working_days
             FROM licenses_license l JOIN licenses_finder f ON f.license_id = l.id
             WHERE f.issue_working_days IS NOT NULL",
        )
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let total: i64 = listed.iter().map(|s| s.2).sum();
        let sectors: Vec<Value> = listed
            .into_iter()
            .map(|(slug, name, count)| {
                let of_sector: Vec<i64> =
                    days.iter().filter(|d| d.0 == slug).map(|d| d.1).collect();
                json!({"slug": slug, "name": name, "count": count,
                       "href": format!("/sectors/{}", crate::pages::encode(&slug)),
                       "median_days": sectors::median(&of_sector)})
            })
            .collect();
        Ok(json!({"sectors": sectors, "total": total}))
    })
}

type SectorLicence = (String, Option<String>, Option<i64>, i64, i64, i64, i64);

/// `/sectors/{slug}`: one sector's profile. An unknown sector, one with no
/// licence, and `other` are not found.
pub fn sector_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let slug = input.params.get("slug").cloned().unwrap_or_default();
        if slug == OTHER || slug.trim().is_empty() {
            return Err(PageError::NotFound);
        }
        let rows: Vec<SectorLicence> = sqlx::query_as(
            "SELECT l.id, l.issuer, f.issue_working_days, COALESCE(f.offline_check_count, 0),
                    COALESCE(m.for_person, 0), COALESCE(m.for_company, 0),
                    COALESCE(m.for_foreign, 0)
             FROM licenses_license l
             LEFT JOIN licenses_finder f ON f.license_id = l.id
             LEFT JOIN licenses_license_meta m ON m.license_id = l.id
             WHERE l.sector = ?",
        )
        .bind(&slug)
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        if rows.is_empty() {
            return Err(PageError::NotFound);
        }
        let rows: Vec<LicenceRow> = rows
            .into_iter()
            .map(|(id, issuer, days, offline_checks, p, c, f)| LicenceRow {
                id,
                issuer,
                days,
                offline_checks,
                for_person: p != 0,
                for_company: c != 0,
                for_foreign: f != 0,
            })
            .collect();
        let items: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
            "SELECT i.license_id, i.kind, i.label, im.mode
             FROM licenses_item i
             JOIN licenses_license l ON l.id = i.license_id
             LEFT JOIN licenses_item_meta im
               ON im.license_id = i.license_id AND im.kind = i.kind AND im.seq = i.seq
             WHERE l.sector = ? AND i.kind IN ('document', 'inquiry')",
        )
        .bind(&slug)
        .fetch_all(read.conn())
        .await
        .map_err(failed)?;
        let items: Vec<ItemRow> = items
            .into_iter()
            .map(|(license_id, kind, label, mode)| ItemRow {
                license_id,
                kind,
                label,
                mode,
            })
            .collect();
        let name = sector_name(read, &slug).await.map_err(failed)?;
        let computed = computed(read, &slug).await.map_err(failed)?;
        let time = sectors::issue_time(&rows);
        let who = sectors::applicants(&rows);
        let asked = |kind: &str| -> Vec<Value> {
            sectors::most_asked(&items, kind, 8)
                .into_iter()
                .map(|a| json!({"label": a.label, "count": a.count, "offline": a.offline}))
                .collect()
        };
        Ok(json!({
            "slug": slug, "name": name.unwrap_or_else(|| slug.clone()),
            "count": rows.len(), "median_days": time.median,
            "with_offline_checks": sectors::with_offline_checks(&rows),
            "issuers": sectors::issuers(&rows, 6).into_iter()
                .map(|c| json!({"label": c.label, "count": c.count})).collect::<Vec<_>>(),
            "time": {
                "bins": time.bins.iter().enumerate().map(|(i, b)| json!({
                    "label": b.label, "count": b.count, "median": Some(i) == time.median_bin,
                })).collect::<Vec<_>>(),
                "known": time.known, "unknown": time.unknown,
            },
            "documents": asked("document"), "checks": asked("inquiry"),
            "median_requirements": computed.median_requirements,
            "unknown_requirements": computed.unknown_requirements,
            "fee": {"median": computed.fee.median,
                    "median_text": computed.fee.median.map(grouped),
                    "licences": computed.fee.licences, "by_city": computed.fee.by_city,
                    "unreadable": computed.fee.unreadable},
            "fastest": table(&computed.fastest), "slowest": table(&computed.slowest),
            "fewest": table(&computed.fewest),
            "families": computed.families.iter()
                .map(|f| json!({"example": f.example, "count": f.count, "others": f.count - 1}))
                .collect::<Vec<_>>(),
            "applicants": {"total": who.total, "person": who.person,
                           "company": who.company, "foreign": who.foreign},
            "finder_href": format!("/licenses?sector={}", crate::pages::encode(&slug)),
        }))
    })
}

type SummaryLicence = (
    String,
    String,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<String>,
);

/// The computed numbers and tables of one sector.
async fn computed(read: &mut Read, slug: &str) -> Result<summary::Summary, sqlx::Error> {
    let rows: Vec<SummaryLicence> = sqlx::query_as(
        "SELECT l.id, l.title, l.issuer, f.issue_working_days, f.requirement_count, m.family_id
         FROM licenses_license l
         LEFT JOIN licenses_finder f ON f.license_id = l.id
         LEFT JOIN licenses_license_meta m ON m.license_id = l.id
         WHERE l.sector = ?",
    )
    .bind(slug)
    .fetch_all(read.conn())
    .await?;
    let rows: Vec<SummaryRow> = rows
        .into_iter()
        .map(
            |(id, title, issuer, days, requirements, family)| SummaryRow {
                id,
                title,
                issuer,
                days,
                requirements,
                family,
            },
        )
        .collect();
    let costs: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT i.license_id, i.label, i.amount
         FROM licenses_item i JOIN licenses_license l ON l.id = i.license_id
         WHERE l.sector = ? AND i.kind = 'cost'",
    )
    .bind(slug)
    .fetch_all(read.conn())
    .await?;
    let costs: Vec<CostRow> = costs
        .into_iter()
        .map(|(license_id, label, amount)| CostRow {
            license_id,
            label,
            amount,
        })
        .collect();
    Ok(summary::summarize(&rows, &costs))
}

/// "1650000" as «۱٬۶۵۰٬۰۰۰».
fn grouped(n: i64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('٬');
        }
        out.push(char::from_u32(0x06F0 + u32::from(c) - u32::from('0')).unwrap_or(c));
    }
    out
}

fn table(rows: &[SummaryRow]) -> Vec<Value> {
    rows.iter()
        .map(|r| {
            json!({"title": r.title, "href": format!("/licenses/{}", r.id),
                   "issuer": r.issuer, "days": r.days, "requirements": r.requirements})
        })
        .collect()
}
