//! The studio as a karb module: a stored carousel is created, edited by a
//! change of ops with a base version, previewed and exported.

use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_studio::{Composition, Studio, TYPE, starter_carousel};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Studio)]).await
}

fn starter() -> Value {
    serde_json::to_value(starter_carousel()).unwrap()
}

async fn create(site: &TestSite) -> String {
    site.create(
        TYPE,
        json!({"title": "معرفی کلینیک", "document": starter()}),
    )
    .await
    .unwrap()
}

fn page_ops(page: u32, title: &str, body: &str, bg: &str) -> Value {
    json!([
        {"op": "add_item", "track": "title", "item": {
            "id": format!("t{page}"), "at": {"page": page},
            "content": {"type": "text", "text": title},
            "props": {"role": "title", "background": bg, "color": "#ffffff"}}},
        {"op": "add_item", "track": "body", "item": {
            "id": format!("b{page}"), "at": {"page": page},
            "content": {"type": "text", "text": body},
            "props": {"role": "body", "color": "#ffffff"}}},
    ])
}

fn document(row: &Value) -> Composition {
    serde_json::from_value(row["data"]["document"].clone()).unwrap()
}

fn code(e: &CommandError, pointer: &str) -> String {
    match e {
        CommandError::Invalid(f) => f.codes.get(pointer).cloned().unwrap_or_default(),
        other => panic!("expected a field error, got {other:?}"),
    }
}

#[tokio::test]
async fn a_carousel_is_created_and_edited_page_by_page() {
    let site = site().await;
    let id = create(&site).await;
    let row = site.get(TYPE, &id).await.unwrap();
    assert_eq!(row["version"], 1);
    assert_eq!(document(&row).page_count(), 0);

    let out = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1,
                   "ops": page_ops(0, "کلینیک تابان", "نوبت‌دهی آنلاین", "#0f766e")}),
        )
        .await
        .unwrap();
    assert_eq!(out, json!({"id": id, "version": 2, "pages": 1}));

    let mut ops = page_ops(1, "سه گام ساده", "نام و موبایل", "#1d4ed8");
    ops.as_array_mut().unwrap().extend(
        page_ops(2, "همین امروز", "نوبت بگیرید", "#7c2d12")
            .as_array()
            .unwrap()
            .clone(),
    );
    let out = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 2, "ops": ops}),
        )
        .await
        .unwrap();
    assert_eq!(out["version"], 3);
    assert_eq!(out["pages"], 3);
    let row = site.get(TYPE, &id).await.unwrap();
    assert_eq!(row["data"]["title"], "معرفی کلینیک");
    assert_eq!(document(&row).page_count(), 3);
}

#[tokio::test]
async fn a_stale_base_is_a_conflict_and_changes_nothing() {
    let site = site().await;
    let id = create(&site).await;
    let change = |base: i64| {
        let site = &site;
        let id = id.clone();
        async move {
            site.run(
                "studio_composition.change",
                json!({"id": id, "base": base, "ops": page_ops(0, "یک", "دو", "#000000")}),
            )
            .await
        }
    };
    change(1).await.unwrap();
    let err = change(1).await.unwrap_err();
    assert!(
        matches!(err, CommandError::EntityConflict { current: 2 }),
        "{err:?}"
    );
    assert_eq!(site.get(TYPE, &id).await.unwrap()["version"], 2);
}

#[tokio::test]
async fn a_refused_change_leaves_the_carousel_as_it_was() {
    let site = site().await;
    let id = create(&site).await;
    let before = site.get(TYPE, &id).await.unwrap();

    // An op that cannot apply: the error names the op, by index.
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1, "ops": [{"op": "remove_item", "id": "nobody"}]}),
        )
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/ops/0"), "studio.edit.item_not_found");

    // A result that breaks a rule: two items on one page of one track.
    let mut ops = page_ops(0, "یک", "دو", "#000000");
    ops.as_array_mut().unwrap().push(json!(
        {"op": "add_item", "track": "title", "item": {
            "id": "again", "at": {"page": 0}, "content": {"type": "text", "text": "سه"}}}));
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1, "ops": ops}),
        )
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/ops"), "studio.page.overlap");

    // A presentation value outside the small set the renderer reads.
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1,
                   "ops": page_ops(0, "یک", "دو", "url(https://example.com/x.png)")}),
        )
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/ops"), "studio.props.color");

    // More text than one page draws.
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1,
                   "ops": page_ops(0, "یک", &"ب".repeat(2001), "#000000")}),
        )
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/ops"), "studio.page.budget");

    // An op of an unknown shape, and no ops at all.
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1, "ops": [{"op": "fetch", "url": "https://example.com"}]}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
    let err = site
        .run(
            "studio_composition.change",
            json!({"id": id, "base": 1, "ops": []}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");

    assert_eq!(site.get(TYPE, &id).await.unwrap(), before);

    let err = site
        .run(
            "studio_composition.change",
            json!({"id": "missing", "base": 1, "ops": page_ops(0, "یک", "دو", "#000000")}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::EntityNotFound), "{err:?}");
}

/// The record's own create and update check the document too: nothing
/// invalid is ever stored, whichever command wrote it.
#[tokio::test]
async fn the_record_refuses_a_broken_document() {
    let site = site().await;
    let err = site
        .create(TYPE, json!({"title": "خراب", "document": {"format": 9}}))
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/data/document"), "studio.document.shape");

    let mut doc = starter();
    doc["canvas"] = json!({"width": 0, "height": 10});
    let err = site
        .create(TYPE, json!({"title": "خراب", "document": doc}))
        .await
        .unwrap_err();
    assert_eq!(code(&err, "/data/document"), "studio.canvas.size");
}

/// Every saved state is a version in the kernel's document store (ADR 0043),
/// numbered by the record's own version.
#[tokio::test]
async fn every_save_keeps_a_document_version() {
    let site = site().await;
    let id = create(&site).await;
    site.run(
        "studio_composition.change",
        json!({"id": id, "base": 1, "ops": page_ops(0, "یک", "دو", "#000000")}),
    )
    .await
    .unwrap();
    let versions: Vec<(i64,)> = sqlx::query_as(
        "SELECT version FROM document_version WHERE kind = ? AND id = ? ORDER BY version",
    )
    .bind(TYPE)
    .bind(&id)
    .fetch_all(site.pool())
    .await
    .unwrap();
    assert_eq!(versions, [(1,), (2,)]);

    let row = site.get(TYPE, &id).await.unwrap();
    site.run(
        "studio_composition.delete",
        json!({"id": id, "version": row["version"]}),
    )
    .await
    .unwrap();
    let (left,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM document_version WHERE kind = ? AND id = ?")
            .bind(TYPE)
            .bind(&id)
            .fetch_one(site.pool())
            .await
            .unwrap();
    assert_eq!(left, 0);
}

/// An agent's edit waits for a person; the log holds no text of the carousel.
#[tokio::test]
async fn an_agent_needs_approval_and_events_carry_no_text() {
    let site = site().await;
    let id = create(&site).await;
    let err = site
        .run_as(
            &site.agent(),
            "studio_composition.change",
            json!({"id": id, "base": 1, "ops": page_ops(0, "یک", "دو", "#000000")}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");

    site.run(
        "studio_composition.change",
        json!({"id": id, "base": 1, "ops": page_ops(0, "متن محرمانه", "بدنه", "#000000")}),
    )
    .await
    .unwrap();
    let events = site.events(&id).await;
    let names: Vec<_> = events.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        names,
        ["studio_composition.created", "studio_composition.updated"]
    );
    for (_, after) in &events {
        let after = after.clone().unwrap_or_default();
        assert!(
            !after.contains("محرمانه") && !after.contains("معرفی"),
            "{after}"
        );
    }
}

/// Create, edit, preview and export of one carousel, end to end in the
/// module: the preview of a page and the exported page are the same bytes.
#[cfg(feature = "takumi")]
#[tokio::test]
async fn one_carousel_from_create_to_export() {
    use karb_module_studio::{PageRenderer, TakumiRenderer, render_all};

    let site = site().await;
    let id = create(&site).await;
    let mut ops = page_ops(0, "کلینیک تابان", "نوبت‌دهی آنلاین، ۲۴ ساعته", "#0f766e");
    for extra in [
        page_ops(1, "سه گام ساده", "نام، موبایل و ساعت دلخواه", "#1d4ed8"),
        page_ops(2, "همین امروز", "از نشانی سایت نوبت بگیرید", "#7c2d12"),
    ] {
        ops.as_array_mut()
            .unwrap()
            .extend(extra.as_array().unwrap().clone());
    }
    site.run(
        "studio_composition.change",
        json!({"id": id, "base": 1, "ops": ops}),
    )
    .await
    .unwrap();
    // An edit: the second page's body.
    site.run(
        "studio_composition.change",
        json!({"id": id, "base": 2, "ops": [
            {"op": "set_content", "id": "b1", "content": {"type": "text", "text": "فقط سه گام"}}]}),
    )
    .await
    .unwrap();

    let doc = document(&site.get(TYPE, &id).await.unwrap());
    let renderer = TakumiRenderer::new();
    let preview = renderer.render_page(&doc, 1).unwrap();
    assert_eq!(&preview[..8], b"\x89PNG\r\n\x1a\n");
    let exported = render_all(&renderer, &doc).unwrap();
    assert_eq!(exported.len(), 3);
    assert_eq!(exported[1], preview);
}
