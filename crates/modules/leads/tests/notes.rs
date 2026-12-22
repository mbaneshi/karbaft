//! Follow-up notes on a request: written by a person, never in the event log,
//! and gone with the request.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, json, sqlx};
use karb_module_leads::{Leads, notes};

const NOTE: &str = "تماس گرفتیم؛ قرار شد شنبه خبر بدهند.";

async fn site() -> (Site, String) {
    let s = Site::new(vec![Box::new(Leads)]).await;
    let data = json!({"name": "نام آزمایشی", "phone": "09120000000", "page": "contact"});
    let out = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    (s, id)
}

async fn kept(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM leads_note")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn a_note_is_kept_with_its_writer_and_stays_out_of_the_event_log() {
    let (s, id) = site().await;
    s.run("lead.note.add", json!({"lead": id, "note": "اول"}))
        .await
        .unwrap();
    let added = s
        .run("lead.note.add", json!({"lead": id, "note": NOTE}))
        .await
        .unwrap();
    assert!(!added["by"].as_str().unwrap().is_empty(), "{added}");
    assert!(!added["at"].as_str().unwrap().is_empty(), "{added}");
    let out = s.run("lead.note.list", json!({"lead": id})).await.unwrap();
    assert_eq!(out["notes"][0], added, "newest first");
    assert_eq!(out["notes"].as_array().unwrap().len(), 2);

    let rows: Vec<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT event, before, after FROM event_log ORDER BY seq")
            .fetch_all(s.pool())
            .await
            .unwrap();
    let log = format!("{rows:?}");
    assert!(log.contains("lead.note_added"), "{log}");
    assert!(!log.contains(NOTE), "the event log holds the note");
}

#[tokio::test]
async fn bad_notes_and_other_callers_are_refused() {
    let (s, id) = site().await;
    for note in ["   ".to_owned(), "ا".repeat(notes::MAX_NOTE + 1)] {
        let r = s
            .run("lead.note.add", json!({"lead": id, "note": note}))
            .await;
        assert!(matches!(r, Err(CommandError::Invalid(_))), "{r:?}");
    }
    let r = s
        .run("lead.note.add", json!({"lead": "no-such", "note": NOTE}))
        .await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)), "{r:?}");
    let visitor = s.visitor();
    for command in ["lead.note.add", "lead.note.list"] {
        let r = s
            .run_as(&visitor, command, json!({"lead": id, "note": NOTE}))
            .await;
        assert!(r.is_err(), "{command}");
    }
    assert_eq!(kept(&s).await, 0);
}

#[tokio::test]
async fn erasing_the_request_erases_its_notes() {
    let (s, id) = site().await;
    s.run("lead.note.add", json!({"lead": id, "note": NOTE}))
        .await
        .unwrap();
    assert_eq!(kept(&s).await, 1);
    s.run("lead.erase", json!({ "id": id })).await.unwrap();
    assert_eq!(kept(&s).await, 0);
}
