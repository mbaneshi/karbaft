//! Erasing a tenant leaves nothing of them, a newer version's keys included.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{json, sqlx};
use karb_module_charges::Charges;

#[tokio::test]
async fn an_unknown_key_of_an_erased_tenant_is_nowhere() {
    let s = TestSite::new(vec![Box::new(Charges)]).await;
    let data = json!({"name": "مستأجر الف", "phone": "09120000001"});
    let tenant = s.create("charges_tenant", data).await.unwrap();
    // What a newer version would have written.
    sqlx::query(
        "UPDATE charges_charges_tenant
         SET data = json_set(data, '$.later', 'marked-7q') WHERE id = ?",
    )
    .bind(&tenant)
    .execute(s.pool())
    .await
    .unwrap();

    let input = json!({"tenant": tenant});
    s.run("charges.tenant.erase", input).await.unwrap();

    let held: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM charges_charges_tenant WHERE instr(data, 'marked-7q'))
              + (SELECT COUNT(*) FROM event_log
                 WHERE instr(concat(before, after, changed), 'marked-7q'))
              + (SELECT COUNT(*) FROM revisions WHERE instr(value, 'marked-7q'))
              + (SELECT COUNT(*) FROM document_version WHERE instr(body, 'marked-7q'))",
    )
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert_eq!(held, 0);
}
