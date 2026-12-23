//! The journeys on the public site (ADR 0026): `/assessment` finds the
//! licence (a search in the address), `/assessment?l=<licence>` asks which
//! kind of applicant, `/roadmap?l=<licence>&who=<applicant>` shows the staged
//! roadmap. Loaders only read, on a read-only snapshot. The answers live in
//! the query string, so the address is the save: no script, no cookie.

use karb_core::sdk::{
    ModuleBuilder, PageError, PageFuture, PageInput, PublicPage, Read, Value, json,
};

use crate::definitions::LICENSES;
use crate::engine::build;
use crate::model::Facts;
use crate::source_licenses::from_license;

/// The applicant kinds, as the audience rules name them.
pub const APPLICANTS: [(&str, &str); 3] = [
    ("person", "شخص حقیقی ایرانی"),
    ("company", "شخص حقوقی (شرکت)"),
    ("foreign", "تبعهٔ خارجی"),
];

/// The longest licence id a query may carry; longer is not a licence. (The
/// importer allows only letters, digits, `_` and `-` in an id, so an id is
/// safe in an address as stored.)
const MAX_ID_LEN: usize = 64;

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.public_page(PublicPage {
        path: "/assessment",
        load: assessment_page,
        template: "journeys/assessment.html",
        intake: None,
    });
    m.public_page(PublicPage {
        path: "/roadmap",
        load: roadmap_page,
        template: "journeys/roadmap.html",
        intake: None,
    });
    m.templates(&[
        (
            "journeys/assessment.html",
            include_str!("../templates/assessment.html"),
        ),
        (
            "journeys/roadmap.html",
            include_str!("../templates/roadmap.html"),
        ),
    ]);
}

/// The licence id from `?l=`: trimmed, non-empty, short. Anything else is
/// "not a licence", which the pages answer with not-found, never an error.
fn licence_id(input: &PageInput) -> Option<String> {
    let l = input.query.get("l")?.trim();
    (!l.is_empty() && l.len() <= MAX_ID_LEN).then(|| l.to_owned())
}

/// No licence was named at all (the address has no `l`, or a blank one):
/// the visitor is at the start of the flow.
fn at_the_start(input: &PageInput) -> bool {
    input.query.get("l").is_none_or(|l| l.trim().is_empty())
}

/// The start of the flow: find the licence. It is the licences module's own
/// finder (`?q=`, `?sector=`, `?p=`), with every result leading to the choice
/// of applicant. Nothing is listed until the visitor has searched or picked
/// a sector. Not found while the catalogue is empty.
async fn start(read: &mut Read, input: &PageInput) -> Result<Value, PageError> {
    let mut asked = PageInput::default();
    for key in ["q", "sector", "p"] {
        if let Some(v) = input.query.get(key) {
            asked.query.insert(key.to_owned(), v.clone());
        }
    }
    let found = karb_module_licenses::list_page(read, asked).await?;
    let here = |href: &Value| {
        href.as_str()
            .map(|h| h.replacen("/licenses", "/assessment", 1))
    };
    let searched = found["filtered"] == json!(true);
    let licenses: Vec<Value> = found["licenses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|_| searched)
        .map(|l| {
            json!({"title": l["title"], "issuer": l["issuer"], "sector_name": l["sector_name"],
                   "href": format!("/assessment?l={}", l["id"].as_str().unwrap_or_default())})
        })
        .collect();
    Ok(json!({
        "start": true, "searched": searched, "q": found["q"], "sector": found["sector"],
        "sectors": found["sectors"], "licenses": licenses, "total": found["total"],
        "page": found["page"], "pages": found["pages"],
        "prev_href": here(&found["prev_href"]), "next_href": here(&found["next_href"]),
    }))
}

fn failed(e: karb_core::sdk::sqlx::Error) -> PageError {
    PageError::Failed(e.into())
}

/// Without a licence in the address: the start of the flow ([`start`]). With
/// one: the choice of applicant for it; an unknown licence is not found.
pub fn assessment_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        if at_the_start(&input) {
            return start(read, &input).await;
        }
        let id = licence_id(&input).ok_or(PageError::NotFound)?;
        let (head, _) = from_license(read, &id)
            .await
            .map_err(failed)?
            .ok_or(PageError::NotFound)?;
        let choices: Vec<Value> = APPLICANTS
            .iter()
            .map(|(who, label)| {
                json!({"who": who, "label": label,
                       "href": format!("/roadmap?l={}&who={who}", head.id)})
            })
            .collect();
        Ok(json!({
            "id": head.id, "title": head.title, "sector": head.sector, "issuer": head.issuer,
            "choices": choices,
            "plain_href": format!("/roadmap?l={}", head.id),
        }))
    })
}

/// The staged roadmap of one licence. An unknown or missing `who` shows the
/// roadmap with no marking; nothing is ever hidden. Without a licence in the
/// address the page sends the visitor to the start of the flow (not found
/// while the catalogue is empty).
pub fn roadmap_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        if at_the_start(&input) {
            return if karb_module_licenses::has_licences(read)
                .await
                .map_err(failed)?
            {
                Ok(json!({"start": true}))
            } else {
                Err(PageError::NotFound)
            };
        }
        let id = licence_id(&input).ok_or(PageError::NotFound)?;
        let (head, items) = from_license(read, &id)
            .await
            .map_err(failed)?
            .ok_or(PageError::NotFound)?;
        let who = input
            .query
            .get("who")
            .map(|w| w.trim())
            .and_then(|w| APPLICANTS.iter().find(|(k, _)| *k == w));
        let mut facts = Facts::default();
        if let Some((k, _)) = who {
            facts.0.insert("applicant".to_owned(), (*k).to_owned());
        }
        let roadmap = build(&LICENSES, &items, &facts);
        let stages: Vec<Value> = roadmap
            .stages
            .iter()
            .map(|s| {
                let items: Vec<Value> = s
                    .items
                    .iter()
                    .map(|m| {
                        json!({"label": m.item.label, "description": m.item.description,
                               "amount": m.item.amount, "for_applicant": m.for_applicant})
                    })
                    .collect();
                json!({"id": s.id, "title": s.title, "count": s.items.len(), "items": items})
            })
            .collect();
        Ok(json!({
            "id": head.id, "title": head.title, "sector": head.sector, "issuer": head.issuer,
            "source_url": head.source_url, "retrieved_at": head.retrieved_at,
            "who": who.map(|(k, _)| *k), "who_label": who.map(|(_, l)| *l),
            "stages": stages, "total": items.len(),
            "assessment_href": format!("/assessment?l={}", head.id),
        }))
    })
}
