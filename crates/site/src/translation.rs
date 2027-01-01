//! Translations kept beside the record they translate (ADR 0028, slice 2a).
//! A translation is a set of text fields keyed by a path (`title`,
//! `block:<id>/<prop>`), each remembering a hash of the base text it was
//! made from, so a changed source can be flagged stale.

pub use karb_tree::translation_text::{FieldValue, Merged, Translation, merge, source_hash};

use crate::Post;
use crate::store::translation as store_of;
use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::entity::Entity;
use karb_core::eventlog::{self, NewEvent};
use karb_core::settings::SettingsGroup;
use karb_core::settings::languages::Languages;
use karb_core::site::Page;
use karb_core::site::translatable;
use karb_core::text::{Lang, normalize_on_save_in};
use karb_pages::settings::{chrome::ChromeSettings, site::SiteSettings};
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
    let row = store_of::row(conn, target_type, target_id, lang.as_str()).await?;
    row.map(|(data, published)| {
        Ok(Translation {
            fields: serde_json::from_str(&data)?,
            published: published != 0,
        })
    })
    .transpose()
}

/// The record a translation belongs to, as JSON. `page` takes a page id;
/// `settings` takes the group `site` or `chrome` (its defaults until saved).
async fn load(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
) -> Result<Value, CommandError> {
    let (of, default) = match (target_type, target_id) {
        ("page", _) => (store_of::Of::Page, None),
        ("post", _) => (store_of::Of::Post, None),
        ("settings", "site") => (store_of::Of::Settings, default_of::<SiteSettings>()),
        ("settings", "chrome") => (store_of::Of::Settings, default_of::<ChromeSettings>()),
        _ => {
            return Err(bad(
                "/target_type",
                "translation.target",
                "translate a `page`, a `post`, or `settings` `site` / `chrome`".into(),
            ));
        }
    };
    let row = store_of::record(conn, of, target_id).await.map_err(db)?;
    match (row, default) {
        (Some(json), _) => serde_json::from_str(&json).map_err(|e| CommandError::Other(e.into())),
        (None, Some(d)) => Ok(d),
        (None, None) => Err(CommandError::EntityNotFound),
    }
}

/// A settings group's default, as stored JSON.
fn default_of<G: SettingsGroup>() -> Option<Value> {
    serde_json::to_value(G::default()).ok()
}

fn fields_of(target_type: &str, target_id: &str, v: &Value) -> Fields {
    match (target_type, target_id) {
        ("page", _) => translatable::page_fields(v),
        ("post", _) => translatable::post_fields(v),
        ("settings", "site") => translatable::site_fields(v),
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
        ("page", _) => translatable::apply_page(&mut shown, &m.values),
        ("post", _) => translatable::apply_post(&mut shown, &m.values),
        ("settings", "site") => translatable::apply_site(&mut shown, &m.values),
        _ => translatable::apply_chrome(&mut shown, &m.values),
    }
    let named = |found: Vec<(String, String)>| -> Vec<String> {
        let name = |(p, c)| format!("{p} ({c})");
        found.into_iter().map(name).collect()
    };
    let list = |v: &Value| match (target_type, target_id) {
        ("page", _) => named(Page::check(v)),
        ("post", _) => [named(Post::check(v)), schema_problems::<Post>(v)].concat(),
        ("settings", "site") => schema_problems::<SiteSettings>(v),
        _ => schema_problems::<ChromeSettings>(v),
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
    karb_base::validate::schema_errors(&validator, v)
        .into_iter()
        .map(|(p, _, m)| format!("{p}: {m}"))
        .collect()
}

pub(crate) async fn languages_in(conn: &mut SqliteConnection) -> Result<Languages, CommandError> {
    let row = store_of::languages(conn).await.map_err(db)?;
    Ok(row
        .and_then(|v| serde_json::from_str(&v).ok())
        .and_then(|v| karb_core::settings::typed_group(v).ok())
        .unwrap_or_default())
}

#[derive(serde::Deserialize, JsonSchema)]
pub struct SetInput {
    /// `page` or `settings`.
    pub target_type: String,
    /// A page id, or the settings group `site` / `chrome`.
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
        let mut tx = karb_core::db::begin_write_in(&self.0).await.map_err(db)?;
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
        let m = merge(&base, &tr);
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
        let row = store_of::Row {
            target_type: &i.target_type,
            target_id: &i.target_id,
            lang: i.lang.as_str(),
            data: serde_json::to_string(&tr.fields).map_err(|e| CommandError::Other(e.into()))?,
            published: i64::from(tr.published),
            updated_at: karb_core::clock::to_db(ctx.clock.now()),
            updated_by: &ctx.actor.sub,
        };
        store_of::put(&mut tx, row).await.map_err(db)?;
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
        let mut tx = karb_core::db::begin_write_in(&self.0).await.map_err(db)?;
        let n = store_of::remove(&mut tx, &i.target_type, &i.target_id, i.lang.as_str())
            .await
            .map_err(db)?;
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
