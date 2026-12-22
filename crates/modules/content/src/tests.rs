use super::*;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, json, sqlx};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Content)]).await
}

// `post` is a kernel type whose commands the server registers, so the row is
// written straight into its table.
async fn post(site: &TestSite, id: &str, published: bool) -> String {
    let data = json!({"slug": id, "title": "عنوان", "body": "متن نوشته", "published": published});
    sqlx::query(
        "INSERT INTO site_post (id, data, search_key, version, created_at, updated_at) \
         VALUES (?, ?, '', 1, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(data.to_string())
    .execute(site.pool())
    .await
    .unwrap();
    id.to_owned()
}

async fn channel(site: &TestSite, enabled: bool) {
    site.create(
        "channel_profile",
        json!({"channel": "bale", "handle": "@ourshop", "voice": "", "enabled": enabled}),
    )
    .await
    .unwrap();
}

fn send(id: &str) -> karb_core::sdk::Value {
    json!({"post_id": id})
}

#[tokio::test]
async fn a_press_queues_the_post_once_and_records_it() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    assert!(site.outbox().await.is_empty(), "nothing leaves by itself");

    let out = site.run("content.post.send", send(&id)).await.unwrap();
    assert_eq!(out["already"], json!(false));
    assert_eq!(
        site.outbox().await,
        vec![(
            "bale".to_owned(),
            "@ourshop".to_owned(),
            "عنوان\n\nمتن نوشته".to_owned()
        )]
    );

    // A second press sends nothing, whatever text it carries.
    let again = site
        .run("content.post.send", json!({"post_id": id, "text": "دیگر"}))
        .await
        .unwrap();
    assert_eq!(again["already"], json!(true));
    assert_eq!(again["publication"]["id"], out["publication"]["id"]);
    assert_eq!(site.outbox().await.len(), 1);

    let list = site
        .run("content.publication.list", json!({"post_id": id}))
        .await
        .unwrap();
    let item = &list["items"][0];
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(item["channel"], "bale");
    assert_eq!(item["handle"], "@ourshop");
    assert_eq!(item["text"], "عنوان\n\nمتن نوشته");
    assert_eq!(item["sent_by"], json!(site.owner().sub));
    assert_eq!(item["state"], "pending");
    assert!(item["sent_at"].as_str().is_some_and(|t| !t.is_empty()));
}

#[tokio::test]
async fn the_owners_own_text_is_what_goes_and_what_is_recorded() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let out = site
        .run("content.post.send", json!({"post_id": id, "text": "کوتاه"}))
        .await
        .unwrap();
    assert_eq!(out["publication"]["text"], "کوتاه");
    assert_eq!(site.outbox().await[0].2, "کوتاه");
}

#[tokio::test]
async fn a_post_that_cannot_go_is_refused_and_nothing_is_queued() {
    let site = site().await;
    let draft = post(&site, "draft", false).await;
    let ready = post(&site, "ready", true).await;
    // No channel yet, then one that is switched off.
    for _ in 0..2 {
        let err = site.run("content.post.send", send(&ready)).await;
        assert_eq!(err.unwrap_err().code(), "validation.failed");
        channel(&site, false).await;
    }
    channel(&site, true).await;
    for input in [
        send(&draft),
        json!({"post_id": ready, "text": "  "}),
        json!({"post_id": ready, "text": "ا".repeat(4097)}),
    ] {
        let err = site.run("content.post.send", input).await.unwrap_err();
        assert_eq!(err.code(), "validation.failed");
    }
    let err = site.run("content.post.send", send("nope")).await;
    assert!(matches!(err, Err(CommandError::EntityNotFound)));
    assert!(site.outbox().await.is_empty());
}

#[tokio::test]
async fn an_agent_and_a_visitor_cannot_send() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let err = site
        .run_as(&site.agent(), "content.post.send", send(&id))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
    let err = site
        .run_as(&site.visitor(), "content.post.send", send(&id))
        .await;
    assert!(err.is_err());
    assert!(site.outbox().await.is_empty());
}
