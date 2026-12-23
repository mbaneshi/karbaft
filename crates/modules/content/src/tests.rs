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
    json!({"post_id": id, "post_version": 1})
}

async fn status(site: &TestSite) -> String {
    let list = site
        .run("content.publication.list", json!({}))
        .await
        .unwrap();
    list["items"][0]["state"].as_str().unwrap().to_owned()
}

async fn claim(site: &TestSite) -> karb_core::sdk::Value {
    site.run("content.publication.claim", json!({}))
        .await
        .unwrap()["next"]
        .clone()
}

async fn finish(site: &TestSite, id: &karb_core::sdk::Value, ending: &str) {
    site.run(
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

    let out = site.run("content.post.send", send(&id)).await.unwrap();
    assert_eq!(out["already"], json!(false));
    assert!(site.outbox().await.is_empty(), "never through the outbox");

    // A second press queues nothing, whatever it carries.
    let again = site
        .run(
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
        .run(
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
        site.run("content.post.send", resend.clone()).await.unwrap();
        let next = claim(&site).await;
        finish(&site, &next["id"], ending).await;
        assert_eq!(status(&site).await, ending);
        assert!(claim(&site).await.is_null(), "nothing is tried by itself");
        let out = site.run("content.post.send", send(&id)).await.unwrap();
        assert_eq!(out["already"], json!(!plain_press_sends), "{ending}");
        if plain_press_sends {
            let next = claim(&site).await;
            finish(&site, &next["id"], "unclear").await;
        }
    }
    let out = site.run("content.post.send", resend).await.unwrap();
    assert_eq!(out["already"], json!(false));
    assert_eq!(status(&site).await, "queued");
}

#[tokio::test]
async fn a_send_nobody_answered_for_ends_unclear() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "a", true).await;
    site.run("content.post.send", send(&id)).await.unwrap();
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
        .run(
            "content.post.send",
            json!({"post_id": id, "post_version": 2}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    site.run("content.post.send", send(&id)).await.unwrap();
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
        let err = site.run("content.post.send", send(&ready)).await;
        assert_eq!(err.unwrap_err().code(), "validation.failed");
        channel(&site, false).await;
    }
    channel(&site, true).await;
    for input in [
        send(&draft),
        json!({"post_id": ready, "post_version": 1, "text": "  "}),
        json!({"post_id": ready, "post_version": 1, "text": "ا".repeat(4097)}),
    ] {
        let err = site.run("content.post.send", input).await.unwrap_err();
        assert_eq!(err.code(), "validation.failed");
    }
    let err = site.run("content.post.send", send("nope")).await;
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

async fn writer_on(site: &TestSite) {
    sqlx::query(
        "INSERT INTO settings (\"group\", value, version, updated_by, updated_at) \
         VALUES ('content_writer', '{\"enabled\":true}', 1, 'system', '2026-01-01T00:00:00.000Z')",
    )
    .execute(site.pool())
    .await
    .unwrap();
}

async fn start(site: &TestSite, subject: &str, note: &str) -> String {
    let input = json!({"subject": subject, "note": note});
    site.run("content.draft.start", input).await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn brief(site: &TestSite, id: &str) -> karb_core::sdk::Value {
    let input = json!({ "id": id });
    site.run_as(&site.agent(), "content.draft.brief", input)
        .await
        .unwrap()
}

async fn name_the_business(site: &TestSite, name: &str) {
    sqlx::query(
        "INSERT INTO settings (\"group\", value, version, updated_by, updated_at) \
         VALUES ('site', ?, 1, 'system', '2026-01-01T00:00:00.000Z')",
    )
    .bind(json!({ "name": name }).to_string())
    .execute(site.pool())
    .await
    .unwrap();
}

#[tokio::test]
async fn a_request_is_stored_and_its_brief_read_back() {
    let site = site().await;
    writer_on(&site).await;
    let id = start(&site, "چای تازه", "لحن صمیمی").await;
    // No name yet: the key is left out.
    assert_eq!(
        brief(&site, &id).await,
        json!({"subject": "چای تازه", "note": "لحن صمیمی"})
    );
    name_the_business(&site, &"ن".repeat(120)).await;
    assert_eq!(
        brief(&site, &id).await,
        json!({"subject": "چای تازه", "note": "لحن صمیمی", "business_name": "ن".repeat(100)})
    );
    let bare = site
        .run("content.draft.start", json!({"subject": "s"}))
        .await
        .unwrap();
    let id = bare["id"].as_str().unwrap();
    assert_eq!(brief(&site, id).await["note"], "");
    // Storing is all it does.
    assert!(site.outbox().await.is_empty());
}

#[tokio::test]
async fn a_request_is_kept_ninety_days() {
    let site = site().await;
    assert_eq!(site.def("draft_request").retention_days, Some(90));
}

#[tokio::test]
async fn a_bad_request_and_an_unknown_id_are_refused() {
    let site = site().await;
    for input in [
        json!({"subject": ""}),
        json!({"subject": "  "}),
        json!({"subject": "ا".repeat(201)}),
        json!({"subject": "s", "note": "ا".repeat(501)}),
    ] {
        let got = site.run("content.draft.start", input.clone()).await;
        assert!(got.is_err(), "{input}");
    }
    let got = site.run("content.draft.brief", json!({"id": "nope"})).await;
    assert!(matches!(got, Err(CommandError::EntityNotFound)), "{got:?}");
}

#[tokio::test]
async fn a_visitor_reads_no_brief_and_an_agent_starts_nothing_by_itself() {
    let site = site().await;
    writer_on(&site).await;
    let id = start(&site, "s", "").await;
    let mut visitor = site.visitor();
    visitor.perms = vec!["*:*".into()];
    let got = site
        .run_as(&visitor, "content.draft.brief", json!({ "id": id }))
        .await;
    assert!(
        matches!(got, Err(CommandError::Forbidden { .. })),
        "{got:?}"
    );
    let got = site
        .run_as(
            &site.agent(),
            "content.draft.start",
            json!({"subject": "s"}),
        )
        .await;
    assert!(matches!(got, Err(CommandError::NeedsApproval)), "{got:?}");
}

#[tokio::test]
async fn the_writer_is_off_until_turned_on_and_stores_ten_in_thirty_days() {
    let site = site().await;
    let input = json!({"subject": "s"});
    let got = site.run("content.draft.start", input.clone()).await;
    assert!(matches!(got, Err(CommandError::Invalid(_))), "{got:?}");
    writer_on(&site).await;
    let mut last = String::new();
    for _ in 0..MONTHLY_LIMIT {
        last = start(&site, "s", "").await;
    }
    // Deleting a request frees no place.
    let gone = json!({"id": last, "version": 1});
    site.run("draft_request.delete", gone).await.unwrap();
    let got = site.run("content.draft.start", input).await;
    assert!(matches!(got, Err(CommandError::Invalid(_))), "{got:?}");
}

#[tokio::test]
async fn a_request_names_a_service_or_a_product_that_is_there() {
    let site = site().await;
    writer_on(&site).await;
    for input in [
        json!({"subject": "s", "service_id": "a", "product_id": "b"}),
        // Neither module is here: nothing is found.
        json!({"subject": "s", "service_id": "a"}),
        json!({"subject": "s", "product_id": "b"}),
    ] {
        let got = site.run("content.draft.start", input.clone()).await;
        assert!(
            matches!(got, Err(CommandError::Invalid(_))),
            "{input} {got:?}"
        );
    }
}

#[tokio::test]
async fn a_send_starts_from_the_short_text_filed_with_the_post() {
    let site = site().await;
    channel(&site, true).await;
    let id = post(&site, "p1", true).await;
    let note = json!({"post_id": id, "short_text": "  کوتاه  "});
    site.run("content.post.note", note).await.unwrap();
    let out = site.run("content.post.send", send(&id)).await.unwrap();
    assert_eq!(out["publication"]["text"], "کوتاه");
}
