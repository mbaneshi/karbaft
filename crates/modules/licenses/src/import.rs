//! `licenses.import`: one batch of licences with their items, in one
//! transaction. A licence already stored is replaced, items included, so a
//! second run of the same file changes nothing.

use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Find, anyhow, async_trait, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tables;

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
        let [license, item, item_meta, license_meta, finder, sector] = [
            tables::license(),
            tables::item(),
            tables::item_meta(),
            tables::license_meta(),
            tables::finder(),
            tables::sector(),
        ];
        for l in &input.licenses {
            // A replaced licence loses its v2 rows too, family included: it is
            // in no family until `licenses.derive` runs again.
            let of_this = Find::all().eq("license_id", l.id.clone());
            for table in [&item, &item_meta, &license_meta, &finder] {
                tx.drop_rows(table, &of_this).await?;
            }
            let row = [
                ("code", json!(l.code)),
                ("title", json!(l.title)),
                ("official_title", json!(l.official_title)),
                ("issuer", json!(l.issuer)),
                ("sector", json!(l.sector)),
                ("introduction", json!(l.introduction)),
                ("guide", json!(l.guide)),
                ("receive_method", json!(l.receive_method)),
                ("issue_duration", json!(l.issue_duration)),
                ("validity", json!(l.validity)),
                ("source_url", json!(l.source_url)),
                ("retrieved_at", json!(l.retrieved_at)),
            ];
            if !tx.add_row(&license, &l.id, &row).await? {
                tx.set_row(&license, &l.id, &row).await?;
            }
            for it in &l.items {
                let row = [
                    ("kind", json!(it.kind)),
                    ("seq", json!(it.seq)),
                    ("label", json!(it.label)),
                    ("description", json!(it.description)),
                    ("amount", json!(it.amount)),
                ];
                // An item named twice in one licence: the later one stands.
                if !tx.add_row(&item, &l.id, &row).await? {
                    let same = of_this
                        .clone()
                        .eq("kind", it.kind.clone())
                        .eq("seq", it.seq);
                    tx.set_rows(&item, &same, &row[2..]).await?;
                }
                let (gateway, mode, by) = (
                    present(&it.gateway),
                    present(&it.mode),
                    present(&it.answered_by),
                );
                if gateway.is_some() || mode.is_some() || by.is_some() {
                    let row = [
                        ("kind", json!(it.kind)),
                        ("seq", json!(it.seq)),
                        ("gateway", json!(gateway)),
                        ("mode", json!(mode)),
                        ("answered_by", json!(by)),
                    ];
                    // Twice with these is refused, the whole batch with it.
                    if !tx.add_row(&item_meta, &l.id, &row).await? {
                        return Err(CommandError::Other(anyhow::anyhow!(
                            "licenses: an inquiry is named twice"
                        )));
                    }
                }
            }
            // What the finder searches, filters and orders by (v3).
            let counts = crate::facts::counts(
                l.items
                    .iter()
                    .map(|it| (it.kind.as_str(), it.label.as_str(), present(&it.mode))),
            );
            let folded =
                |text: Option<&str>| json!(crate::search::normalize_fa(text.unwrap_or_default()));
            let days = crate::facts::issue_working_days(present(&l.issue_duration));
            let row = [
                ("title_n", folded(Some(&l.title))),
                ("tags_n", folded(l.tags.as_deref())),
                ("issuer_n", folded(l.issuer.as_deref())),
                ("requirement_count", json!(counts.requirements)),
                ("offline_check_count", json!(counts.offline_checks)),
                ("issue_working_days", json!(days)),
            ];
            // Dropped above; a licence twice in one batch was dropped again.
            tx.add_row(&finder, &l.id, &row).await?;
            if let Some(receivers) = present(&l.receiver_types) {
                let (person, company, foreign) = applicant_flags(receivers);
                let row = [
                    ("receiver_types", json!(receivers)),
                    ("for_person", json!(person)),
                    ("for_company", json!(company)),
                    ("for_foreign", json!(foreign)),
                ];
                tx.add_row(&license_meta, &l.id, &row).await?;
            }
        }
        for s in &input.sectors {
            let row = [("name", json!(s.name.trim()))];
            if !tx.add_row(&sector, s.slug.trim(), &row).await? {
                tx.set_row(&sector, s.slug.trim(), &row).await?;
            }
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
