use super::*;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, Value, json};

/// [`resolve`] on the test site.
async fn found(site: &TestSite, now: DateTime<Utc>, key: &str) -> anyhow::Result<Option<KeyOwner>> {
    let read = async { Ok(site.read_as("mcp").await) };
    resolve(site.pool(), now, key, read).await
}

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Mcp)]).await
}

async fn new_key(site: &TestSite, label: &str) -> (String, String) {
    let out = site
        .run("mcp.key.create", json!({"label": label}))
        .await
        .expect("key is made");
    (
        out["id"].as_str().unwrap().to_owned(),
        out["key"].as_str().unwrap().to_owned(),
    )
}

#[tokio::test]
async fn a_key_resolves_to_the_person_who_made_it() {
    let site = site().await;
    let (id, key) = new_key(&site, "desktop assistant").await;
    assert!(key.starts_with(KEY_PREFIX));
    let owner = found(&site, Utc::now(), &key).await.unwrap().unwrap();
    assert_eq!(owner.user_id, site.owner().sub);
    assert_eq!(owner.key_id, id);
    assert_eq!(owner.label, "desktop assistant");
    // Anything else is nobody: a wrong key, and a key without the prefix.
    let wrong = format!("{KEY_PREFIX}nope");
    assert_eq!(found(&site, Utc::now(), &wrong).await.unwrap(), None);
    assert_eq!(found(&site, Utc::now(), "nope").await.unwrap(), None);
}

#[tokio::test]
async fn only_the_hash_is_stored_and_the_list_never_shows_a_key() {
    let site = site().await;
    let (id, key) = new_key(&site, "phone").await;
    let stored: String = sqlx::query_scalar("SELECT token_hash FROM mcp_key WHERE id = ?")
        .bind(&id)
        .fetch_one(site.pool())
        .await
        .unwrap();
    assert_eq!(stored, token_hash(&key));
    assert!(!stored.contains(&key));
    let list = site.run("mcp.key.list", json!({})).await.unwrap();
    let text = list.to_string();
    assert!(text.contains("phone"));
    assert!(!text.contains(&key) && !text.contains(&stored));
    assert_eq!(list["keys"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn an_agent_never_makes_lists_or_revokes_a_key() {
    let site = site().await;
    let (id, _) = new_key(&site, "phone").await;
    for (command, input) in [
        ("mcp.key.create", json!({"label": "x"})),
        ("mcp.key.list", json!({})),
        ("mcp.key.revoke", json!({"id": id})),
    ] {
        let err = site
            .run_as(&site.agent(), command, input)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{command}");
    }
}

#[tokio::test]
async fn a_revoked_key_stops_working_at_once() {
    let site = site().await;
    let (id, key) = new_key(&site, "phone").await;
    site.run("mcp.key.revoke", json!({"id": id})).await.unwrap();
    assert_eq!(found(&site, Utc::now(), &key).await.unwrap(), None);
    // A second revoke, and an unknown id, find nothing.
    for id in [id.as_str(), "no-such-key"] {
        let err = site
            .run("mcp.key.revoke", json!({"id": id}))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "entity.not_found");
    }
}

#[tokio::test]
async fn a_key_ends_after_its_term() {
    let site = site().await;
    let (_, key) = new_key(&site, "phone").await;
    let before = Utc::now() + Duration::days(KEY_TTL_DAYS - 1);
    let after = Utc::now() + Duration::days(KEY_TTL_DAYS + 1);
    assert!(found(&site, before, &key).await.unwrap().is_some());
    assert_eq!(found(&site, after, &key).await.unwrap(), None);
}

#[tokio::test]
async fn a_password_change_revokes_the_keys_made_before_it() {
    let site = site().await;
    let (_, old) = new_key(&site, "old").await;
    let changed_at = to_db(Utc::now() + Duration::seconds(1));
    let later = Utc::now() + Duration::seconds(2);
    let out = site
        .run_at(
            site.owner(),
            "mcp.key.create",
            json!({"label": "new"}),
            later,
        )
        .await
        .unwrap();
    let new = out["key"].as_str().unwrap().to_owned();
    let job = Actor::job(&["mcp:system"]);
    let input = json!({
        "entity_type": "user", "entity_id": site.owner().sub,
        "event": "user.password_changed", "at": changed_at,
    });
    let first = site
        .run_as(&job, "mcp.key.revoke_for_user", input.clone())
        .await
        .unwrap();
    assert_eq!(first["revoked"], 1);
    assert_eq!(found(&site, later, &old).await.unwrap(), None);
    assert!(found(&site, later, &new).await.unwrap().is_some());
    // Run twice: nothing more to revoke, nothing written.
    let second = site
        .run_as(&job, "mcp.key.revoke_for_user", input)
        .await
        .unwrap();
    assert_eq!(second["revoked"], 0);
}

#[tokio::test]
async fn the_password_subscription_is_declared() {
    let site = site().await;
    let subs = site.subscriptions();
    for event in [
        "user.password_changed",
        "user.switched_off",
        "user.link_issued",
    ] {
        assert!(
            subs.iter().any(|(module, s)| module == "mcp"
                && s.event == event
                && s.command == "mcp.key.revoke_for_user"),
            "{event}"
        );
    }
}

#[tokio::test]
async fn a_person_holds_a_bounded_number_of_keys_and_a_label_is_bounded() {
    let site = site().await;
    for n in 0..MAX_KEYS {
        new_key(&site, &format!("k{n}")).await;
    }
    let err = site
        .run("mcp.key.create", json!({"label": "one more"}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    for label in ["", "   ", &"x".repeat(MAX_LABEL_CHARS + 1)] {
        let err = site
            .run("mcp.key.create", json!({"label": label}))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "validation.failed", "{label:?}");
    }
}

#[tokio::test]
async fn the_log_names_what_happened_and_holds_no_label_or_key() {
    let site = site().await;
    let (id, key) = new_key(&site, "secret-label").await;
    site.run("mcp.key.revoke", json!({"id": id})).await.unwrap();
    let events = site.events(&id).await;
    let names: Vec<&str> = events.iter().map(|(e, _)| e.as_str()).collect();
    assert_eq!(names, ["mcp_key.created", "mcp_key.revoked"]);
    let whole = format!("{events:?}");
    assert!(!whole.contains("secret-label") && !whole.contains(&key));
}

#[tokio::test]
async fn a_key_can_be_limited_to_some_record_types() {
    let site = site().await;
    let out = site
        .run(
            "mcp.key.create",
            json!({"label": "shop only", "types": ["shop_product", "faq_item", "faq_item"]}),
        )
        .await
        .unwrap();
    let key = out["key"].as_str().unwrap();
    let owner = found(&site, Utc::now(), key).await.unwrap().unwrap();
    // Stored sorted, without repeats.
    assert_eq!(
        owner.types,
        Some(vec!["faq_item".to_owned(), "shop_product".to_owned()])
    );
    let list = site.run("mcp.key.list", json!({})).await.unwrap();
    assert_eq!(
        list["keys"][0]["types"],
        json!(["faq_item", "shop_product"])
    );
    // No limit: every type the site offers.
    let (_, open) = new_key(&site, "everything").await;
    let owner = found(&site, Utc::now(), &open).await.unwrap().unwrap();
    assert_eq!(owner.types, None);
    // An empty list and a name that is no record type are refused.
    for types in [json!([]), json!(["Not A Type"]), json!(["a.b"])] {
        let err = site
            .run("mcp.key.create", json!({"label": "x", "types": types}))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "validation.failed", "{types}");
    }
}

/// Runs one statement on the site's pool, to set a row as no command would.
async fn set_up(site: &TestSite, statement: &'static str, binds: &[Option<&str>]) {
    let mut query = sqlx::query(statement);
    for bind in binds {
        query = query.bind(*bind);
    }
    query.execute(site.pool()).await.unwrap();
}

/// A key made with `types`, and what `resolve` and the listing say of it
/// once the stored column holds `stored`.
async fn stored_as(stored: Option<&str>) -> (Option<KeyOwner>, serde_json::Value) {
    let site = site().await;
    let (id, key) = new_key(&site, "phone").await;
    set_up(
        &site,
        "UPDATE mcp_key SET types = ? WHERE id = ?",
        &[stored, Some(&id)],
    )
    .await;
    let owner = found(&site, Utc::now(), &key).await.unwrap();
    let list = site.run("mcp.key.list", json!({})).await.unwrap();
    (owner, list["keys"][0].clone())
}

#[tokio::test]
async fn a_key_with_no_stored_list_has_no_limit() {
    let (owner, listed) = stored_as(None).await;
    assert_eq!(owner.unwrap().types, None);
    assert_eq!(listed["types"], json!(null));
}

#[tokio::test]
async fn a_stored_list_is_the_keys_limit() {
    let (owner, listed) = stored_as(Some(r#"["faq_item"]"#)).await;
    assert_eq!(owner.unwrap().types, Some(vec!["faq_item".to_owned()]));
    assert_eq!(listed["types"], json!(["faq_item"]));
}

#[tokio::test]
async fn a_key_whose_list_cannot_be_read_is_refused() {
    for stored in ["", "faq_item", "null", r#"{"faq_item":true}"#, "[1]"] {
        let (owner, listed) = stored_as(Some(stored)).await;
        assert_eq!(owner, None, "{stored}");
        // Still listed, so its person can revoke it, and as reaching nothing.
        assert_eq!(listed["types"], json!([]), "{stored}");
    }
}

/// The commands that are the job runner's own.
const JOB_COMMANDS: [&str; 2] = ["mcp.api.sweep", "mcp.key.revoke_for_user"];

/// Everyone who is not the job runner, each holding every right.
fn others(site: &TestSite) -> [Actor; 3] {
    let all = vec!["*:*".to_owned(), "mcp:system".to_owned()];
    let person = Actor {
        perms: all.clone(),
        ..site.owner().clone()
    };
    let agent = Actor {
        perms: all.clone(),
        ..site.agent()
    };
    [person, agent, Actor::visitor(all)]
}

async fn refused_to_all_but_the_jobs(site: &TestSite, command: &str, input: &Value) {
    for caller in others(site) {
        let err = site
            .run_as(&caller, command, input.clone())
            .await
            .unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{command} {:?}", caller.kind);
    }
}

#[tokio::test]
async fn only_the_job_runner_revokes_the_keys_of_a_person() {
    let site = site().await;
    let (_, key) = new_key(&site, "phone").await;
    let at = to_db(Utc::now() + Duration::seconds(1));
    let input = json!({
        "entity_type": "user", "entity_id": site.owner().sub,
        "event": "user.password_changed", "at": at,
    });
    refused_to_all_but_the_jobs(&site, "mcp.key.revoke_for_user", &input).await;
    let later = Utc::now() + Duration::seconds(2);
    assert!(found(&site, later, &key).await.unwrap().is_some());
    let job = Actor::job(&["mcp:system"]);
    let out = site
        .run_as(&job, "mcp.key.revoke_for_user", input)
        .await
        .unwrap();
    assert_eq!(out["revoked"], 1);
}

#[tokio::test]
async fn only_the_job_runner_forgets_old_repeats() {
    let site = site().await;
    set_up(
        &site,
        "INSERT INTO mcp_api_idempotency (key_id, idempotency_key, request_hash, created_at) \
         VALUES ('k', 'k', '', '2000-01-01T00:00:00.000Z')",
        &[],
    )
    .await;
    refused_to_all_but_the_jobs(&site, "mcp.api.sweep", &json!({})).await;
    let job = Actor::job(&["mcp:system"]);
    let out = site.run_as(&job, "mcp.api.sweep", json!({})).await.unwrap();
    assert_eq!(out["removed"], 1);
}

/// A command that a job or a subscription runs, or that asks a `:system`
/// permission, is the job runner's. A new one fails here until it is listed
/// above, with a test of its own that it refuses every other caller.
#[tokio::test]
async fn no_job_command_is_left_out() {
    let site = site().await;
    let mut found: std::collections::BTreeSet<String> = site
        .commands()
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["permission"].as_str().unwrap().ends_with(":system"))
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .filter(|name| name.starts_with("mcp."))
        .collect();
    let jobs = site.jobs().into_iter().filter(|(m, _)| m == "mcp");
    found.extend(jobs.map(|(_, job)| job.command.to_owned()));
    let subs = site.subscriptions().into_iter().filter(|(m, _)| m == "mcp");
    found.extend(subs.map(|(_, sub)| sub.command.to_owned()));
    assert_eq!(
        found.iter().map(String::as_str).collect::<Vec<_>>(),
        JOB_COMMANDS
    );
}

/// Keys with and without grants and unpublished sight: what the list and the
/// lookup say of each, and what goes on a sweep.
#[tokio::test]
async fn each_key_keeps_its_own_grants_and_sight() {
    let site = site().await;
    let made = async |input: Value| {
        let out = site.run("mcp.key.create", input).await.unwrap();
        let text = |f: &str| out[f].as_str().unwrap().to_owned();
        (text("id"), text("key"))
    };
    let plain = made(json!({"label": "a"})).await;
    let sees = made(json!({"label": "b", "unpublished": true})).await;
    let programs = made(json!({"label": "c", "api": ["x.two", "x.one", "x.two"]})).await;
    let both = made(json!({"label": "d", "api": ["y.one"], "unpublished": true})).await;
    let listed = site.run("mcp.key.list", json!({})).await.unwrap();
    for ((id, key), unpublished, api) in [
        (&plain, false, vec![]),
        (&sees, true, vec![]),
        (&programs, false, vec!["x.one", "x.two"]),
        (&both, true, vec!["y.one"]),
    ] {
        let of_list = listed["keys"].as_array().unwrap();
        let row = of_list.iter().find(|k| k["id"] == id.as_str()).unwrap();
        assert_eq!(row["unpublished"], unpublished);
        let shown = (!api.is_empty()).then_some(&api);
        assert_eq!(row["api"], json!(shown));
        let owner = found(&site, Utc::now(), key).await.unwrap().unwrap();
        assert_eq!(
            (owner.unpublished, &owner.api),
            (unpublished, &api.iter().map(|s| s.to_string()).collect())
        );
    }
    for (at, key) in [
        ("2000-01-01T00:00:00.000Z", "old"),
        ("2999-01-01T00:00:00.000Z", "new"),
    ] {
        set_up(
            &site,
            "INSERT INTO mcp_api_idempotency (key_id, idempotency_key, request_hash, created_at) \
             VALUES ('k', ?, 'h', ?)",
            &[Some(key), Some(at)],
        )
        .await;
    }
    let job = Actor::job(&["mcp:system"]);
    let out = site.run_as(&job, "mcp.api.sweep", json!({})).await.unwrap();
    assert_eq!(out["removed"], 1);
}
