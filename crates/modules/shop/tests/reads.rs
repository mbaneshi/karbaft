//! What the reads answer at their edges: ties, order, a row that is not there
//! and a stored row that does not fit its type.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, PageError, PageInput, Read, Value, json, sqlx};
use karb_module_shop::{Shop, product_page};

struct Store {
    s: Site,
    category: String,
    courier: String,
    settings: String,
}

async fn store() -> Store {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let category = s
        .create(
            "shop_category",
            json!({"name": "قاب", "slug": "cases", "position": 1,
                "attributes": [], "published": true}),
        )
        .await
        .unwrap();
    for (slug, published) in [("case", true), ("draft", false)] {
        s.create(
            "shop_product",
            json!({"name": slug, "slug": slug, "code": slug, "category": category,
                "price_rial": 1_000, "in_stock": true, "photos": [], "description": "",
                "attributes": [], "published": published}),
        )
        .await
        .unwrap();
    }
    let courier = s
        .create(
            "shop_delivery_method",
            json!({"name": "پیک", "price_rial": 600, "position": 1, "active": true}),
        )
        .await
        .unwrap();
    let settings = s
        .create(
            "shop_settings",
            json!({"key": "site", "on_delivery": true, "card": true,
                "card_number": "6037 9975 9999 9993", "card_holder": "نمونه", "after_note": ""}),
        )
        .await
        .unwrap();
    Store {
        s,
        category,
        courier,
        settings,
    }
}

/// An order the store has confirmed, and its page's token.
async fn accepted(st: &Store, n: u8) -> (String, String) {
    let token = format!("{n:02x}").repeat(24);
    let data = json!({"items": "case:1", "delivery": st.courier, "payment_method": "card",
        "name": "خریدار نمونه", "mobile": "09121234567", "province": "فارس", "city": "شیراز",
        "address": "خیابان نمونه", "postal_code": "", "note": "", "agree": "1",
        "token": token, "key": token, "quoted": format!("{}=1600", st.courier)});
    let visitor = st.s.visitor();
    let out =
        st.s.run_as(&visitor, "shop_order.intake", json!({ "data": data }))
            .await
            .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    act(
        st,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await
    .unwrap();
    (id, token)
}

async fn act(st: &Store, command: &str, id: &str, mut input: Value) -> Result<Value, CommandError> {
    let row = st.s.get("shop_order", id).await.unwrap();
    input["id"] = json!(id);
    input["seen_state"] = row["data"]["state"].clone();
    input["seen_payment"] = row["data"]["payment_state"].clone();
    st.s.run(command, input).await
}

async fn claim(st: &Store, token: &str, digits: &str) -> String {
    let visitor = st.s.visitor();
    let data = json!({"page": format!("orders/{token}"), "digits": digits});
    st.s.run_as(
        &visitor,
        "shop_payment_claim.intake",
        json!({ "data": data }),
    )
    .await
    .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// Writes `json` at `path` of a stored row, past every check of the type.
/// The order's triggers still hold the amounts and the state.
async fn spoil(st: &Store, table: &str, id: &str, path: &str, value: &str) {
    let sql = format!("UPDATE {table} SET data = json_set(data, '{path}', json(?)) WHERE id = ?");
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(value)
        .bind(id)
        .execute(st.s.pool())
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

fn is_broken(e: CommandError) {
    assert!(matches!(e, CommandError::Other(_)), "{e:?}");
}

#[tokio::test]
async fn the_attribute_check_reads_the_category_by_its_id() {
    let st = store().await;
    let check = |id: &str| json!({"category": id, "attributes": []});
    let out =
        st.s.run("shop.product.check", check(&st.category))
            .await
            .unwrap();
    assert_eq!(out["errors"], json!([]));
    let e =
        st.s.run("shop.product.check", check("nothing"))
            .await
            .unwrap_err();
    assert!(
        matches!(&e, CommandError::NotFound(w) if w == "category nothing"),
        "{e:?}"
    );
    spoil(&st, "shop_shop_category", &st.category, "$.attributes", "5").await;
    is_broken(
        st.s.run("shop.product.check", check(&st.category))
            .await
            .unwrap_err(),
    );
}

#[tokio::test]
async fn a_product_page_carries_the_id_of_the_product_shown() {
    let st = store().await;
    let rows = st.s.list("shop_product").await;
    let case = rows.iter().find(|p| p["data"]["slug"] == "case").unwrap();
    let mut read = Read::begin(st.s.pool()).await.unwrap();
    let page = |slug: &str| {
        let mut input = PageInput::default();
        input.params.insert("slug".into(), slug.into());
        input
    };
    let shown = product_page(&mut read, page("case")).await.unwrap();
    assert_eq!(shown["id"], case["id"]);
    for slug in ["draft", "nothing", ""] {
        let e = product_page(&mut read, page(slug)).await.unwrap_err();
        assert!(matches!(e, PageError::NotFound), "{slug}: {e:?}");
    }
}

#[tokio::test]
async fn an_order_is_loaded_by_its_id_or_not_at_all() {
    let st = store().await;
    let (id, _) = accepted(&st, 1).await;
    let input = json!({"id": "nothing", "state": "packed",
        "seen_state": "confirmed", "seen_payment": "unpaid"});
    let e = st.s.run("shop_order.set_state", input).await.unwrap_err();
    assert!(matches!(e, CommandError::EntityNotFound), "{e:?}");
    // A row the type cannot read: an error, and nothing is written over it.
    spoil(&st, "shop_shop_order", &id, "$.city", "5").await;
    let before = st.s.get("shop_order", &id).await.unwrap();
    let input = json!({"id": id, "state": "packed",
        "seen_state": "confirmed", "seen_payment": "unpaid"});
    is_broken(st.s.run("shop_order.set_state", input).await.unwrap_err());
    assert_eq!(st.s.get("shop_order", &id).await.unwrap(), before);
}

#[tokio::test]
async fn a_payment_taken_back_is_claimed_only_where_this_order_has_a_claim() {
    let st = store().await;
    let (said, token) = accepted(&st, 1).await;
    let (silent, _) = accepted(&st, 2).await;
    claim(&st, &token, "1111").await;
    claim(&st, &token, "2222").await;
    for (id, back) in [(&said, "claimed"), (&silent, "unpaid")] {
        act(&st, "shop_order.confirm_payment", id, json!({}))
            .await
            .unwrap();
        let out = act(
            &st,
            "shop_order.step_back",
            id,
            json!({"step": "payment", "reason": "x"}),
        )
        .await
        .unwrap();
        assert_eq!(out["payment_state"], back);
    }
}

fn system() -> Actor {
    Actor {
        perms: vec!["shop_order:system".into()],
        ..Actor::system()
    }
}

async fn note(st: &Store, claim: &str) -> Result<Value, CommandError> {
    let input = json!({"entity_type": "shop_payment_claim", "entity_id": claim,
        "event": "shop_payment_claim.created", "at": "2026-12-22T00:00:00Z"});
    st.s.run_as(&system(), "shop_order.note_claim", input)
        .await
        .map(|out| out["noted"].clone())
}

#[tokio::test]
async fn a_claim_that_names_no_order_is_not_noted() {
    let st = store().await;
    let (_, token) = accepted(&st, 1).await;
    let id = claim(&st, &token, "1111").await;
    assert_eq!(note(&st, "nothing").await.unwrap(), false);
    spoil(&st, "shop_shop_payment_claim", &id, "$.order", "7").await;
    is_broken(note(&st, &id).await.unwrap_err());
    spoil(&st, "shop_shop_payment_claim", &id, "$.order", "null").await;
    assert_eq!(note(&st, &id).await.unwrap(), false);
}

/// The retention run a month on, with no period given: the settings' is used.
async fn blank(st: &Store) -> Result<Value, CommandError> {
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(40 * 86_400);
    let owner = st.s.owner().clone();
    st.s.run_at(&owner, "shop_order.retention", json!({}), later.into())
        .await
        .map(|out| out["blanked"].clone())
}

async fn cancelled_order(st: &Store) {
    let (id, _) = accepted(st, 1).await;
    act(st, "shop_order.cancel", &id, json!({"reason": "x"}))
        .await
        .unwrap();
}

async fn period(st: &Store, value: &str) {
    let path = "$.blank_after_days";
    spoil(st, "shop_shop_settings", &st.settings, path, value).await;
}

#[tokio::test]
async fn the_retention_period_is_the_settings_number_and_nothing_else() {
    let st = store().await;
    cancelled_order(&st).await;
    for broken in ["\"30\"", "30.5", "-30", "4294967296", "[30]", "{\"a\":1}"] {
        period(&st, broken).await;
        assert!(blank(&st).await.is_err(), "{broken}");
    }
    period(&st, "null").await;
    assert_eq!(blank(&st).await.unwrap(), 0);
    period(&st, "60").await;
    assert_eq!(blank(&st).await.unwrap(), 0);
    period(&st, "30").await;
    assert_eq!(blank(&st).await.unwrap(), 1);
}

#[tokio::test]
async fn a_stored_yes_for_the_period_reads_as_one_day() {
    let st = store().await;
    cancelled_order(&st).await;
    period(&st, "true").await;
    assert_eq!(blank(&st).await.unwrap(), 1);
}

#[tokio::test]
async fn every_claim_of_a_blanked_order_is_blanked_the_older_first() {
    let st = store().await;
    let (id, token) = accepted(&st, 1).await;
    let (other, kept) = accepted(&st, 2).await;
    let first = claim(&st, &token, "1111").await;
    let apart = claim(&st, &kept, "3333").await;
    let second = claim(&st, &token, "2222").await;
    for state in ["packed", "delivered"] {
        act(&st, "shop_order.set_state", &id, json!({"state": state}))
            .await
            .unwrap();
    }
    let input = json!({"older_than_days": 30});
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(40 * 86_400);
    let owner = st.s.owner().clone();
    let out =
        st.s.run_at(&owner, "shop_order.retention", input, later.into())
            .await
            .unwrap();
    assert_eq!(out["blanked"], 1);
    let updated: Vec<String> = sqlx::query_scalar(
        "SELECT entity_id FROM event_log
         WHERE event = 'shop_payment_claim.updated' ORDER BY seq",
    )
    .fetch_all(st.s.pool())
    .await
    .unwrap();
    assert_eq!(updated, [first, second]);
    let digits = st.s.get("shop_payment_claim", &apart).await.unwrap();
    assert_eq!(digits["data"]["digits"], "3333");
    assert_eq!(
        st.s.get("shop_order", &other).await.unwrap()["data"]["blanked_at"],
        Value::Null
    );
}
