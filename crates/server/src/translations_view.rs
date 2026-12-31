//! `karb translations missing`, and the two commands that write a translation.
//! What a translator's screen reads is `karb-translations`.

use karb_core::text::Lang;
use karb_core::translation;
use karb_translations::{Base, Told};
use sqlx::SqliteConnection;

/// The paths of one record that are missing or stale, with their base text.
async fn left(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
    lang: Lang,
) -> anyhow::Result<serde_json::Map<String, serde_json::Value>> {
    let base = translation::base_fields(conn, target_type, target_id)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let said = translation::get(conn, target_type, target_id, lang)
        .await?
        .unwrap_or_default();
    let base: Vec<Base> = base
        .into_iter()
        .map(|(path, text)| Base {
            path,
            hash: translation::source_hash(&text),
            text,
        })
        .collect();
    let told: Vec<Told> = said
        .fields
        .into_iter()
        .map(|(path, f)| Told {
            path,
            text: f.text,
            source_hash: f.source_hash,
        })
        .collect();
    let rows = karb_translations::rows(&base, &told).into_iter();
    Ok(rows
        .filter(|r| matches!(r.state, "missing" | "stale"))
        .filter_map(|r| Some((r.path, r.base?.into())))
        .collect())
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
        let fields = left(&mut conn, ty, &id, lang).await?;
        if !fields.is_empty() {
            out.push(serde_json::json!({"target": name, "lang": lang, "fields": fields}));
        }
    }
    Ok(out)
}

/// Writing and removing a translation.
pub(crate) fn register(m: &mut karb_core::module::ModuleBuilder, pool: &sqlx::SqlitePool) {
    m.command(translation::SetTranslation::new(pool.clone()));
    m.command(translation::DeleteTranslation::new(pool.clone()));
}
