//! What a translator sees for one record in one language: every field of the
//! base text with its translation, and the translations whose base text is
//! gone. Read by the dashboard (`GET /v1/translations/...`) and by
//! `karb translations missing`; writing stays with `translation.set`.

use karb_core::command::CommandError;
use karb_core::settings::SettingsStore;
use karb_core::text::Lang;
use karb_site::translation;
use serde::Serialize;
use sqlx::SqliteConnection;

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

#[derive(Debug, Serialize)]
pub struct View {
    pub published: bool,
    pub fields: Vec<Row>,
}

pub async fn view(
    store: &SettingsStore,
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
    lang: Lang,
) -> Result<View, CommandError> {
    let base = translation::base_fields(store, conn, target_type, target_id).await?;
    let tr = translation::get(conn, target_type, target_id, lang)
        .await
        .map_err(CommandError::Other)?
        .unwrap_or_default();
    let mut fields = Vec::with_capacity(base.len());
    for (path, from) in &base {
        let found = tr.fields.get(path).filter(|f| !f.text.is_empty());
        let state = match found {
            None => "missing",
            Some(f) if f.source_hash != translation::source_hash(from) => "stale",
            Some(_) => "done",
        };
        fields.push(Row {
            path: path.clone(),
            base: Some(from.clone()),
            text: found.map(|f| f.text.clone()),
            state,
        });
    }
    for (path, f) in &tr.fields {
        if !base.iter().any(|(p, _)| p == path) {
            fields.push(Row {
                path: path.clone(),
                base: None,
                text: Some(f.text.clone()),
                state: "orphan",
            });
        }
    }
    Ok(View {
        published: tr.published,
        fields,
    })
}

/// A ready-to-fill import file (`karb translations import`): one row per
/// record that has something left to translate, each missing or stale field
/// holding its base text. Site name and chrome come first, then pages.
pub async fn missing(
    state: &crate::app::AppState,
    lang: Lang,
) -> anyhow::Result<Vec<serde_json::Value>> {
    let mut conn = state.pool.acquire().await?;
    let mut targets: Vec<_> = ["site", "chrome"]
        .map(|g| ("settings", g.to_owned(), format!("settings:{g}")))
        .into();
    for (ty, sql) in [
        (
            "page",
            "SELECT id, json_extract(data, '$.slug') FROM site_page ORDER BY created_at, id",
        ),
        (
            "post",
            "SELECT id, json_extract(data, '$.slug') FROM site_post ORDER BY created_at, id",
        ),
    ] {
        let rows: Vec<(String, String)> = sqlx::query_as(sql).fetch_all(&mut *conn).await?;
        targets.extend(
            rows.into_iter()
                .map(|(id, slug)| (ty, id, format!("{ty}:{slug}"))),
        );
    }
    let mut out = vec![];
    for (ty, id, name) in targets {
        let v = view(&state.settings, &mut conn, ty, &id, lang).await?;
        let fields: serde_json::Map<String, serde_json::Value> = v
            .fields
            .iter()
            .filter(|r| matches!(r.state, "missing" | "stale"))
            .filter_map(|r| Some((r.path.clone(), r.base.clone()?.into())))
            .collect();
        if !fields.is_empty() {
            out.push(serde_json::json!({"target": name, "lang": lang, "fields": fields}));
        }
    }
    Ok(out)
}

/// Writing and removing a translation.
pub(crate) fn register(
    m: &mut karb_core::module::ModuleBuilder,
    pool: &sqlx::SqlitePool,
    store: &translation::Store,
) {
    m.command(translation::SetTranslation::new(
        pool.clone(),
        store.clone(),
    ));
    m.command(translation::DeleteTranslation::new(pool.clone()));
}
