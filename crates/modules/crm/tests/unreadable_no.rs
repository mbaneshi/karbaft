//! A stored "no" that can't be read: everybody waits, the owner is told, and
//! deleting the row lets the rest go. A "no" with an odd value is a "no".
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, Ctx, Value, json, sqlx};
use karb_module_crm::{Crm, direct};

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let rules = json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 21, "quiet_to_hour": 8});
    s.run("crm.outreach.settings_set", rules).await.unwrap();
    s
}

/// A client with its own number and one contact without any.
async fn client(s: &Site, n: u32) -> (String, String) {
    let business = json!({"name": format!("کسب {n}"), "phone": format!("0912000000{n}")});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    s.create("crm_opportunity", deal).await.unwrap();
    let contact = json!({"business": business, "name": "ن"});
    let contact = s.create("crm_contact", contact).await.unwrap();
    (business, contact)
}

async fn notice(s: &Site, to: &[&String]) {
    let input = json!({"key": "k", "body": "خبر", "businesses": to, "confirmed": to.len()});
    let out = s.run("crm.notice.send", input).await.unwrap();
    assert_eq!(out["accepted"], to.len());
}

async fn feed(s: &Site) -> Value {
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let noon = "2026-12-20T09:00:00Z".parse().unwrap();
    let out = s.run_at(&system, "crm.notice.feed", json!({}), noon).await;
    out.unwrap()
}

async fn set(s: &Site, table: &str, id: &str, data: &str) -> Result<(), String> {
    let sql = format!("UPDATE crm_{table} SET data = {data} WHERE id = ?");
    let done = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(id);
    done.execute(s.pool())
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

async fn inbox(s: &Site, perms: &[&str]) -> Vec<Value> {
    let sources = s.inbox_sources();
    let source = sources.iter().find(|x| x.name() == "crm_unreadable_no");
    let ctx = Ctx::system(Actor {
        sub: "u".into(),
        username: "u".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind: ActorKind::Human,
    });
    let items = source.unwrap().waiting(&ctx, 10).await.unwrap();
    let count = source.unwrap().count().await.unwrap();
    assert!(items.len() as u64 <= count);
    items
        .iter()
        .map(|i| serde_json::to_value(i).unwrap())
        .collect()
}

#[tokio::test]
async fn everybody_waits_for_a_business_nobody_can_read_and_goes_when_it_is_deleted() {
    let s = site().await;
    let ((one, _), (two, _)) = (client(&s, 1).await, client(&s, 2).await);
    // Not a client: any business may hold the "no" that closes a number.
    let other = json!({"name": "نامِ گم‌شده", "phone": "09120000002"});
    let other = s.create("crm_business", other).await.unwrap();
    notice(&s, &[&one, &two]).await;
    assert_eq!(
        inbox(&s, &["crm_outreach:approve"]).await,
        Vec::<Value>::new()
    );
    set(&s, "crm_business", &other, "'{bad'").await.unwrap();

    for _ in 0..3 {
        let out = feed(&s).await;
        assert_eq!(
            (&out["queued"], &out["held"]["waiting"]),
            (&json!(0), &json!(2))
        );
    }
    assert_eq!(s.outbox().await.len(), 0);
    // The page: how many, why, since when, and the row by its id and day.
    let page = s.run("crm.notice.result", json!({})).await.unwrap();
    let held = &page["held"];
    assert_eq!(
        (&held["why"], &held["waiting"]),
        (&json!("unreadable_no"), &json!(2))
    );
    assert!(held["since"].is_string(), "{held}");
    let row = &held["rows"][0];
    assert_eq!(
        (&row["kind"], &row["id"]),
        (&json!("crm_business"), &json!(other))
    );
    assert!(
        row["created_at"].is_string() && !page.to_string().contains("گم"),
        "{page}"
    );
    // The inbox: once, for who may send.
    let items = inbox(&s, &["crm_outreach:approve"]).await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        (&items[0]["href"], &items[0]["approve"]),
        (&json!("/crm/notice"), &Value::Null)
    );
    assert!(items[0]["summary"].as_str().unwrap().contains("۲ پیام"));
    assert!(inbox(&s, &["crm_business:read"]).await.is_empty());
    // Nothing new is confirmed meanwhile, and it says why.
    for (command, input) in [
        ("crm.notice.clients", json!({})),
        (
            "crm.notice.preview",
            json!({"body": "x", "businesses": [one]}),
        ),
        (
            "crm.notice.send",
            json!({"key": "l", "body": "x", "businesses": [one], "confirmed": 1}),
        ),
    ] {
        let no = format!("{:?}", s.run(command, input).await.unwrap_err());
        assert!(no.contains("unreadable_no"), "{command}: {no}");
    }

    let input = json!({"id": row["id"], "version": row["version"]});
    s.run("crm_business.delete", input).await.unwrap();
    assert_eq!(feed(&s).await["queued"], 2);
    assert_eq!(s.outbox().await.len(), 2);
    assert!(inbox(&s, &["crm_outreach:approve"]).await.is_empty());
    let page = s.run("crm.notice.result", json!({})).await.unwrap();
    assert_eq!(page["held"], Value::Null);
}

/// No object is as unreadable as no JSON; an object that lacks things is not.
#[tokio::test]
async fn whatever_is_no_record_holds_everybody_and_a_poor_record_does_not() {
    for (data, holds) in [
        ("'{bad'", true),
        ("'null'", true),
        ("'[]'", true),
        ("'\"text\"'", true),
        ("'7'", true),
        ("'{}'", false),
        ("'{\"name\":5}'", false),
    ] {
        let s = site().await;
        let ((one, _), (two, contact)) = (client(&s, 1).await, client(&s, 2).await);
        notice(&s, &[&one, &two]).await;
        let other = s
            .create("crm_business", json!({"name": "x"}))
            .await
            .unwrap();
        set(&s, "crm_business", &other, data).await.unwrap();
        assert_eq!(
            feed(&s).await["queued"],
            if holds { 0 } else { 2 },
            "{data}"
        );
        let said = inbox(&s, &["crm_outreach:approve"]).await.len();
        assert_eq!(said, usize::from(holds), "{data}");
        if data == "'null'" {
            let input = json!({"id": other, "version": 1});
            s.run("crm_business.delete", input).await.unwrap();
            assert_eq!(feed(&s).await["queued"], 2);
            // A contact, too: its index lets this one in.
            set(&s, "crm_contact", &contact, data).await.unwrap();
            assert_eq!(inbox(&s, &["crm_outreach:approve"]).await.len(), 1);
        }
    }
}

/// A text that says a thing twice: SQL would take the first, Rust the last.
/// Neither is believed, whichever comes first, for a business and a contact.
#[tokio::test]
async fn a_record_that_says_it_twice_holds_everybody() {
    for (data, holds) in [
        (r#"{B,"do_not_contact":false,"do_not_contact":true}"#, true),
        (r#"{B,"do_not_contact":true,"do_not_contact":false}"#, true),
        (
            r#"{B, "do_not_contact" : false, "do_not_contact" : false}"#,
            true,
        ),
        // Whose, and which number? Whether it says no itself or not: its
        // business may have said so.
        (
            r#"{B,"do_not_contact":true,"phone":"09120000008","phone":"09120000009"}"#,
            true,
        ),
        (r#"{B,"business":"a","do_not_contact":true}"#, true),
        (r#"{B,"phone":"09120000008","phone":"09120000009"}"#, true),
        (r#"{B,"business":"a"}"#, true),
        // Which chat does it close, and to which would a message go?
        (r#"{B,"bale_id":"700","bale_id":"800"}"#, true),
        // Said no and yes to offers: that is no plain yes.
        (r#"{B,"offers_ok":false,"offers_ok":true}"#, true),
        // By the names as they are read, not by their letters.
        (
            r#"{B,"do_not_contact":false,"do_no\u0074_contact":true}"#,
            true,
        ),
        (
            r#"{B,"phone":"09120000008","ph\u006Fne":"09120000009"}"#,
            true,
        ),
        // Letters as numbers in a value, or in a name said once, are sound.
        (
            r#"{B,"notes":"\u0074\u0627","\u0070hone":"","do_not_contact":false}"#,
            false,
        ),
        // The same words in a value or further in are no second key.
        (
            r#"{B,"do_not_contact":false,"notes":"\"do_not_contact\": true"}"#,
            false,
        ),
        (
            r#"{B,"phone":"","notes":"phone","more":{"phone":"1"}}"#,
            false,
        ),
    ] {
        for contact in [false, true] {
            let s = site().await;
            let ((one, _), (two, person)) = (client(&s, 1).await, client(&s, 2).await);
            notice(&s, &[&one, &two]).await;
            let other = s
                .create("crm_business", json!({"name": "x"}))
                .await
                .unwrap();
            let (table, id) = if contact {
                ("crm_contact", &person)
            } else {
                ("crm_business", &other)
            };
            let own = format!(r#""name":"x","business":"{two}""#);
            let data = data.replace('B', &own);
            set(&s, table, id, &format!("'{data}'")).await.unwrap();
            let queued = feed(&s).await["queued"].clone();
            assert_eq!(queued, if holds { 0 } else { 2 }, "{table} {data}");
            let said = inbox(&s, &["crm_outreach:approve"]).await.len();
            assert_eq!(said, usize::from(holds), "{table} {data}");
            // A person saves it as it should be, and it says one thing again.
            if holds {
                let data = json!({"name": "x", "business": two, "do_not_contact": true});
                let data = if contact { data } else { json!({"name": "x"}) };
                let input = json!({"id": id, "version": 1, "data": data});
                s.run(&format!("{table}.update"), input).await.unwrap();
                // The contact's no closes its business; the other goes.
                let queued = feed(&s).await["queued"].clone();
                assert_eq!(queued, if contact { 1 } else { 2 }, "{table} {data}");
            }
        }
    }
}

/// A business that says "no" and then `false`: a program that wrote it again
/// would leave the `false` alone, and the hold would end. Only a person may.
#[tokio::test]
async fn no_program_ends_the_hold_by_writing_the_record_again() {
    let s = site().await;
    let ((one, _), (two, person)) = (client(&s, 1).await, client(&s, 2).await);
    notice(&s, &[&one, &two]).await;
    let twice = r#"'{"name":"x","do_not_contact":true,"do_not_contact":false}'"#;
    set(&s, "crm_business", &one, twice).await.unwrap();
    // The module's own commands that write a business, run by a person.
    let deals = s.list("crm_opportunity").await;
    let deal = deals.iter().find(|d| d["data"]["business"] == json!(one));
    let deal = deal.unwrap()["id"].clone();
    for (command, input) in [
        (
            "crm.next_step.set",
            json!({"opportunity": deal, "step": "not_suitable", "reason": "x"}),
        ),
        (
            "crm.outreach.log_reply",
            json!({"opportunity": deal, "stop": true}),
        ),
    ] {
        assert!(s.run(command, input).await.is_err(), "{command}");
    }
    assert_eq!(feed(&s).await["queued"], 0);
    // A contact's "no", which is written on its business, too.
    let whole = json!({"business": two, "name": "x", "do_not_contact": true});
    let input = json!({"id": person, "version": 1, "data": whole});
    s.run("crm_contact.update", input).await.unwrap();
    assert_eq!(feed(&s).await["queued"], 0);
    let stored: String = sqlx::query_scalar("SELECT data FROM crm_crm_business WHERE id = ?")
        .bind(&one)
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(format!("'{stored}'"), twice);
    // A person writes it anew, and says what it says.
    let whole = json!({"name": "x", "phone": "09120000001", "do_not_contact": true});
    let input = json!({"id": one, "version": 1, "data": whole});
    s.run("crm_business.update", input).await.unwrap();
    assert_eq!(feed(&s).await["held"], Value::Null);
}

/// A plain "no" on a contact that belongs to no business, or to one that is
/// gone, closes the contact's own number: for a business that has it, for an
/// SMS to it, and for nobody else.
#[tokio::test]
async fn a_no_without_a_business_closes_its_own_number() {
    for whose in [
        r#""x":1"#,
        r#""business":null"#,
        r#""business":"""#,
        r#""business":"gone""#,
    ] {
        let s = site().await;
        let ((one, _), (two, _)) = (client(&s, 1).await, client(&s, 2).await);
        notice(&s, &[&one, &two]).await;
        let loose = json!({"business": two, "name": "ن"});
        let loose = s.create("crm_contact", loose).await.unwrap();
        let says = |no: bool| {
            format!(r#"'{{{whose},"name":"x","phone":"۰۹۱۲۰۰۰۰۰۰۱","do_not_contact":{no}}}'"#)
        };
        set(&s, "crm_contact", &loose, &says(false)).await.unwrap();
        let closed = async || s.run("crm.contact.closed", json!({})).await.unwrap();
        assert_eq!(closed().await["businesses"], json!([]), "{whose}");
        set(&s, "crm_contact", &loose, &says(true)).await.unwrap();
        let ids = closed().await["businesses"].clone();
        let ids = ids.as_array().unwrap();
        assert!(ids.contains(&json!(one)), "{whose}: {ids:?}");
        assert!(!ids.contains(&json!(two)), "{whose}: {ids:?}");
        let mut conn = s.pool().acquire().await.unwrap();
        let noon = "2026-12-20T09:00:00Z".parse().unwrap();
        for (phone, open) in [("09120000001", false), ("09120000002", true)] {
            let sms = direct::check_sms(&mut conn, noon, phone, "x")
                .await
                .unwrap();
            assert_eq!(sms.is_ok(), open, "{whose} {phone}: {sms:?}");
        }
        drop(conn);
        assert_eq!(feed(&s).await["queued"], 1, "{whose}: the other alone");
    }
}

/// A record the database reads and the program doesn't. Nobody can say what it
/// would tell us: the round holds and says so, in place of an error each time,
/// and the owner finds the record and writes it anew or deletes it.
#[tokio::test]
async fn a_record_only_the_database_reads_is_shown_and_ends_no_round() {
    let deep = format!(r#""x":{}{}"#, "[".repeat(200), "]".repeat(200));
    for odd in [
        r#""name":"\ud800""#,
        r#""name":"x","phone":"\ud800""#,
        r#""name":"x","size":1e999"#,
        &deep,
    ] {
        for contact in [false, true] {
            let s = site().await;
            let ((one, person), (two, _)) = (client(&s, 1).await, client(&s, 2).await);
            notice(&s, &[&one, &two]).await;
            let (table, id) = if contact {
                ("crm_contact", &person)
            } else {
                ("crm_business", &one)
            };
            let data = format!(r#"'{{{odd},"business":"{one}"}}'"#);
            set(&s, table, id, &data).await.unwrap();
            for _ in 0..2 {
                let out = feed(&s).await;
                assert_eq!(out["queued"], 0, "{table} {odd:.40}");
                let row = &out["held"]["rows"][0];
                assert_eq!((&row["kind"], &row["id"]), (&json!(table), &json!(id)));
            }
            assert_eq!(inbox(&s, &["crm_outreach:approve"]).await.len(), 1);
            // The page's list still opens, and this one can't be chosen.
            let list = s.run("crm.notice.clients", json!({})).await.unwrap();
            let why: Vec<_> = list["clients"].as_array().unwrap().iter().collect();
            let of = |b: &str| why.iter().find(|c| c["business"] == b).unwrap()["why"].clone();
            assert_eq!(of(&one), "unreadable_no", "{table} {odd:.40}");
            assert_eq!(of(&two), Value::Null, "{table} {odd:.40}");
            let input = if contact {
                s.run("crm_contact.delete", json!({"id": id, "version": 1}))
            } else {
                let whole = json!({"name": "x", "phone": "09120000001"});
                s.run(
                    "crm_business.update",
                    json!({"id": id, "version": 1, "data": whole}),
                )
            };
            input.await.unwrap();
            assert_eq!(feed(&s).await["queued"], 2, "{table} {odd:.40}");
            assert!(inbox(&s, &["crm_outreach:approve"]).await.is_empty());
        }
    }
}

/// Half a letter in somebody else's record is no error for a message.
#[tokio::test]
async fn half_a_letter_elsewhere_stops_nobody() {
    let s = site().await;
    let (one, _) = client(&s, 1).await;
    notice(&s, &[&one]).await;
    let other = s.create("crm_business", json!({"name": "x"})).await;
    let other = other.unwrap();
    let odd = r#"'{"name":"x","phone":"\ud800","do_not_contact":true}'"#;
    set(&s, "crm_business", &other, odd).await.unwrap();
    let loose = json!({"business": other, "name": "x"});
    let loose = s.create("crm_contact", loose).await.unwrap();
    let odd = r#"'{"name":"x","business":"\ud800","phone":"09120000005","do_not_contact":true}'"#;
    set(&s, "crm_contact", &loose, odd).await.unwrap();
    let mut conn = s.pool().acquire().await.unwrap();
    let noon = "2026-12-20T09:00:00Z".parse().unwrap();
    for (phone, open) in [("09120000005", false), ("09120000006", true)] {
        let sms = direct::check_sms(&mut conn, noon, phone, "x")
            .await
            .unwrap();
        assert_eq!(sms.is_ok(), open, "{phone}: {sms:?}");
    }
    drop(conn);
    assert_eq!(feed(&s).await["queued"], 1);
}

/// Every other way out says the same, and the inbox speaks with no notice
/// waiting.
#[tokio::test]
async fn single_messages_answers_drafts_and_offers_give_the_reason() {
    let s = site().await;
    let (one, contact) = client(&s, 1).await;
    let deal = s.list("crm_opportunity").await[0]["id"].clone();
    let asset = json!({"kind": "message", "title": "m", "tag": "a-message",
                       "status": "approved", "body": "x"});
    s.create("crm_growth_asset", asset).await.unwrap();
    let draft = json!({"opportunity": deal, "asset_tag": "a-message", "channel": "manual"});
    let waits = s.run("crm.outreach.draft", draft.clone()).await.unwrap()["id"].clone();
    let other = s
        .create("crm_business", json!({"name": "x"}))
        .await
        .unwrap();
    set(&s, "crm_business", &other, "'null'").await.unwrap();

    let items = inbox(&s, &["crm_outreach:approve"]).await;
    assert_eq!(items.len(), 1);
    assert!(!items[0]["summary"].as_str().unwrap().contains("منتظر"));
    let offer = json!({"opportunity": deal, "what_we_do": "a", "included": "b",
                       "price_rial": 1000, "valid_days": 9});
    let noon = "2026-12-20T09:00:00Z".parse().unwrap();
    for (command, input) in [
        ("crm.outreach.draft", draft),
        ("crm.outreach.approve", json!({"id": waits, "version": 1})),
        ("crm.offer.save", offer),
    ] {
        let out = s.run_at(s.owner(), command, input, noon).await.unwrap();
        assert_eq!(out["refused"], "unreadable_no", "{command}");
    }
    let nudge = json!({"id": 1, "body": karb_module_crm::NUDGE_TEXT});
    let no = s.run_at(s.owner(), "crm.offer.nudge", nudge, noon).await;
    assert!(format!("{:?}", no.unwrap_err()).contains("unreadable_no"));
    use karb_module_crm::direct::{check_sms, send_answer, send_bale, send_sms};
    let ctx = Ctx::system(s.owner().clone());
    let mut conn = s.pool().begin().await.unwrap();
    let c = &mut *conn;
    let to = "09120000009";
    let no = Err("unreadable_no");
    assert_eq!(check_sms(c, noon, to, "x").await.unwrap(), no);
    assert_eq!(send_sms(c, &ctx, "t", to, "x").await.unwrap(), no);
    assert_eq!(
        send_bale(c, &ctx, "t", &contact, "5", "x").await.unwrap(),
        no
    );
    assert_eq!(
        send_answer(c, &ctx, "t", "bale", &contact, "5", "x")
            .await
            .unwrap(),
        no
    );
    assert_eq!(
        send_answer(c, &ctx, "t", "sms", &contact, to, "x")
            .await
            .unwrap(),
        no
    );
    drop(conn);
    assert_eq!(s.outbox().await.len(), 0);
    assert!(s.get("crm_business", &one).await.is_some());
}

/// The way out for a client, whom its deal and contact keep from being
/// deleted: a person writes the record anew. The links stay, and "do not
/// contact" is what the person says it is.
#[tokio::test]
async fn a_person_writes_a_client_anew() {
    for no in [true, false] {
        let s = site().await;
        let ((one, contact), (two, _)) = (client(&s, 1).await, client(&s, 2).await);
        notice(&s, &[&one, &two]).await;
        set(&s, "crm_business", &one, "'{bad'").await.unwrap();
        let input = json!({"id": one, "version": 1});
        let kept = s.run("crm_business.delete", input).await.unwrap_err();
        assert!(format!("{kept:?}").contains("EntityReferenced"), "{kept:?}");
        let anew = |data: Value| json!({"id": one, "version": 1, "data": data});
        let whole = json!({"name": "کسب", "phone": "09120000001", "do_not_contact": no});
        let part = s.run(
            "crm_business.update",
            anew(json!({"do_not_contact": false})),
        );
        assert!(part.await.is_err());
        let agent = s.agent();
        let theirs = s.run_as(&agent, "crm_business.update", anew(whole.clone()));
        assert!(theirs.await.is_err());
        assert_eq!(feed(&s).await["queued"], 0);
        s.run("crm_business.update", anew(whole)).await.unwrap();
        let deals = s.list("crm_opportunity").await;
        assert!(deals.iter().any(|d| d["data"]["business"] == json!(one)));
        let contact = s.get("crm_contact", &contact).await.unwrap();
        assert_eq!(contact["data"]["business"], json!(one));
        assert_eq!(feed(&s).await["queued"], if no { 1 } else { 2 });
    }
}

/// Writing a deal anew is no way to choose its step: that is still for the
/// three commands alone.
#[tokio::test]
async fn a_deal_written_anew_has_no_step_chosen() {
    let s = site().await;
    let (business, _) = client(&s, 1).await;
    let deal = s.list("crm_opportunity").await[0]["id"].clone();
    let deal = deal.as_str().unwrap();
    // Its reference indexes refuse such a text: as a hand may have left it.
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'index'
         AND tbl_name = 'crm_crm_opportunity' AND sql LIKE '%json_extract%'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    for name in indexes {
        let drop = sqlx::AssertSqlSafe(format!("DROP INDEX {name}"));
        sqlx::query(drop).execute(s.pool()).await.unwrap();
    }
    set(&s, "crm_opportunity", deal, "'{bad'").await.unwrap();
    let anew = |more: Value| {
        let mut data = json!({"business": business, "title": "x", "stage": "active"});
        for (field, value) in more.as_object().unwrap() {
            data[field] = value.clone();
        }
        json!({"id": deal, "version": 1, "data": data})
    };
    for more in [
        json!({"next_step": "follow_up"}),
        json!({"next_step_reason": "دستی"}),
    ] {
        let no = s.run("crm_opportunity.update", anew(more.clone())).await;
        let no = format!("{:?}", no.unwrap_err());
        assert!(no.contains("chosen only through"), "{more}: {no}");
    }
    s.run("crm_opportunity.update", anew(json!({})))
        .await
        .unwrap();
    let data = s.get("crm_opportunity", deal).await.unwrap()["data"].clone();
    assert_eq!(
        (&data["next_step"], &data["stage"]),
        (&json!("none"), &json!("active"))
    );
}

/// The index on a contact's business refuses such a text; a contact that was
/// left so without the index is found, and deleted like any other.
#[tokio::test]
async fn a_contact_nobody_can_read_holds_everybody_too() {
    let s = site().await;
    let ((one, _), (two, contact)) = (client(&s, 1).await, client(&s, 2).await);
    notice(&s, &[&one, &two]).await;
    let refused = set(&s, "crm_contact", &contact, "'{bad'").await;
    assert!(refused.unwrap_err().contains("malformed JSON"));
    sqlx::query("DROP INDEX crm_crm_contact_business_ref")
        .execute(s.pool())
        .await
        .unwrap();
    set(&s, "crm_contact", &contact, "'{bad'").await.unwrap();
    let held = feed(&s).await["held"]["rows"][0].clone();
    assert_eq!(
        (&held["kind"], &held["id"]),
        (&json!("crm_contact"), &json!(contact))
    );
    let input = json!({"id": contact, "version": held["version"]});
    s.run("crm_contact.delete", input).await.unwrap();
    assert_eq!(feed(&s).await["queued"], 2);
}

#[tokio::test]
async fn only_a_missing_null_false_or_zero_no_lets_a_message_through() {
    for (value, open) in [
        ("json_remove(data, '$.do_not_contact')", true),
        ("json_set(data, '$.do_not_contact', NULL)", true),
        ("json_set(data, '$.do_not_contact', json('false'))", true),
        ("json_set(data, '$.do_not_contact', 0)", true),
        ("json_set(data, '$.do_not_contact', 0.0)", true),
        ("json_set(data, '$.do_not_contact', json('true'))", false),
        ("json_set(data, '$.do_not_contact', 1)", false),
        ("json_set(data, '$.do_not_contact', 2)", false),
        ("json_set(data, '$.do_not_contact', 'true')", false),
        ("json_set(data, '$.do_not_contact', 'yes')", false),
        ("json_set(data, '$.do_not_contact', 'false')", false),
        ("json_set(data, '$.do_not_contact', '0')", false),
        ("json_set(data, '$.do_not_contact', '')", false),
        ("json_set(data, '$.do_not_contact', json('[]'))", false),
        ("json_set(data, '$.do_not_contact', json('{}'))", false),
    ] {
        let s = site().await;
        let asset = json!({"kind": "message", "title": "m", "tag": "a-message",
                           "status": "approved", "body": "x"});
        s.create("crm_growth_asset", asset).await.unwrap();
        // One says it on the business, one on its contact, one nowhere.
        let on_business = client(&s, 1).await;
        let on_contact = client(&s, 2).await;
        let nowhere = client(&s, 3).await;
        let all = [&on_business.0, &on_contact.0, &nowhere.0];
        notice(&s, &all).await;
        set(&s, "crm_business", &on_business.0, value)
            .await
            .unwrap();
        set(&s, "crm_contact", &on_contact.1, value).await.unwrap();
        assert_eq!(
            feed(&s).await["queued"],
            if open { 3 } else { 1 },
            "{value}"
        );
        // The same for a draft to that contact, and for the channels.
        let deals = s.list("crm_opportunity").await;
        for (business, contact) in [&on_business, &on_contact, &nowhere] {
            let may = open || *business == nowhere.0;
            let deal = deals
                .iter()
                .find(|d| d["data"]["business"] == json!(business));
            let draft = json!({"opportunity": deal.unwrap()["id"], "contact": contact,
                               "asset_tag": "a-message", "channel": "manual"});
            let mut out = s.run("crm.outreach.draft", draft).await.unwrap();
            if out["refused"].is_null() {
                let noon = "2026-12-20T09:00:00Z".parse().unwrap();
                let input = json!({"id": out["id"], "version": 1});
                let done = s.run_at(s.owner(), "crm.outreach.approve", input, noon);
                out = done.await.unwrap();
            }
            let want = if may {
                Value::Null
            } else {
                json!("do_not_contact")
            };
            assert_eq!(out["refused"], want, "{business} {value}");
            let mut conn = s.pool().acquire().await.unwrap();
            let flags = karb_module_crm::direct::contact_flags(&mut conn, contact).await;
            let said = flags.unwrap().unwrap().do_not_contact;
            assert_eq!(said, !open && *contact == on_contact.1, "{value}");
        }
    }
}

/// Consent is the other way round: only a plain yes is one.
#[tokio::test]
async fn an_odd_yes_to_offers_is_no_yes() {
    for (value, yes) in [
        ("json('true')", true),
        ("'yes'", false),
        ("'true'", false),
        ("'1'", false),
        ("2", false),
        ("json('[true]')", false),
        ("NULL", false),
    ] {
        let s = site().await;
        let (one, contact) = client(&s, 1).await;
        let sql = format!("json_set(data, '$.phone', '09350000001', '$.offers_ok', {value})");
        set(&s, "crm_contact", &contact, &sql).await.unwrap();
        let list = s
            .run("crm.notice.clients", json!({"kind": "offer"}))
            .await
            .unwrap();
        let client = &list["clients"][0];
        assert_eq!(client["business"], json!(one));
        assert_eq!(client["channel"] == "sms", yes, "{value}: {client}");
        let mut conn = s.pool().acquire().await.unwrap();
        let flags = karb_module_crm::direct::contact_flags(&mut conn, &contact).await;
        assert_eq!(flags.unwrap().unwrap().offers_ok, yes, "{value}");
    }
}
