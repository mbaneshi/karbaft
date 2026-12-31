use super::*;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, CommandError, json, sqlx};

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
    json!({"post_id": id, "post_version": 1})
}

async fn status(site: &TestSite) -> String {
    let list = site
        .run("content.publication.list", json!({}))
        .await
        .unwrap();
    list["items"][0]["state"].as_str().unwrap().to_owned()
}

/// The site's own job that delivers what the owner sent.
fn job() -> Actor {
    Actor::job(&["content:deliver"])
}

async fn claim(site: &TestSite) -> karb_core::sdk::Value {
    site.run_as(&job(), "content.publication.claim", json!({}))
        .await
        .unwrap()["next"]
        .clone()
}

async fn finish(site: &TestSite, id: &karb_core::sdk::Value, ending: &str) {
    site.run_as(
        &job(),
        "content.publication.finish",
        json!({"id": id, "ending": ending}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_press_queues_the_post_once_and_records_it() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    assert!(claim(&site).await.is_null(), "nothing leaves by itself");

    let out = site.confirm("content.post.send", send(&id)).await.unwrap();
    assert_eq!(out["already"], json!(false));
    assert!(site.outbox().await.is_empty(), "never through the outbox");

    // A second press queues nothing, whatever it carries.
    let again = site
        .confirm(
            "content.post.send",
            json!({"post_id": id, "post_version": 1, "text": "دیگر", "again": true}),
        )
        .await
        .unwrap();
    assert_eq!(again["already"], json!(true));
    assert_eq!(again["publication"]["id"], out["publication"]["id"]);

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
    assert_eq!(item["state"], "queued");
    assert!(item["sent_at"].as_str().is_some_and(|t| !t.is_empty()));

    let next = claim(&site).await;
    assert_eq!(next["handle"], "@ourshop");
    assert_eq!(next["text"], "عنوان\n\nمتن نوشته");
    assert_eq!(status(&site).await, "sending");
    assert!(claim(&site).await.is_null(), "taken once");
    finish(&site, &next["id"], "sent").await;
    assert_eq!(status(&site).await, "sent");
}

#[tokio::test]
async fn the_owners_own_text_is_what_goes_and_what_is_recorded() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let out = site
        .confirm(
            "content.post.send",
            json!({"post_id": id, "post_version": 1, "text": "کوتاه"}),
        )
        .await
        .unwrap();
    assert_eq!(out["publication"]["text"], "کوتاه");
    assert_eq!(claim(&site).await["text"], "کوتاه");
}

#[tokio::test]
async fn only_an_unclear_send_needs_again_and_a_refused_one_does_not() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let resend = json!({"post_id": id, "post_version": 1, "again": true});
    for (ending, plain_press_sends) in [("refused", true), ("unclear", false)] {
        site.confirm("content.post.send", resend.clone())
            .await
            .unwrap();
        let next = claim(&site).await;
        finish(&site, &next["id"], ending).await;
        assert_eq!(status(&site).await, ending);
        assert!(claim(&site).await.is_null(), "nothing is tried by itself");
        let out = site.confirm("content.post.send", send(&id)).await.unwrap();
        assert_eq!(out["already"], json!(!plain_press_sends), "{ending}");
        if plain_press_sends {
            let next = claim(&site).await;
            finish(&site, &next["id"], "unclear").await;
        }
    }
    let out = site.confirm("content.post.send", resend).await.unwrap();
    assert_eq!(out["already"], json!(false));
    assert_eq!(status(&site).await, "queued");
}

#[tokio::test]
async fn a_send_nobody_answered_for_ends_unclear() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    site.confirm("content.post.send", send(&id)).await.unwrap();
    assert!(!claim(&site).await.is_null());
    // The process stopped here: the row is as the claim left it, long ago.
    sqlx::query("UPDATE content_publication SET claimed_at = '2020-01-01T00:00:00+00:00'")
        .execute(site.pool())
        .await
        .unwrap();
    assert!(claim(&site).await.is_null());
    assert_eq!(status(&site).await, "unclear");
}

#[tokio::test]
async fn a_changed_post_is_not_sent_and_one_taken_back_does_not_go() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let err = site
        .confirm(
            "content.post.send",
            json!({"post_id": id, "post_version": 2}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    site.confirm("content.post.send", send(&id)).await.unwrap();
    sqlx::query("UPDATE site_post SET data = json_set(data, '$.published', json('false'))")
        .execute(site.pool())
        .await
        .unwrap();
    assert!(claim(&site).await.is_null());
    assert_eq!(status(&site).await, "refused");
}

#[tokio::test]
async fn a_post_that_cannot_go_is_refused_and_nothing_is_queued() {
    let site = site().await;
    let draft = post(&site, "draft", false).await;
    let ready = post(&site, "ready", true).await;
    // No channel yet, then one that is switched off.
    for _ in 0..2 {
        let err = site.confirm("content.post.send", send(&ready)).await;
        assert_eq!(err.unwrap_err().code(), "validation.failed");
        channel(&site, false).await;
    }
    channel(&site, true).await;
    for input in [
        send(&draft),
        json!({"post_id": ready, "post_version": 1, "text": "  "}),
        json!({"post_id": ready, "post_version": 1, "text": "ا".repeat(4097)}),
    ] {
        let err = site.confirm("content.post.send", input).await.unwrap_err();
        assert_eq!(err.code(), "validation.failed");
    }
    let err = site.confirm("content.post.send", send("nope")).await;
    assert!(matches!(err, Err(CommandError::EntityNotFound)));
    assert!(claim(&site).await.is_null());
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
    assert!(claim(&site).await.is_null());
}

#[tokio::test]
async fn the_owner_cannot_take_the_part_of_the_job() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    site.confirm("content.post.send", send(&id)).await.unwrap();
    let err = site.run("content.publication.claim", json!({})).await;
    assert!(
        matches!(err, Err(CommandError::Forbidden { .. })),
        "{err:?}"
    );
    let next = claim(&site).await;
    let err = site
        .run(
            "content.publication.finish",
            json!({"id": next["id"], "ending": "sent"}),
        )
        .await;
    assert!(
        matches!(err, Err(CommandError::Forbidden { .. })),
        "{err:?}"
    );
    assert_eq!(status(&site).await, "sending");
}

/// The door asks the owner with the text as it would go, and what is already
/// out asks for nothing new.
#[tokio::test]
async fn the_owner_is_asked_with_the_text_that_would_go() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let asked = async || match site.run("content.post.send", send(&id)).await {
        Err(CommandError::ConfirmationNeeded { preview, .. }) => preview,
        other => panic!("not asked: {other:?}"),
    };
    let preview = asked().await;
    assert_eq!(preview["after"]["text"], "عنوان\n\nمتن نوشته");
    assert_eq!(preview["after"]["handle"], "@ourshop");
    assert!(claim(&site).await.is_null());
    site.confirm("content.post.send", send(&id)).await.unwrap();
    let preview = asked().await;
    assert_eq!(preview["before"], preview["after"], "nothing more would go");
}

/// Two tries that both end unclear: what confirmed the second does not send
/// a third.
#[tokio::test]
async fn a_confirmation_is_for_one_try() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    let again = json!({"post_id": id, "post_version": 1, "again": true});
    let asked = async || match site.run("content.post.send", again.clone()).await {
        Err(CommandError::ConfirmationNeeded { preview, confirm }) => (preview, confirm),
        other => panic!("not asked: {other:?}"),
    };
    let mut before = asked().await;
    assert!(before.0["before"].is_null());
    for _ in 0..2 {
        site.confirm("content.post.send", again.clone())
            .await
            .unwrap();
        let next = claim(&site).await;
        finish(&site, &next["id"], "unclear").await;
        std::thread::sleep(std::time::Duration::from_millis(5));
        let now = asked().await;
        assert_eq!(now.0["before"]["state"], "unclear");
        assert!(now.0["before"]["sent_at"].is_string());
        assert_ne!(now.1, before.1, "the old confirmation still fits");
        before = now;
    }
}
