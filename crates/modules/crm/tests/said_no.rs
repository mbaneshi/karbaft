//! The do-not-contact promise: one contact says no, and no list, draft, step
//! or button offers that business or any record with the same number, in any
//! spelling of it.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;
use karb_module_crm::direct;

/// One landline, as people type it.
const SPELLINGS: [&str; 9] = [
    "021 - 1234 5678",
    "021/12345678",
    "021-12345678-9",
    "021-1234 5678",
    "۰۲۱۱۲۳۴۵۶۷۸",
    "(021) 12345678",
    "+98 21 1234 5678",
    "02187654321; 02112345678",
    "٠٢١١٢٣٤٥٦٧٨ یا ۰۲۱۸۷۶۵۴۳۲۱",
];

async fn business(s: &Site, phone: &str) -> String {
    s.create(
        "crm_business",
        json!({"name": "کسب‌وکار نمونه", "city": "شیراز", "phone": phone}),
    )
    .await
    .unwrap()
}

async fn says_no(s: &Site, business: &str) -> String {
    s.create(
        "crm_contact",
        json!({"business": business, "name": "مخاطب نمونه", "how_obtained": "نمونه",
               "do_not_contact": true}),
    )
    .await
    .unwrap()
}

async fn closed(s: &Site) -> Vec<String> {
    let out = s.run("crm.contact.closed", json!({})).await.unwrap();
    serde_json::from_value(out["businesses"].clone()).unwrap()
}

#[tokio::test]
async fn a_no_closes_every_record_with_the_number_in_any_spelling() {
    for spelling in SPELLINGS {
        let s = Site::new(vec![Box::new(Crm)]).await;
        let said = business(&s, "02112345678").await;
        let twin = business(&s, spelling).await;
        let other = business(&s, "02199999999").await;
        says_no(&s, &said).await;
        let ids = closed(&s).await;
        assert!(ids.contains(&said) && ids.contains(&twin), "{spelling}");
        assert!(!ids.contains(&other), "{spelling}");

        let opp = s
            .create(
                "crm_opportunity",
                json!({"title": "نمونه", "business": twin}),
            )
            .await
            .unwrap();
        let draft = s
            .run(
                "crm.outreach.draft",
                json!({"opportunity": opp, "asset_tag": "x", "channel": "manual"}),
            )
            .await
            .unwrap();
        assert_eq!(draft, json!({"refused": "do_not_contact"}), "{spelling}");
        let mut conn = s.pool().acquire().await.unwrap();
        let sms = direct::check_sms(
            &mut conn,
            "2026-12-17T09:00:00Z".parse().unwrap(),
            "09120000000",
            "سلام",
        )
        .await
        .unwrap();
        assert_ne!(sms, Err("do_not_contact"), "another number stays open");
    }
}

#[tokio::test]
async fn a_contacts_no_stays_on_the_business_when_the_contact_goes() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let first = business(&s, "").await;
    let second = business(&s, "").await;
    let contact = says_no(&s, &first).await;
    let data = s.get("crm_business", &first).await.unwrap()["data"].clone();
    assert_eq!(data["do_not_contact"], true);
    assert!(data["notes"].as_str().unwrap().starts_with("تماس نگیرید ("));

    // Moved: both businesses stay closed.
    let row = s.get("crm_contact", &contact).await.unwrap();
    let mut moved: Value = row["data"].clone();
    moved["business"] = json!(second);
    s.run(
        "crm_contact.update",
        json!({"id": contact, "version": row["version"], "data": moved}),
    )
    .await
    .unwrap();
    assert_eq!(closed(&s).await.len(), 2);

    let row = s.get("crm_contact", &contact).await.unwrap();
    s.run(
        "crm_contact.delete",
        json!({"id": contact, "version": row["version"]}),
    )
    .await
    .unwrap();
    assert_eq!(closed(&s).await.len(), 2);
}

#[tokio::test]
async fn a_text_to_a_closed_number_is_refused_however_the_record_spells_it() {
    for spelling in [
        "۰۹۱۲۰۰۰۰۰۰۰",
        "+98 (912) 000-0000",
        "02112345678; 09120000000",
    ] {
        let s = Site::new(vec![Box::new(Crm)]).await;
        let said = business(&s, spelling).await;
        says_no(&s, &said).await;
        let mut conn = s.pool().acquire().await.unwrap();
        let sms = direct::check_sms(
            &mut conn,
            "2026-12-17T09:00:00Z".parse().unwrap(),
            "09120000000",
            "سلام",
        )
        .await
        .unwrap();
        assert_eq!(sms, Err("do_not_contact"), "{spelling}");
    }
}

#[tokio::test]
async fn the_numbers_of_a_twin_are_closed_but_no_one_beyond_it() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let said = business(&s, "02112345678").await;
    let twin = business(&s, "02112345678; 09120000001").await;
    let beyond = business(&s, "09120000001").await;
    says_no(&s, &said).await;
    let ids = closed(&s).await;
    assert!(ids.contains(&twin) && !ids.contains(&beyond));
    let mut conn = s.pool().acquire().await.unwrap();
    let sms = direct::check_sms(
        &mut conn,
        "2026-12-17T09:00:00Z".parse().unwrap(),
        "09120000001",
        "سلام",
    )
    .await
    .unwrap();
    assert_eq!(sms, Err("do_not_contact"));
}

#[tokio::test]
async fn a_contacts_no_never_cuts_the_owners_notes() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let notes = "ن".repeat(4000);
    let full = s
        .create(
            "crm_business",
            json!({"name": "کسب‌وکار نمونه", "city": "شیراز", "notes": notes}),
        )
        .await
        .unwrap();
    says_no(&s, &full).await;
    let (flag, kept): (bool, String) = sqlx::query_as(
        "SELECT json_extract(data, '$.do_not_contact') = 1, json_extract(data, '$.notes')
         FROM crm_crm_business WHERE id = ?",
    )
    .bind(&full)
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert!(flag);
    assert_eq!(kept, notes);
}

/// Another module reads a contact's name through the CRM, never its table:
/// a name, a contact without one, and a gone contact are told apart.
#[tokio::test]
async fn another_module_reads_a_contact_name_through_the_crm() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    s.set_enabled("crm", true).await;
    let b = business(&s, "02112345678").await;
    let named = says_no(&s, &b).await;
    let mut c = s.pool().acquire().await.unwrap();
    assert_eq!(
        direct::contact_name(&mut c, &named).await.unwrap(),
        Some(Some("مخاطب نمونه".to_owned()))
    );
    sqlx::query("UPDATE crm_crm_contact SET data = json_remove(data, '$.name') WHERE id = ?")
        .bind(&named)
        .execute(&mut *c)
        .await
        .unwrap();
    assert_eq!(
        direct::contact_name(&mut c, &named).await.unwrap(),
        Some(None)
    );
    assert_eq!(direct::contact_name(&mut c, "gone").await.unwrap(), None);
    // A name stored as a number is read as text: the flags of the send guard,
    // read in the same row, still come back.
    sqlx::query("UPDATE crm_crm_contact SET data = json_set(data, '$.name', 12) WHERE id = ?")
        .bind(&named)
        .execute(&mut *c)
        .await
        .unwrap();
    assert_eq!(
        direct::contact_name(&mut c, &named).await.unwrap(),
        Some(Some("12".to_owned()))
    );
    let flags = direct::contact_flags(&mut c, &named)
        .await
        .unwrap()
        .unwrap();
    assert!(flags.do_not_contact);
}
