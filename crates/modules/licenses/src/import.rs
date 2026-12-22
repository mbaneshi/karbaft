//! `licenses.import`: one batch of licences with their items, in one
//! transaction. A licence already stored is replaced, items included, so a
//! second run of the same file changes nothing.

use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, async_trait, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

const KINDS: [&str; 4] = ["condition", "document", "inquiry", "cost"];

/// The longest v2 text field (characters).
const MAX_META_CHARS: usize = 200;

/// The longest tag list of one licence (characters; the source's longest is 699).
const MAX_TAGS_CHARS: usize = 2000;

/// A blank text is the same as a missing one.
fn present(v: &Option<String>) -> Option<&str> {
    v.as_deref().filter(|s| !s.trim().is_empty())
}

/// The three applicant flags from the source's receiver types, by plain
/// substring (they equal rah-andaz's own flags on its catalogue). An unknown
/// text sets none.
fn applicant_flags(receiver_types: &str) -> (bool, bool, bool) {
    (
        receiver_types.contains("اشخاص حقیقی"),
        receiver_types.contains("اشخاص حقوقی"),
        receiver_types.contains("اتباع خارجی"),
    )
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ItemIn {
    /// `condition`, `document`, `inquiry` or `cost`.
    pub kind: String,
    pub seq: i64,
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub amount: Option<String>,
    /// Inquiries only: the gateway that answers, e.g. «درگاه ملی مجوزها».
    #[serde(default)]
    pub gateway: Option<String>,
    /// Inquiries only: «برخط» (online) or «غیر برخط» (offline), as the source writes it.
    #[serde(default)]
    pub mode: Option<String>,
    /// Inquiries only: the authority that answers.
    #[serde(default)]
    pub answered_by: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LicenseIn {
    /// The source's licence type id; it is the address `/licenses/{id}`.
    pub id: String,
    #[serde(default)]
    pub code: Option<String>,
    pub title: String,
    #[serde(default)]
    pub official_title: Option<String>,
    #[serde(default)]
    pub issuer: Option<String>,
    pub sector: String,
    #[serde(default)]
    pub introduction: Option<String>,
    #[serde(default)]
    pub guide: Option<String>,
    #[serde(default)]
    pub receive_method: Option<String>,
    #[serde(default)]
    pub issue_duration: Option<String>,
    #[serde(default)]
    pub validity: Option<String>,
    pub source_url: String,
    pub retrieved_at: String,
    /// Who may apply, as the source writes it (a comma-separated list).
    #[serde(default)]
    pub receiver_types: Option<String>,
    /// The source's tags (a comma-separated list): search looks in them.
    #[serde(default)]
    pub tags: Option<String>,
    #[serde(default)]
    pub items: Vec<ItemIn>,
}

/// A sector's name, for the finder and the sector pages.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectorIn {
    /// The value licences carry in `sector`.
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportInput {
    pub licenses: Vec<LicenseIn>,
    /// Names of the sectors; a sector already stored is renamed.
    #[serde(default)]
    pub sectors: Vec<SectorIn>,
    /// Recompute the base kit and the families after this batch, in the same
    /// transaction. Set it on the last batch of a bulk load: `karb data import`
    /// runs only `*.import` commands, so this is how an operator derives.
    #[serde(default)]
    pub derive: bool,
}

pub struct Import {
    pub(crate) db: Db,
}

fn invalid(pointer: String, message: &str) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(pointer, "invalid".to_owned(), message.to_owned());
    CommandError::Invalid(e)
}

fn check(input: &ImportInput) -> Result<(), CommandError> {
    for (i, s) in input.sectors.iter().enumerate() {
        if s.slug.trim().is_empty() || s.slug.chars().count() > MAX_META_CHARS {
            return Err(invalid(format!("/sectors/{i}/slug"), "1 to 200 characters"));
        }
        if s.name.trim().is_empty() || s.name.chars().count() > MAX_META_CHARS {
            return Err(invalid(format!("/sectors/{i}/name"), "1 to 200 characters"));
        }
    }
    for (i, l) in input.licenses.iter().enumerate() {
        // `compare` is the address of the stage-2 comparison page.
        let plain =
            l.id.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if l.id.is_empty() || !plain || l.id == "compare" {
            return Err(invalid(
                format!("/licenses/{i}/id"),
                "id must be letters, digits, _ or - and not reserved",
            ));
        }
        if too_long(&l.receiver_types) {
            return Err(invalid(
                format!("/licenses/{i}/receiver_types"),
                "at most 200 characters",
            ));
        }
        if l.tags
            .as_deref()
            .is_some_and(|t| t.chars().count() > MAX_TAGS_CHARS)
        {
            return Err(invalid(
                format!("/licenses/{i}/tags"),
                "at most 2000 characters",
            ));
        }
        for (j, it) in l.items.iter().enumerate() {
            if !KINDS.contains(&it.kind.as_str()) {
                return Err(invalid(
                    format!("/licenses/{i}/items/{j}/kind"),
                    "kind must be condition, document, inquiry or cost",
                ));
            }
            for (name, v) in [
                ("gateway", &it.gateway),
                ("mode", &it.mode),
                ("answered_by", &it.answered_by),
            ] {
                if too_long(v) {
                    return Err(invalid(
                        format!("/licenses/{i}/items/{j}/{name}"),
                        "at most 200 characters",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn too_long(v: &Option<String>) -> bool {
    v.as_deref()
        .is_some_and(|s| s.chars().count() > MAX_META_CHARS)
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

#[async_trait]
impl Command for Import {
    const NAME: &'static str = "licenses.import";
    const DESCRIPTION: &'static str = "Import a batch of licence types with their conditions, documents, inquiries and costs, replacing any already stored by id.";
    const PERMISSION: &'static str = "licenses:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ImportInput;
    type Output = serde_json::Value;

    async fn execute(&self, ctx: &Ctx, input: ImportInput) -> Result<Self::Output, CommandError> {
        check(&input)?;
        let mut tx = self.db.write(Self::NAME).await?;
        for l in &input.licenses {
            let conn = tx.conn();
            // A replaced licence loses its v2 rows too, family included: it is
            // in no family until `licenses.derive` runs again.
            for delete in [
                "DELETE FROM licenses_item WHERE license_id = ?",
                "DELETE FROM licenses_item_meta WHERE license_id = ?",
                "DELETE FROM licenses_license_meta WHERE license_id = ?",
                "DELETE FROM licenses_finder WHERE license_id = ?",
            ] {
                sqlx::query(delete)
                    .bind(&l.id)
                    .execute(&mut *conn)
                    .await
                    .map_err(failed)?;
            }
            sqlx::query(
                "INSERT INTO licenses_license (id, code, title, official_title, issuer, sector,
                    introduction, guide, receive_method, issue_duration, validity, source_url,
                    retrieved_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                 ON CONFLICT(id) DO UPDATE SET code = ?2, title = ?3, official_title = ?4,
                    issuer = ?5, sector = ?6, introduction = ?7, guide = ?8, receive_method = ?9,
                    issue_duration = ?10, validity = ?11, source_url = ?12, retrieved_at = ?13",
            )
            .bind(&l.id)
            .bind(&l.code)
            .bind(&l.title)
            .bind(&l.official_title)
            .bind(&l.issuer)
            .bind(&l.sector)
            .bind(&l.introduction)
            .bind(&l.guide)
            .bind(&l.receive_method)
            .bind(&l.issue_duration)
            .bind(&l.validity)
            .bind(&l.source_url)
            .bind(&l.retrieved_at)
            .execute(&mut *conn)
            .await
            .map_err(failed)?;
            for it in &l.items {
                sqlx::query(
                    "INSERT INTO licenses_item (license_id, kind, seq, label, description, amount)
                     VALUES (?, ?, ?, ?, ?, ?)
                     ON CONFLICT(license_id, kind, seq) DO UPDATE SET
                        label = excluded.label, description = excluded.description,
                        amount = excluded.amount",
                )
                .bind(&l.id)
                .bind(&it.kind)
                .bind(it.seq)
                .bind(&it.label)
                .bind(&it.description)
                .bind(&it.amount)
                .execute(&mut *conn)
                .await
                .map_err(failed)?;
                let (gateway, mode, by) = (
                    present(&it.gateway),
                    present(&it.mode),
                    present(&it.answered_by),
                );
                if gateway.is_some() || mode.is_some() || by.is_some() {
                    sqlx::query(
                        "INSERT INTO licenses_item_meta
                            (license_id, kind, seq, gateway, mode, answered_by)
                         VALUES (?, ?, ?, ?, ?, ?)",
                    )
                    .bind(&l.id)
                    .bind(&it.kind)
                    .bind(it.seq)
                    .bind(gateway)
                    .bind(mode)
                    .bind(by)
                    .execute(&mut *conn)
                    .await
                    .map_err(failed)?;
                }
            }
            // What the finder searches, filters and orders by (v3).
            let counts = crate::facts::counts(
                l.items
                    .iter()
                    .map(|it| (it.kind.as_str(), it.label.as_str(), present(&it.mode))),
            );
            sqlx::query(
                "INSERT INTO licenses_finder (license_id, title_n, tags_n, issuer_n,
                    requirement_count, offline_check_count, issue_working_days)
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&l.id)
            .bind(crate::search::normalize_fa(&l.title))
            .bind(crate::search::normalize_fa(
                l.tags.as_deref().unwrap_or_default(),
            ))
            .bind(crate::search::normalize_fa(
                l.issuer.as_deref().unwrap_or_default(),
            ))
            .bind(counts.requirements)
            .bind(counts.offline_checks)
            .bind(crate::facts::issue_working_days(present(&l.issue_duration)))
            .execute(&mut *conn)
            .await
            .map_err(failed)?;
            if let Some(receivers) = present(&l.receiver_types) {
                let (person, company, foreign) = applicant_flags(receivers);
                sqlx::query(
                    "INSERT INTO licenses_license_meta
                        (license_id, receiver_types, for_person, for_company, for_foreign)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(&l.id)
                .bind(receivers)
                .bind(person)
                .bind(company)
                .bind(foreign)
                .execute(&mut *conn)
                .await
                .map_err(failed)?;
            }
        }
        for s in &input.sectors {
            sqlx::query(
                "INSERT INTO licenses_sector (slug, name) VALUES (?, ?)
                 ON CONFLICT(slug) DO UPDATE SET name = excluded.name",
            )
            .bind(s.slug.trim())
            .bind(s.name.trim())
            .execute(tx.conn())
            .await
            .map_err(failed)?;
        }
        let derived = if input.derive {
            Some(crate::derive_cmd::run(&mut tx).await?)
        } else {
            None
        };
        tx.audit(
            ctx,
            Audit {
                entity_type: "licenses_license",
                entity_id: "batch",
                event: "licenses_license.imported",
                changed: if derived.is_some() {
                    &["licenses", "checks", "families"]
                } else {
                    &["licenses"]
                },
            },
        )
        .await?;
        tx.commit().await?;
        let mut out = serde_json::json!({"imported": input.licenses.len()});
        if let Some(d) = derived {
            out["derived"] = d;
        }
        Ok(out)
    }
}
