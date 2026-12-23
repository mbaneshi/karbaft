//! Translations kept beside the record they translate (ADR 0028, slice 2a).
//! A translation is a set of text fields keyed by a path (`title`,
//! `block:<id>/<prop>`), each remembering a hash of the base text it was
//! made from, so a changed source can be flagged stale.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldValue {
    pub text: String,
    /// `source_hash` of the base text this was translated from.
    pub source_hash: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translation {
    pub fields: BTreeMap<String, FieldValue>,
    pub published: bool,
}

/// The first 16 hex digits of the SHA-256 of `text`.
pub fn source_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().take(8).fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::Entity;
use crate::eventlog::{self, NewEvent};
use crate::settings::languages::Languages;
use crate::settings::site::SiteSettings;
use crate::site::translatable::{self, Merged};
use crate::site::{ChromeSettings, FooterSettings, Post, page::Page};
use crate::text::{Lang, normalize_on_save_in};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};

type Fields = Vec<(String, String)>;

fn bad(pointer: &str, code: &str, message: String) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message);
    CommandError::Invalid(e)
}

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

pub async fn get(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
    lang: Lang,
) -> anyhow::Result<Option<Translation>> {
    let row: Option<(String, i64)> = sqlx::query_as(
        "SELECT data, published FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?",
    )
    .bind(target_type)
    .bind(target_id)
    .bind(lang.as_str())
    .fetch_optional(&mut *conn)
    .await?;
    row.map(|(data, published)| {
        Ok(Translation {
            fields: serde_json::from_str(&data)?,
            published: published != 0,
        })
    })
    .transpose()
}

/// The record a translation belongs to, as JSON. `page` takes a page id;
/// `settings` takes the group `site`, `chrome` or `footer` (its defaults until
/// saved).
async fn load(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
) -> Result<Value, CommandError> {
    let (sql, default) = match (target_type, target_id) {
        ("page", _) => ("SELECT data FROM site_page WHERE id = ?", None),
        ("post", _) => ("SELECT data FROM site_post WHERE id = ?", None),
        ("settings", "site") => (
            r#"SELECT value FROM settings WHERE "group" = ?"#,
            serde_json::to_value(SiteSettings::default()).ok(),
        ),
        ("settings", "chrome") => (
            r#"SELECT value FROM settings WHERE "group" = ?"#,
            serde_json::to_value(ChromeSettings::default()).ok(),
        ),
        ("settings", "footer") => (
            r#"SELECT value FROM settings WHERE "group" = ?"#,
            serde_json::to_value(FooterSettings::default()).ok(),
        ),
        _ => {
            return Err(bad(
                "/target_type",
                "translation.target",
                "translate a `page`, a `post`, or `settings` `site` / `chrome` / `footer`".into(),
            ));
        }
    };
    let row: Option<String> = sqlx::query_scalar(sql)
        .bind(target_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(db)?;
    match (row, default) {
        (Some(json), _) => serde_json::from_str(&json).map_err(|e| CommandError::Other(e.into())),
        (None, Some(d)) => Ok(d),
        (None, None) => Err(CommandError::EntityNotFound),
    }
}

fn fields_of(target_type: &str, target_id: &str, v: &Value) -> Fields {
    match (target_type, target_id) {
        ("page", _) => translatable::page_fields(v),
        ("post", _) => translatable::post_fields(v),
        ("settings", "site") => translatable::site_fields(v),
        ("settings", "footer") => translatable::footer_fields(v),
        _ => translatable::chrome_fields(v),
    }
}

/// The translatable text of a record, as `(path, base text)`.
pub async fn base_fields(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
) -> Result<Fields, CommandError> {
    let v = load(conn, target_type, target_id).await?;
    Ok(fields_of(target_type, target_id, &v))
}

/// What the translation would break if shown: the record with the merged
/// text, checked like the owner's own edit. Problems the base text already
/// has are not the translator's.
fn problems(target_type: &str, target_id: &str, src: &Value, m: &Merged) -> Vec<String> {
    let mut shown = src.clone();
    match (target_type, target_id) {
        ("page", _) => translatable::apply_page(&mut shown, m),
        ("post", _) => translatable::apply_post(&mut shown, m),
        ("settings", "site") => translatable::apply_site(&mut shown, m),
        ("settings", "footer") => translatable::apply_footer(&mut shown, m),
        _ => translatable::apply_chrome(&mut shown, m),
    }
    let list = |v: &Value| -> Vec<String> {
        match (target_type, target_id) {
            ("page", _) => Page::check(v)
                .into_iter()
                .map(|(p, c)| format!("{p} ({c})"))
                .collect(),
            ("post", _) => Post::check(v)
                .into_iter()
                .map(|(p, c)| format!("{p} ({c})"))
                .chain(schema_problems::<Post>(v))
                .collect(),
            ("settings", "site") => schema_problems::<SiteSettings>(v),
            ("settings", "footer") => schema_problems::<FooterSettings>(v),
            _ => schema_problems::<ChromeSettings>(v),
        }
    };
    let before = list(src);
    list(&shown)
        .into_iter()
        .filter(|p| !before.contains(p))
        .collect()
}

fn schema_problems<T: JsonSchema>(v: &Value) -> Vec<String> {
    let schema = serde_json::to_value(schemars::schema_for!(T)).unwrap_or_default();
    let Ok(validator) = jsonschema::validator_for(&schema) else {
        return vec![];
    };
    crate::validate::schema_errors(&validator, v)
        .into_iter()
        .map(|(p, _, m)| format!("{p}: {m}"))
        .collect()
}

async fn languages_in(conn: &mut SqliteConnection) -> Result<Languages, CommandError> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'languages'"#)
            .fetch_optional(&mut *conn)
            .await
            .map_err(db)?;
    Ok(row
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default())
}

#[derive(serde::Deserialize, JsonSchema)]
pub struct SetInput {
    /// `page` or `settings`.
    pub target_type: String,
    /// A page id, or the settings group `site` / `chrome` / `footer`.
    pub target_id: String,
    pub lang: Lang,
    /// Field path -> text in `lang`. An empty text removes the field.
    pub fields: std::collections::BTreeMap<String, String>,
    /// Show this language to visitors; every translatable field must be
    /// filled. Left out, the stored value stays (a new translation is a draft).
    #[serde(default)]
    pub published: Option<bool>,
}

pub struct SetTranslation(SqlitePool);

impl SetTranslation {
    pub fn new(pool: SqlitePool) -> SetTranslation {
        SetTranslation(pool)
    }
}

#[async_trait]
impl Command for SetTranslation {
    const NAME: &'static str = "translation.set";
    const DESCRIPTION: &'static str = "Set translated text for a page or the site name, tagline and menu in an enabled language; optionally publish it.";
    const PERMISSION: &'static str = "translation:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SetInput) -> Result<Value, CommandError> {
        let mut tx = self.0.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        if !languages_in(&mut tx).await?.enabled.contains(&i.lang) {
            return Err(bad(
                "/lang",
                "translation.lang_off",
                format!("{} is not switched on", i.lang.as_str()),
            ));
        }
        let src = load(&mut tx, &i.target_type, &i.target_id).await?;
        let base = fields_of(&i.target_type, &i.target_id, &src);
        let mut tr = get(&mut tx, &i.target_type, &i.target_id, i.lang)
            .await?
            .unwrap_or_default();
        for (path, text) in &i.fields {
            let Some((_, from)) = base.iter().find(|(p, _)| p == path) else {
                return Err(bad(
                    "/fields",
                    "translation.unknown_field",
                    format!("`{path}` is not translatable text of this record"),
                ));
            };
            if text.is_empty() {
                tr.fields.remove(path);
            } else {
                let text = normalize_on_save_in(i.lang, text);
                tr.fields.insert(
                    path.clone(),
                    FieldValue {
                        text,
                        source_hash: source_hash(from),
                    },
                );
            }
        }
        tr.published = i.published.unwrap_or(tr.published);
        let m = translatable::merge(&base, &tr);
        if let Some(p) = problems(&i.target_type, &i.target_id, &src, &m).first() {
            return Err(bad(
                "/fields",
                "translation.invalid",
                format!("the translated text does not fit: {p}"),
            ));
        }
        if tr.published {
            if base.iter().any(|(p, _)| !tr.fields.contains_key(p)) {
                return Err(bad(
                    "/published",
                    "translation.incomplete",
                    "every translatable field must be filled before publishing".into(),
                ));
            }
            if i.target_type == "page" && !translatable::untranslatable_blocks(&src).is_empty() {
                return Err(bad("/published", "translation.untranslatable", "the page has blocks whose text cannot be translated yet (blocks added by modules, such as the shop); keep it a draft".into()));
            }
        }
        let id = format!("{}:{}:{}", i.target_type, i.target_id, i.lang.as_str());
        sqlx::query(
            "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (target_type, target_id, lang) DO UPDATE SET data = excluded.data,
                 published = excluded.published, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
        )
        .bind(&i.target_type)
        .bind(&i.target_id)
        .bind(i.lang.as_str())
        .bind(serde_json::to_string(&tr.fields).map_err(|e| CommandError::Other(e.into()))?)
        .bind(i64::from(tr.published))
        .bind(crate::clock::to_db(ctx.clock.now()))
        .bind(&ctx.actor.sub)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        // Paths and flags only: the text itself never enters the log.
        let event = NewEvent {
            entity_type: "translation",
            entity_id: &id,
            event: "translation.set",
            before: None,
            after: Some(json!({"published": tr.published})),
            changed: Some(i.fields.keys().cloned().collect()),
        };
        eventlog::append(&mut tx, ctx, Some(Self::NAME), event).await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({"missing": m.missing, "stale": m.stale}))
    }
}

#[derive(serde::Deserialize, JsonSchema)]
pub struct DeleteInput {
    pub target_type: String,
    pub target_id: String,
    pub lang: Lang,
}

pub struct DeleteTranslation(SqlitePool);

impl DeleteTranslation {
    pub fn new(pool: SqlitePool) -> DeleteTranslation {
        DeleteTranslation(pool)
    }
}

#[async_trait]
impl Command for DeleteTranslation {
    const NAME: &'static str = "translation.delete";
    const DESCRIPTION: &'static str =
        "Delete the translation of a page or of the site settings in one language.";
    const PERMISSION: &'static str = "translation:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = DeleteInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: DeleteInput) -> Result<Value, CommandError> {
        let mut tx = self.0.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let n = sqlx::query(
            "DELETE FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?",
        )
        .bind(&i.target_type)
        .bind(&i.target_id)
        .bind(i.lang.as_str())
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if n == 0 {
            return Err(CommandError::NotFound("translation".into()));
        }
        let id = format!("{}:{}:{}", i.target_type, i.target_id, i.lang.as_str());
        let event = NewEvent {
            entity_type: "translation",
            entity_id: &id,
            event: "translation.delete",
            before: None,
            after: None,
            changed: None,
        };
        eventlog::append(&mut tx, ctx, Some(Self::NAME), event).await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({"deleted": true}))
    }
}
