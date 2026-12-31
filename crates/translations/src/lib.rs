//! What a translator sees for one record in one language: every field of the
//! base text with its translation, and the translations whose base text is
//! gone. Read by the dashboard (`GET /v1/translations/...`) and by
//! `karb translations missing`; writing stays with `translation.set`.

use karb_core::sdk::{
    Address, Answer, CommandError, FieldErrors, ModuleBuilder, Refuse, Request, Value, Who,
    anyhow::{Context, anyhow},
    async_trait, json,
};
use serde::{Deserialize, Serialize};

/// The one module that may ask `kernel.translation`.
pub const MANIFEST: &str = "id = 'translations'
label = 'translations'
version = '0.1.0'
kernel = '>=0.0.1'
asks = ['kernel.translation']";

pub fn register(m: &mut ModuleBuilder) {
    m.address(Seen);
}

/// One field of the base text.
#[derive(Debug, Deserialize)]
pub struct Base {
    pub path: String,
    pub text: String,
    /// What a translation of this text remembers.
    pub hash: String,
}

/// One field that has been translated.
#[derive(Debug, Deserialize)]
pub struct Told {
    pub path: String,
    pub text: String,
    pub source_hash: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    /// The text in the site's base language; `None` for an orphan.
    pub base: Option<String>,
    pub text: Option<String>,
    /// `missing`, `done`, `stale` (translated from text that has since
    /// changed, still shown) or `orphan` (its base text is gone).
    pub state: &'static str,
}

/// The base fields in their order, then what is left of the translation.
pub fn rows(base: &[Base], told: &[Told]) -> Vec<Row> {
    let mut rows = Vec::with_capacity(base.len());
    for b in base {
        let found = told.iter().find(|t| t.path == b.path);
        let found = found.filter(|t| !t.text.is_empty());
        let state = match found {
            None => "missing",
            Some(t) if t.source_hash != b.hash => "stale",
            Some(_) => "done",
        };
        rows.push(Row {
            path: b.path.clone(),
            base: Some(b.text.clone()),
            text: found.map(|t| t.text.clone()),
            state,
        });
    }
    let gone = told
        .iter()
        .filter(|t| base.iter().all(|b| b.path != t.path));
    rows.extend(gone.map(|t| Row {
        path: t.path.clone(),
        base: None,
        text: Some(t.text.clone()),
        state: "orphan",
    }));
    rows
}

/// `GET /v1/translations/{lang}/{type}/{id}`.
struct Seen;

#[async_trait]
impl Address for Seen {
    fn path(&self) -> &'static str {
        "/v1/translations/{lang}/{type}/{id}"
    }

    fn who(&self) -> Who {
        Who::Person(&["translation:write"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let asked = json!({
            "lang": req.param("lang"),
            "type": req.param("type"),
            "id": req.param("id"),
        });
        let mut read = req.read().await?;
        let found = read.ask("kernel.translation", asked).await?;
        let found = found.context("kernel.translation: no answer");
        let body = seen(found.map_err(CommandError::Other)?)?;
        Ok(Answer::Data { status: 200, body })
    }
}

fn seen(found: Value) -> Result<Value, CommandError> {
    #[derive(Deserialize)]
    struct Found {
        enabled: bool,
        published: bool,
        base: Vec<Base>,
        told: Vec<Told>,
    }
    let found: Found =
        serde_json::from_value(found).map_err(|e| CommandError::Other(anyhow!(e)))?;
    if !found.enabled {
        let mut errors = FieldErrors::default();
        errors.insert(
            "/lang".to_owned(),
            "translation.lang_off".to_owned(),
            "this language is not enabled for the site".to_owned(),
        );
        return Err(CommandError::Invalid(errors));
    }
    Ok(json!({"published": found.published, "fields": rows(&found.base, &found.told)}))
}
