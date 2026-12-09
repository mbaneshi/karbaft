use ground_core::capability::Update;
use ground_hub::config::Config;
use ground_hub::store::{Fresh, State, Store};

fn upd(id: i64) -> Update {
    Update {
        update_id: id,
        chat_id: format!("c{id}"),
        text: "hi".into(),
        from_id: "u1".into(),
        message_id: format!("m{id}"),
        chat_type: "private".into(),
    }
}

const FUTURE: &str = "2999-01-01T00:00:00Z";

#[tokio::test]
async fn offset_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    {
        let s = Store::open(&path).await.unwrap();
        assert_eq!(s.offset().await.unwrap(), 0);
        s.set_offset_and_record(&[upd(5), upd(9), upd(7)])
            .await
            .unwrap();
        assert_eq!(s.offset().await.unwrap(), 10);
        // an older batch never moves the offset back
        s.set_offset_and_record(&[upd(3)]).await.unwrap();
        assert_eq!(s.offset().await.unwrap(), 10);
    }
    let s = Store::open(&path).await.unwrap();
    assert_eq!(s.offset().await.unwrap(), 10);
}

#[tokio::test]
async fn duplicate_update_id_is_recorded_once() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("hub.db")).await.unwrap();
    let first = s.set_offset_and_record(&[upd(1), upd(2)]).await.unwrap();
    assert!(first.iter().all(|(_, f)| *f == Fresh::Yes));
    let second = s.set_offset_and_record(&[upd(2), upd(3)]).await.unwrap();
    assert_eq!(second[0].1, Fresh::No);
    assert_eq!(second[1].1, Fresh::Yes);
    assert!(s.set_offset_and_record(&[]).await.unwrap().is_empty());
}

#[tokio::test]
async fn recover_marks_processing_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("hub.db")).await.unwrap();
    s.set_offset_and_record(&[upd(1), upd(2)]).await.unwrap();
    s.set_processing(1, "main", "bale:1").await.unwrap();
    s.set_state(2, State::Done).await.unwrap();
    let rows = s.recover_interrupted().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].update_id, 1);
    assert_eq!(rows[0].chat_id, "c1");
    assert_eq!(rows[0].from_id, "u1");
    assert_eq!(rows[0].state, State::Unknown);
    assert!(s.recover_interrupted().await.unwrap().is_empty());
}

#[tokio::test]
async fn relinking_same_site_replaces_the_row_and_clears_conversation() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("hub.db")).await.unwrap();
    let a = s.upsert_link("u1", "main", "tok-a", FUTURE).await.unwrap();
    s.select("u1", &a.id).await.unwrap();
    s.set_conversation(&a.id, "conv-1").await.unwrap();
    let b = s.upsert_link("u1", "main", "tok-b", FUTURE).await.unwrap();
    assert_ne!(a.id, b.id);
    assert_eq!(s.conversation(&a.id).await.unwrap(), None);
    assert_eq!(s.selected("u1").await.unwrap(), None);
    assert_eq!(
        s.link_for("u1", "main").await.unwrap().unwrap().token,
        "tok-b"
    );
    assert_eq!(s.links_of("u1").await.unwrap().len(), 1);
    assert!(!format!("{b:?}").contains("tok-b"));
}

#[tokio::test]
async fn revoked_links_are_not_active_but_stored_expiry_is_not_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("hub.db")).await.unwrap();
    let a = s.upsert_link("u1", "b", "t", FUTURE).await.unwrap();
    // The site slides a link's expiry on use and is the authority on it:
    // a link past the expiry stored at redeem stays active here.
    let e = s
        .upsert_link("u1", "a", "t", "2000-01-01T00:00:00Z")
        .await
        .unwrap();
    assert_eq!(s.link_for("u1", "a").await.unwrap().unwrap().id, e.id);
    s.select("u1", &e.id).await.unwrap();
    assert_eq!(s.selected("u1").await.unwrap().unwrap().id, e.id);
    s.revoke_link(&e.id).await.unwrap();
    assert!(s.link_for("u1", "a").await.unwrap().is_none());
    s.select("u1", &a.id).await.unwrap();
    s.set_conversation(&a.id, "c").await.unwrap();
    assert_eq!(s.selected("u1").await.unwrap().unwrap().id, a.id);
    s.revoke_link(&a.id).await.unwrap();
    assert!(s.selected("u1").await.unwrap().is_none());
    assert!(s.links_of("u1").await.unwrap().is_empty());
    assert_eq!(s.conversation(&a.id).await.unwrap(), None);
}

#[cfg(unix)]
#[tokio::test]
async fn db_file_is_created_0600() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    Store::open(&path).await.unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    // an existing loose file is tightened
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    Store::open(&path).await.unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn config_error_never_echoes_values() {
    let secret = "123456:AAH-super-secret-token";
    // unknown field carrying a secret, plus a bad value
    let bad = format!(
        "db_path = \"/x\"\nbale_token_file = \"/t\"\nbale_token = \"{secret}\"\n[[sites]]\nid = \"a\"\nbase_url = \"http://127.0.0.1:1\"\n"
    );
    let e = format!("{:#}", Config::parse(&bad).unwrap_err());
    assert!(!e.contains(secret), "{e}");
    let bad = format!(
        "db_path = \"/x\"\nbale_token_file = \"/t\"\n[[sites]]\nid = \"a\"\nbase_url = \"https://{secret}.example.com\"\n"
    );
    let e = format!("{:#}", Config::parse(&bad).unwrap_err());
    assert!(!e.contains("secret"), "{e}");
    assert!(!e.contains("example.com"), "{e}");
}

#[test]
fn config_validation() {
    let ok = "db_path = \"/x\"\nbale_token_file = \"/secret/tok\"\n[[sites]]\nid = \"main\"\nbase_url = \"http://localhost:8080\"\n";
    let c = Config::parse(ok).unwrap();
    assert!(!format!("{c:?}").contains("/secret/tok"));
    let hdr = "db_path = \"/x\"\nbale_token_file = \"/t\"\n";
    assert!(Config::parse(hdr).is_err(), "no sites");
    let site = |id: &str, url: &str| format!("[[sites]]\nid = \"{id}\"\nbase_url = \"{url}\"\n");
    assert!(Config::parse(&format!("{hdr}{}", site("Bad_ID", "http://[::1]:1"))).is_err());
    // Ids equal the site's code prefix, which is ASCII alphanumeric only.
    assert!(Config::parse(&format!("{hdr}{}", site("my-site", "http://[::1]:1"))).is_err());
    assert!(Config::parse(&format!("{hdr}{}", site("Main", "http://[::1]:1"))).is_err());
    assert!(Config::parse(&format!("{hdr}{}", site("shop2", "http://[::1]:1"))).is_ok());
    assert!(Config::parse(&format!("{hdr}{}", site("a", "http://10.0.0.5:1"))).is_err());
    assert!(Config::parse(&format!("{hdr}{}", site("a", "http://[::1]:1"))).is_ok());
    let dup = format!(
        "{hdr}{}{}",
        site("a", "http://[::1]:1"),
        site("a", "http://[::1]:2")
    );
    assert!(Config::parse(&dup).is_err());
}

#[test]
fn allowed_users_validation() {
    let base = "db_path = \"/x\"\nbale_token_file = \"/t\"\n";
    let sites = "[[sites]]\nid = \"main\"\nbase_url = \"http://127.0.0.1:1\"\n";
    let with = |list: &str| format!("{base}allowed_users = {list}\n{sites}");
    // absent and empty: everyone
    assert!(
        Config::parse(&format!("{base}{sites}"))
            .unwrap()
            .allowed_users
            .is_empty()
    );
    assert!(Config::parse(&with("[]")).unwrap().allowed_users.is_empty());
    let c = Config::parse(&with("[\"123456789\", \"42\"]")).unwrap();
    assert_eq!(c.allowed_users, vec!["123456789", "42"]);
    // the Debug form shows a count, never the ids
    assert!(!format!("{c:?}").contains("123456789"));
    for bad in [
        "[\"\"]",
        "[\"12a4\"]",
        "[\" 1234\"]",
        "[\"-1234\"]",
        "[\"۱۲۳۴\"]",
        &format!("[\"{}\"]", "1".repeat(33)),
        "[1234]",
        "\"1234\"",
    ] {
        let e = Config::parse(&with(bad));
        assert!(e.is_err(), "accepted {bad}");
        let msg = format!("{:#}", e.unwrap_err());
        assert!(!msg.contains("12a4") && !msg.contains("۱۲۳۴"), "{msg}");
    }
    assert!(Config::parse(&with(&format!("[\"{}\"]", "1".repeat(32)))).is_ok());
}

#[tokio::test]
async fn site_revoke_keeps_selection_dangling_unlink_clears_it() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("hub.db")).await.unwrap();
    let a = s.upsert_link("u1", "main", "t", FUTURE).await.unwrap();
    let b = s.upsert_link("u1", "shop", "t", FUTURE).await.unwrap();
    assert_eq!(s.selection_of("u1").await.unwrap(), None);
    s.select("u1", &a.id).await.unwrap();
    s.set_conversation(&a.id, "c").await.unwrap();
    s.mark_revoked(&a.id).await.unwrap();
    assert_eq!(
        s.selection_of("u1").await.unwrap().as_deref(),
        Some(a.id.as_str())
    );
    assert!(s.selected("u1").await.unwrap().is_none());
    assert_eq!(s.conversation(&a.id).await.unwrap(), None);
    assert_eq!(s.links_of("u1").await.unwrap().len(), 1);

    s.select("u1", &b.id).await.unwrap();
    s.revoke_link(&b.id).await.unwrap();
    assert_eq!(s.selection_of("u1").await.unwrap(), None);
}
