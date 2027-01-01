//! Cart and order (shop step 2) on the SDK test kit: what an order takes and
//! refuses, the allowed moves, what is logged and what an agent sees, the
//! payment claim, and the blanking of old buyers' details.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_shop::Shop;

/// A token as a loader makes one (48 hex letters), different on every call.
fn token() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{nanos:032x}{:016x}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// The module does not depend on `chrono`; the kit's `run_at` takes its
/// time, which converts from this.
fn days_from_now(days: u64) -> std::time::SystemTime {
    std::time::SystemTime::now() + std::time::Duration::from_secs(days * 86_400)
}

struct Store {
    s: Site,
    courier: String,
    /// The `shop_settings` row.
    settings: String,
}

async fn product(
    s: &Site,
    category: &str,
    slug: &str,
    price: i64,
    in_stock: bool,
    published: bool,
) {
    s.create(
        "shop_product",
        json!({"name": format!("کالای {slug}"), "slug": slug, "code": slug, "category": category,
            "price_rial": price, "in_stock": in_stock, "photos": [], "description": "",
            "attributes": [], "published": published}),
    )
    .await
    .unwrap();
}

async fn store() -> Store {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let category = |slug: &str, published: bool| json!({"name": slug, "slug": slug, "position": 1, "attributes": [], "published": published});
    let open = s
        .create("shop_category", category("open", true))
        .await
        .unwrap();
    let hidden = s
        .create("shop_category", category("hidden", false))
        .await
        .unwrap();
    product(&s, &open, "case", 2_500_000, true, true).await;
    product(&s, &open, "charger", 4_000_000, true, true).await;
    product(&s, &open, "gone", 1_000, false, true).await;
    product(&s, &open, "call", 0, true, true).await;
    product(&s, &open, "draft", 1_000, true, false).await;
    product(&s, &hidden, "secret", 1_000, true, true).await;
    for i in 0..31 {
        product(&s, &open, &format!("p{i}"), 1_000, true, true).await;
    }
    let courier = s
        .create(
            "shop_delivery_method",
            json!({"name": "پیک", "price_rial": 600_000, "position": 2, "active": true}),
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
        courier,
        settings,
    }
}

fn order(store: &Store, token: &str) -> Value {
    json!({"items": "case:2,charger:1", "delivery": store.courier, "payment_method": "card",
        "name": "مریم آزمایشی", "mobile": "۰۹۱۲۱۲۳۴۵۶۷", "province": "فارس", "city": "شیراز",
        "address": "خیابان نمونه، پلاک ۷", "postal_code": "۷۱۳۴۵-۶۷۸۹۰", "note": "زنگ دوم",
        "agree": "1", "token": token, "key": token})
}

/// The buyer's values, as they must appear nowhere but on the order's row.
const BUYER: [&str; 5] = ["مریم", "09121234567", "پلاک", "7134567890", "زنگ دوم"];

/// The total the form would show now for what `data` asks, as `quoted`.
async fn shown_now(store: &Store, data: &Value) -> String {
    let products = store.s.list("shop_product").await;
    let price = |slug: &str| {
        let found = products.iter().find(|p| p["data"]["slug"] == slug);
        found.map_or(0, |p| p["data"]["price_rial"].as_i64().unwrap())
    };
    let items: i64 = data["items"]
        .as_str()
        .unwrap_or("")
        .split(',')
        .filter_map(|line| line.split_once(':'))
        .map(|(slug, qty)| price(slug).saturating_mul(qty.parse().unwrap_or(0)))
        .fold(0, i64::saturating_add);
    store
        .s
        .list("shop_delivery_method")
        .await
        .iter()
        .map(|m| {
            let rial = m["data"]["price_rial"].as_i64().unwrap();
            let id = m["id"].as_str().unwrap();
            format!("{id}={};", items.saturating_add(rial))
        })
        .collect()
}

async fn intake(store: &Store, mut data: Value) -> Result<String, CommandError> {
    if data.get("quoted").is_none() {
        data["quoted"] = json!(shown_now(store, &data).await);
    }
    let visitor = store.s.visitor();
    let out = store
        .s
        .run_as(&visitor, "shop_order.intake", json!({ "data": data }))
        .await?;
    Ok(out["id"].as_str().unwrap().to_owned())
}

async fn placed(store: &Store) -> (String, String) {
    let token = token();
    let id = intake(store, order(store, &token)).await.unwrap();
    (id, token)
}

/// An order the store has confirmed: its buyer may now say they paid.
async fn accepted(store: &Store) -> (String, String) {
    let (id, token) = placed(store).await;
    let confirm = json!({"id": id, "state": "confirmed"});
    act(store, "shop_order.set_state", confirm).await.unwrap();
    (id, token)
}

async fn data(store: &Store, id: &str) -> Value {
    store.s.get("shop_order", id).await.unwrap()["data"].clone()
}

fn codes(e: CommandError) -> Vec<(String, String)> {
    match e {
        CommandError::Invalid(f) => f.codes.into_iter().collect(),
        CommandError::Other(e) => match e.downcast::<CommandError>() {
            Ok(e) => codes(e),
            Err(e) => panic!("{e:?}"),
        },
        other => panic!("{other:?}"),
    }
}

async fn orders(store: &Store) -> usize {
    store.s.list("shop_order").await.len()
}

#[tokio::test]
async fn an_order_takes_every_price_from_the_catalogue() {
    let st = store().await;
    st.s.link_owner_chat("chat-1").await;
    let mut form = order(&st, &token());
    // What a visitor may not set is dropped, whatever the form says.
    for (field, value) in [
        ("total_rial", json!(1)),
        ("currency", json!("EUR")),
        ("items_rial", json!(1)),
        ("delivery_rial", json!(0)),
        ("state", json!("delivered")),
        ("payment_state", json!("paid")),
        ("number", json!(5)),
    ] {
        form[field] = value;
    }
    let id = intake(&st, form).await.unwrap();
    let row = data(&st, &id).await;
    assert_eq!(row["number"], 1001);
    assert_eq!(row["title"], "سفارش ۱۰۰۱");
    assert_eq!(row["state"], "new");
    assert_eq!(row["payment_state"], "unpaid");
    assert_eq!(row["items_rial"], 9_000_000);
    assert_eq!(row["delivery_name"], "پیک");
    assert_eq!(row["delivery_rial"], 600_000);
    assert_eq!(row["total_rial"], 9_600_000);
    assert_eq!(row["lines"][0]["qty"], 2);
    assert_eq!(row["lines"][0]["total_rial"], 5_000_000);
    assert_eq!(row["mobile"], "09121234567");
    assert_eq!(row["postal_code"], "7134567890");
    assert_eq!(row["items"], "");
    assert!(row["agreed_to"].as_str().unwrap().contains("می‌پذیرم"));
    assert!(row["agreed_at"].is_string() && row["placed_at"].is_string());

    let (next, _) = placed(&st).await;
    assert_eq!(data(&st, &next).await["number"], 1002);

    // The owner hears the number and the total, and nothing about the buyer.
    let out = st.s.outbox().await;
    assert_eq!(out.len(), 2);
    assert!(
        out[0].2.contains("۱۰۰۱") && out[0].2.contains("۹۶۰٬۰۰۰ تومان"),
        "{}",
        out[0].2
    );
    for value in BUYER {
        assert!(!out[0].2.contains(value), "{value} in the owner's alert");
    }
}

#[tokio::test]
async fn no_buyer_value_reaches_the_event_log() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    act(
        &st,
        "shop_order.cancel",
        json!({"id": id, "reason": "مریم خواست"}),
    )
    .await
    .unwrap();
    let logged: Vec<String> =
        sqlx::query_scalar("SELECT coalesce(before, '') || coalesce(after, '') FROM event_log")
            .fetch_all(st.s.pool())
            .await
            .unwrap();
    let all = logged.join("\n");
    for value in BUYER {
        assert!(!all.contains(value), "{value} is in the event log");
    }
    assert!(
        all.contains("cancelled"),
        "the move is in the history: {all}"
    );
}

#[tokio::test]
async fn each_refusal_stores_nothing() {
    let st = store().await;
    let many: Vec<String> = (0..31).map(|i| format!("p{i}:1")).collect();
    let many = many.join(",");
    let (letters, short) = ("g".repeat(48), "a".repeat(47));
    let cases: Vec<(&str, &str, &str)> = vec![
        ("items", "nothing:1", "unknown"),
        ("items", "draft:1", "unknown"),
        ("items", "secret:1", "unknown"),
        ("items", "case:1,gone:1", "stock"),
        ("items", "call:1", "price"),
        ("items", "case:0", "quantity"),
        ("items", "case:21", "quantity"),
        ("items", "", "empty"),
        ("items", &many, "lines"),
        ("delivery", "nope", "delivery"),
        ("name", "  ", "required"),
        ("province", "", "required"),
        ("city", "", "required"),
        ("address", "", "required"),
        ("mobile", "123", "phone"),
        ("mobile", "", "phone"),
        ("postal_code", "123", "postal_code"),
        ("agree", "", "consent"),
        ("province", "نارنیا", "province"),
        ("key", "", "key"),
        ("key", "abc", "key"),
        ("key", &letters, "key"),
        ("key", &short, "key"),
    ];
    for (field, value, code) in cases {
        let mut form = order(&st, &token());
        form[field] = json!(value);
        let refused = codes(intake(&st, form).await.unwrap_err());
        assert_eq!(
            refused,
            [(format!("/data/{field}"), code.to_owned())],
            "{field} = {value}"
        );
    }
    // A way to pay that is off.
    st.s.run(
        "shop_settings.update",
        json!({"id": st.settings, "version": 1, "data": {"key": "site", "on_delivery": true,
            "card": false, "card_number": "", "card_holder": "", "after_note": ""}}),
    )
    .await
    .unwrap();
    let refused = codes(intake(&st, order(&st, &token())).await.unwrap_err());
    assert_eq!(refused[0].0, "/data/payment_method");
    assert_eq!(orders(&st).await, 0);
    assert!(st.s.outbox().await.is_empty());
}

#[tokio::test]
async fn a_double_submit_makes_one_order() {
    let st = store().await;
    let token = token();
    intake(&st, order(&st, &token)).await.unwrap();
    // Everything identical (the server then makes the same token).
    let second = codes(intake(&st, order(&st, &token)).await.unwrap_err());
    assert_eq!(second, [("/data/token".to_owned(), "again".to_owned())]);
    // The same key with other content (the server makes another token).
    let mut other = order(&st, &token);
    other["city"] = json!("مرودشت");
    other["token"] = json!(self::token());
    let third = codes(intake(&st, other).await.unwrap_err());
    assert_eq!(third, [("/data/key".to_owned(), "sent".to_owned())]);
    assert_eq!(orders(&st).await, 1);
    // The refused one took no number.
    let (next, _) = placed(&st).await;
    assert_eq!(data(&st, &next).await["number"], 1002);
}

#[tokio::test]
async fn only_the_allowed_moves_are_made() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    let go = |state: &str| json!({"id": id, "state": state});
    for state in ["packed", "sent", "delivered", "new", "cancelled"] {
        let out = act(&st, "shop_order.set_state", go(state)).await;
        assert!(
            matches!(out, Err(CommandError::Invalid(_))),
            "new -> {state}"
        );
    }
    let out = act(&st, "shop_order.confirm_payment", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["payment_state"], "paid");
    assert!(
        act(&st, "shop_order.confirm_payment", json!({"id": id}))
            .await
            .is_err()
    );
    for state in ["confirmed", "packed", "sent", "delivered"] {
        let out = act(&st, "shop_order.set_state", go(state)).await.unwrap();
        assert_eq!(out["state"], state);
    }
    assert!(
        act(&st, "shop_order.cancel", json!({"id": id, "reason": "دیر"}))
            .await
            .is_err(),
        "a delivered order cannot be cancelled"
    );

    // A packed order may be handed over; a cancel needs a reason and ends it.
    let (second, _) = placed(&st).await;
    for state in ["confirmed", "packed", "delivered"] {
        act(
            &st,
            "shop_order.set_state",
            json!({"id": second, "state": state}),
        )
        .await
        .unwrap();
    }
    let (third, _) = placed(&st).await;
    assert!(
        act(
            &st,
            "shop_order.cancel",
            json!({"id": third, "reason": " "})
        )
        .await
        .is_err()
    );
    let out = act(
        &st,
        "shop_order.cancel",
        json!({"id": third, "reason": "پشیمان شد"}),
    )
    .await
    .unwrap();
    assert_eq!(out["state"], "cancelled");
    for command in ["shop_order.set_state", "shop_order.confirm_payment"] {
        let input = if command.ends_with("state") {
            json!({"id": third, "state": "confirmed"})
        } else {
            json!({"id": third})
        };
        assert!(act(&st, command, input).await.is_err(), "{command}");
    }
}

#[tokio::test]
async fn the_generated_writes_cannot_move_an_order_or_change_its_amounts() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    let before = st.s.get("shop_order", &id).await.unwrap();
    for (field, value) in [
        ("total_rial", json!(1)),
        ("items_rial", json!(1)),
        ("delivery_rial", json!(0)),
        ("delivery_name", json!("رایگان")),
        ("lines", json!([])),
        ("number", json!(1)),
        ("token", json!(token())),
        ("key", json!(token())),
        ("token_hash", json!("0".repeat(64))),
        ("key_hash", json!("0".repeat(64))),
        ("payment_method", json!("on_delivery")),
        ("placed_at", json!("2020-01-01T00:00:00.000Z")),
        ("state", json!("delivered")),
        ("state", json!("cancelled")),
        ("payment_state", json!("refunded")),
        // Allowed moves too: only the order's own commands make them.
        ("state", json!("confirmed")),
        ("payment_state", json!("claimed")),
        ("payment_state", json!("paid")),
    ] {
        let mut changed = before["data"].clone();
        changed[field] = value;
        let out =
            st.s.run(
                "shop_order.update",
                json!({"id": id, "version": before["version"], "data": changed}),
            )
            .await;
        assert!(out.is_err(), "{field} was changed");
    }
    assert_eq!(st.s.get("shop_order", &id).await.unwrap(), before);
    // The buyer's own details may be corrected.
    let mut changed = before["data"].clone();
    changed["address"] = json!("نشانی تازه");
    st.s.run(
        "shop_order.update",
        json!({"id": id, "version": before["version"], "data": changed}),
    )
    .await
    .unwrap();

    // A create computes: it takes no state or amount, and prices the list.
    for (field, value) in [
        ("state", json!("delivered")),
        ("payment_state", json!("paid")),
        ("total_rial", json!(1)),
        ("number", json!(7)),
    ] {
        let mut form = order(&st, "");
        form[field] = value;
        assert!(st.s.create("shop_order", form).await.is_err(), "{field}");
    }
    let made = st.s.create("shop_order", order(&st, "")).await.unwrap();
    let row = data(&st, &made).await;
    assert_eq!(row["total_rial"], 9_600_000);
    assert_eq!(
        (row["token"].as_str(), row["token_hash"].as_str()),
        (Some(""), Some(""))
    );
}

#[tokio::test]
async fn an_agent_places_confirms_and_claims_nothing() {
    let st = store().await;
    let (id, token) = placed(&st).await;
    let agent: Actor = st.s.agent();
    let shown = |mut input: Value| {
        input["seen_state"] = json!("new");
        input["seen_payment"] = json!("unpaid");
        input
    };
    for (command, input) in [
        ("shop_order.confirm_payment", shown(json!({"id": id}))),
        (
            "shop_order.set_state",
            shown(json!({"id": id, "state": "confirmed"})),
        ),
        ("shop_order.cancel", shown(json!({"id": id, "reason": "x"}))),
    ] {
        // People only: not even as a proposal.
        let out = st.s.run_as(&agent, command, input).await;
        assert!(
            matches!(out, Err(CommandError::Forbidden { .. })),
            "{command}: {out:?}"
        );
    }
    let input = json!({"data": order(&st, "")});
    let out = st.s.run_as(&agent, "shop_order.create", input).await;
    assert!(matches!(out, Err(CommandError::NeedsApproval)), "{out:?}");
    // The intake commands run without approval, so the hooks refuse an agent.
    for (command, input) in [
        ("shop_order.intake", order(&st, &self::token())),
        (
            "shop_payment_claim.intake",
            json!({"page": format!("orders/{token}"), "digits": "1234"}),
        ),
    ] {
        let out = st.s.run_as(&agent, command, json!({ "data": input })).await;
        assert!(out.is_err(), "{command}");
    }
    assert_eq!(orders(&st).await, 1);
    assert!(st.s.list("shop_payment_claim").await.is_empty());
}

/// A person's action from a screen that shows the order as it is now.
async fn act(store: &Store, command: &str, mut input: Value) -> Result<Value, CommandError> {
    let row = data(store, input["id"].as_str().unwrap()).await;
    input["seen_state"] = row["state"].clone();
    input["seen_payment"] = row["payment_state"].clone();
    store.s.run(command, input).await
}

async fn claim(store: &Store, page: &str, digits: &str) -> Result<Value, CommandError> {
    let visitor = store.s.visitor();
    store
        .s
        .run_as(
            &visitor,
            "shop_payment_claim.intake",
            json!({"data": {"page": page, "digits": digits}}),
        )
        .await
}

#[tokio::test]
async fn a_claim_is_for_the_order_whose_page_it_was_sent_from() {
    let st = store().await;
    let (id, token) = accepted(&st).await;
    let (other, _) = accepted(&st).await;
    let page = format!("orders/{token}");
    for bad in [
        format!("orders/{}", "0".repeat(48)),
        format!("products/{token}"),
        "orders/abc".to_owned(),
        "home".to_owned(),
    ] {
        assert!(claim(&st, &bad, "1234").await.is_err(), "{bad}");
    }
    // A visitor cannot name an order by its id.
    let visitor = st.s.visitor();
    let out =
        st.s.run_as(
            &visitor,
            "shop_payment_claim.intake",
            json!({"data": {"order": id, "digits": "1234"}}),
        )
        .await;
    assert!(out.is_err());
    for digits in ["12", "abcd", ""] {
        assert!(claim(&st, &page, digits).await.is_err(), "{digits}");
    }
    assert_eq!(data(&st, &id).await["payment_state"], "unpaid");

    claim(&st, &format!("en/{page}"), "۱۲۳۴").await.unwrap();
    assert_eq!(data(&st, &id).await["payment_state"], "claimed");
    assert_eq!(data(&st, &other).await["payment_state"], "unpaid");
    let claims = st.s.list("shop_payment_claim").await;
    assert_eq!(claims[0]["data"]["order"], id.as_str());
    assert_eq!(claims[0]["data"]["digits"], "1234");
    assert_eq!(
        claims[0]["data"]["page"],
        Value::Null,
        "the token is not kept"
    );
    // The same words again (a double click, Back and send) add no claim.
    let again = claim(&st, &page, "12 34").await.unwrap_err();
    assert_eq!(
        codes(again),
        [("/data/token".to_owned(), "again".to_owned())]
    );
    assert_eq!(st.s.list("shop_payment_claim").await.len(), 1);
    for digits in ["9981", "9982", "9983", "9984"] {
        claim(&st, &page, digits).await.unwrap();
    }
    assert!(claim(&st, &page, "9985").await.is_err(), "too many");

    // Nothing to claim on an order paid on delivery.
    let cod = self::token();
    let mut form = order(&st, &cod);
    form["payment_method"] = json!("on_delivery");
    intake(&st, form).await.unwrap();
    assert!(claim(&st, &format!("orders/{cod}"), "1234").await.is_err());

    // A claimed order can be confirmed.
    act(&st, "shop_order.confirm_payment", json!({"id": id}))
        .await
        .unwrap();
}

async fn set_period(store: &Store, days: u32) {
    let row = store.s.get("shop_settings", &store.settings).await.unwrap();
    let mut data = row["data"].clone();
    data["blank_after_days"] = json!(days);
    let input = json!({"id": store.settings, "version": row["version"], "data": data});
    store.s.run("shop_settings.update", input).await.unwrap();
}

#[tokio::test]
async fn a_person_may_blank_by_a_period_given_with_the_command() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    act(&st, "shop_order.cancel", json!({"id": id, "reason": "x"}))
        .await
        .unwrap();
    let owner = st.s.owner().clone();
    let out =
        st.s.run_at(
            &owner,
            "shop_order.retention",
            json!({"older_than_days": 30}),
            days_from_now(31).into(),
        )
        .await
        .unwrap();
    assert_eq!(out["blanked"], 1);
}

#[tokio::test]
async fn old_finished_orders_lose_the_buyer_and_keep_the_sale() {
    let st = store().await;
    let (done, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "4321")
        .await
        .unwrap();
    for state in ["packed", "delivered"] {
        act(
            &st,
            "shop_order.set_state",
            json!({"id": done, "state": state}),
        )
        .await
        .unwrap();
    }
    let (cancelled, _) = placed(&st).await;
    act(
        &st,
        "shop_order.cancel",
        json!({"id": cancelled, "reason": "مریم"}),
    )
    .await
    .unwrap();
    let (open, _) = placed(&st).await;
    let sale = data(&st, &done).await;

    let run = async |days: u64| {
        let owner = st.s.owner().clone();
        st.s.run_at(
            &owner,
            "shop_order.retention",
            json!({}),
            days_from_now(days).into(),
        )
        .await
        .unwrap()["blanked"]
            .as_u64()
            .unwrap()
    };
    // No period set: everything is kept, however old.
    assert_eq!(run(10_000).await, 0);
    assert_eq!(data(&st, &done).await, sale);
    set_period(&st, 90).await;
    assert_eq!(run(89).await, 0);
    assert_eq!(data(&st, &done).await, sale);
    assert_eq!(run(91).await, 2);
    assert_eq!(run(91).await, 0, "once");

    for id in [&done, &cancelled] {
        let row = data(&st, id).await;
        let text = row.to_string();
        for value in BUYER {
            assert!(!text.contains(value), "{value} is kept");
        }
        assert_eq!(row["mobile"], Value::Null);
        assert_eq!(row["cancel_reason"], "");
        assert!(row["blanked_at"].is_string());
    }
    let row = data(&st, &done).await;
    for field in [
        "number",
        "lines",
        "items_rial",
        "delivery_rial",
        "total_rial",
        "token_hash",
    ] {
        assert_eq!(row[field], sale[field], "{field}");
    }
    let claims = st.s.list("shop_payment_claim").await;
    assert_eq!(claims[0]["data"]["digits"], "");
    assert!(!claims[0].to_string().contains("۴۳۲۱"));
    // An open order is left alone, whatever its age.
    assert_eq!(run(5000).await, 0);
    assert_eq!(data(&st, &open).await["mobile"], "09121234567");
}

#[tokio::test]
async fn a_blanked_order_and_claim_keep_no_key_of_a_newer_version() {
    let st = store().await;
    let (id, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "4321")
        .await
        .unwrap();
    for state in ["packed", "delivered"] {
        let input = json!({"id": id, "state": state});
        act(&st, "shop_order.set_state", input).await.unwrap();
    }
    for table in ["shop_shop_order", "shop_shop_payment_claim"] {
        let sql = format!("UPDATE {table} SET data = json_set(data, '$.later', 'mark-1')");
        let done = sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(st.s.pool())
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1, "{table}");
    }
    let owner = st.s.owner().clone();
    let input = json!({"older_than_days": 30});
    let at = days_from_now(31).into();
    let out = st.s.run_at(&owner, "shop_order.retention", input, at).await;
    assert_eq!(out.unwrap()["blanked"], 1);

    let columns: Vec<(String, String)> = sqlx::query_as(
        "SELECT m.name, c.name FROM sqlite_master m, pragma_table_info(m.name) c
         WHERE m.type = 'table'",
    )
    .fetch_all(st.s.pool())
    .await
    .unwrap();
    for (table, column) in columns {
        let sql = format!(
            "SELECT COUNT(*) FROM \"{table}\" WHERE instr(CAST(\"{column}\" AS TEXT), 'mark-1')"
        );
        let held: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(st.s.pool())
            .await
            .unwrap();
        assert_eq!(held, 0, "{table}.{column}");
    }
}

#[tokio::test]
async fn erasing_an_order_erases_its_claims() {
    let st = store().await;
    let (id, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "4321")
        .await
        .unwrap();
    st.s.run("shop_order.erase", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(orders(&st).await, 0);
    assert!(st.s.list("shop_payment_claim").await.is_empty());
    // The number is not given again.
    let (next, _) = placed(&st).await;
    assert_eq!(data(&st, &next).await["number"], 1002);
}

#[tokio::test]
async fn the_card_number_is_sixteen_digits_and_there_is_one_settings_row() {
    let st = store().await;
    let row = |number: &str, key: &str| {
        json!({"key": key, "on_delivery": true, "card": true, "card_number": number,
            "card_holder": "نمونه", "after_note": ""})
    };
    for data in [
        row("1234", "site"),
        row("", "site"),
        row("6037 9975 9999 9993", "other"),
        row("6037 9975 9999 9993", "site"),
    ] {
        assert!(st.s.create("shop_settings", data).await.is_err());
    }
}

/// Every text a visitor sends has a limit that is held, whatever enforces it.
#[tokio::test]
async fn an_overlong_value_is_refused_for_every_field_a_visitor_sends() {
    let st = store().await;
    let long = |unit: &str, n: usize| unit.repeat(n);
    let cases = [
        ("name", long("ا", 81)),
        ("mobile", long("0", 101)),
        ("province", long("ا", 41)),
        ("city", long("ا", 61)),
        ("address", long("ا", 401)),
        ("postal_code", format!("71345{}67890", long("-", 30))),
        ("note", long("ا", 501)),
        ("items", long("case:1,", 400)),
        ("delivery", long("a", 65)),
        ("agree", long("1", 9)),
        ("token", long("a", 49)),
        ("key", long("a", 49)),
    ];
    let mut accepted = vec![];
    for (field, value) in cases {
        let mut form = order(&st, &token());
        form[field] = json!(value);
        match intake(&st, form).await {
            Ok(_) => accepted.push((field.to_owned(), "accepted".to_owned())),
            Err(e) => {
                let found = codes(e);
                println!("{field}: {found:?}");
                if found
                    .iter()
                    .any(|(path, _)| path != &format!("/data/{field}"))
                {
                    accepted.push((field.to_owned(), format!("{found:?}")));
                }
            }
        }
    }
    let (_, token) = placed(&st).await;
    let page = format!("orders/{token}");
    let spaced = format!("12{}34", long(" ", 50));
    for (field, page, digits) in [
        ("digits", page.clone(), long("1", 41)),
        ("digits", page.clone(), spaced),
        (
            "page",
            format!("{}{page}", long("a/", 100)),
            "1234".to_owned(),
        ),
    ] {
        match claim(&st, &page, &digits).await {
            Ok(_) => accepted.push((field.to_owned(), "accepted".to_owned())),
            Err(e) => println!("{field}: {:?}", codes(e)),
        }
    }
    assert!(accepted.is_empty(), "{accepted:?}");
    // A valid number padded with spaces is normalized before any hook sees
    // it: only its eleven digits are ever stored.
    let mut form = order(&st, &self::token());
    form["mobile"] = json!(format!("0912{}1234567", long(" ", 40)));
    let id = intake(&st, form).await.unwrap();
    assert_eq!(data(&st, &id).await["mobile"], "09121234567");
}

/// The token is a key to a page, not data: neither it nor the form's key is
/// in any column of any table, the event log among them.
#[tokio::test]
async fn neither_the_token_nor_the_key_is_stored_anywhere() {
    let st = store().await;
    let token = token();
    let mut form = order(&st, &token);
    let key = self::token();
    form["key"] = json!(key);
    // A hash a form sends is not an intake field: the row's own is kept.
    form["token_hash"] = json!("chosen");
    form["key_hash"] = json!("chosen");
    let id = intake(&st, form).await.unwrap();
    let confirm = json!({"id": id, "state": "confirmed"});
    act(&st, "shop_order.set_state", confirm).await.unwrap();
    claim(&st, &format!("orders/{token}"), "1234")
        .await
        .unwrap();
    let row = data(&st, &id).await;
    assert_eq!(row["token_hash"].as_str().unwrap().len(), 64);
    assert_ne!(row["key_hash"], "chosen");

    let tables: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(st.s.pool())
            .await
            .unwrap();
    for table in tables {
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
            .bind(&table)
            .fetch_all(st.s.pool())
            .await
            .unwrap();
        for column in columns {
            for secret in [&token, &key] {
                let found: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                    "SELECT COUNT(*) FROM \"{table}\" WHERE instr(CAST(\"{column}\" AS TEXT), ?) > 0"
                )))
                .bind(secret)
                .fetch_one(st.s.pool())
                .await
                .unwrap();
                assert_eq!(found, 0, "{table}.{column} holds a secret");
            }
        }
    }
}

/// Reads are generated from the `x-agent` marks, so their absence is what
/// shows that no field of an order or of a claim carries one.
#[tokio::test]
async fn no_model_can_read_an_order_or_a_claim() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    let agent: Actor = st.s.agent();
    for command in [
        "shop_order.read",
        "shop_order.find",
        "shop_payment_claim.read",
        "shop_payment_claim.find",
    ] {
        let out = st.s.run_as(&agent, command, json!({"id": id})).await;
        assert!(
            matches!(out, Err(CommandError::NotFound(_))),
            "{command}: {out:?}"
        );
    }
}

#[tokio::test]
async fn a_claim_is_written_into_the_orders_own_history_once() {
    let st = store().await;
    let (id, token) = accepted(&st).await;
    let visitor = st.s.visitor();
    for digits in ["1234", "5678"] {
        st.s.run_as(
            &visitor,
            "shop_payment_claim.intake",
            json!({"data": {"page": format!("orders/{token}"), "digits": digits}}),
        )
        .await
        .unwrap();
    }
    let claims: Vec<String> =
        st.s.list("shop_payment_claim")
            .await
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_owned())
            .collect();
    let system = Actor {
        perms: vec!["shop_order:system".into()],
        ..Actor::system()
    };
    let note = async |claim: &str| {
        let input = json!({"entity_type": "shop_payment_claim", "entity_id": claim,
            "event": "shop_payment_claim.created", "at": "2026-12-22T00:00:00Z"});
        st.s.run_as(&system, "shop_order.note_claim", input)
            .await
            .unwrap()["noted"]
            .clone()
    };
    let lines = async || -> Vec<String> {
        sqlx::query_scalar(
            "SELECT event FROM event_log WHERE entity_type = 'shop_order' AND entity_id = ?
             ORDER BY seq",
        )
        .bind(&id)
        .fetch_all(st.s.pool())
        .await
        .unwrap()
    };
    // The same claim event delivered twice: one line, though another claim
    // is still to come.
    assert_eq!(note(&claims[0]).await, true);
    assert_eq!(note(&claims[0]).await, false);
    assert_eq!(
        lines().await,
        [
            "shop_order.created",
            "shop_order.updated",
            "shop_order.payment_claimed"
        ]
    );
    assert_eq!(note(&claims[1]).await, true);
    assert_eq!(note(&claims[1]).await, false);
    assert_eq!(lines().await.len(), 4);
    // The extra events are not versions: the order can still be changed.
    act(
        &st,
        "shop_order.set_state",
        json!({"id": id, "state": "packed"}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_claim_subscription_schedules_its_command() {
    let st = store().await;
    let scanner = Actor {
        perms: vec!["subscription:system".into()],
        ..Actor::system()
    };
    let scan = async || {
        st.s.run_as(&scanner, "subscription.scan", json!({}))
            .await
            .unwrap()["scheduled"]
            .clone()
    };
    // The first pass only places the bookmark.
    assert_eq!(scan().await, 0);
    let (_, token) = accepted(&st).await;
    let visitor = st.s.visitor();
    st.s.run_as(
        &visitor,
        "shop_payment_claim.intake",
        json!({"data": {"page": format!("orders/{token}"), "digits": "1234"}}),
    )
    .await
    .unwrap();
    assert_eq!(scan().await, 1);
}

#[tokio::test]
async fn a_card_of_zeros_is_refused_so_card_payment_is_not_offered() {
    let st = store().await;
    let data = json!({"key": "site", "on_delivery": true, "card": true,
        "card_number": "0000 0000 0000 0000", "card_holder": "نمونه", "after_note": ""});
    let out =
        st.s.run(
            "shop_settings.update",
            json!({"id": st.settings, "data": data, "version": 1}),
        )
        .await;
    assert!(out.is_err(), "{out:?}");
}

#[tokio::test]
async fn a_mistyped_card_or_a_missing_holder_is_refused_on_save() {
    let st = store().await;
    let save = async |number: &str, holder: &str| {
        let data = json!({"key": "site", "on_delivery": true, "card": true,
            "card_number": number, "card_holder": holder, "after_note": ""});
        st.s.run(
            "shop_settings.update",
            json!({"id": st.settings, "data": data, "version": 1}),
        )
        .await
    };
    // Sixteen digits whose check digit does not hold.
    let refused = codes(save("1234 5678 1234 5678", "نمونه").await.unwrap_err());
    assert_eq!(
        refused,
        [("/data/card_number".into(), "card.number".into())]
    );
    let refused = codes(save("6037 9975 9999 9993", "  ").await.unwrap_err());
    assert_eq!(
        refused,
        [("/data/card_holder".into(), "card.holder".into())]
    );
    // Persian digits are read as the same number.
    save("۶۰۳۷۹۹۷۵۹۹۹۹۹۹۹۳", "نمونه").await.unwrap();
}

#[tokio::test]
async fn the_tracking_code_goes_with_sending_and_is_taken_back_with_it() {
    let st = store().await;
    let (id, _) = accepted(&st).await;
    let to = |state: &str, code: &str| json!({"id": id, "state": state, "tracking_code": code});
    let early = act(&st, "shop_order.set_state", to("packed", "123")).await;
    assert!(early.is_err(), "{early:?}");
    act(
        &st,
        "shop_order.set_state",
        json!({"id": id, "state": "packed"}),
    )
    .await
    .unwrap();
    // As every order before this field: none is stored.
    assert_eq!(data(&st, &id).await.get("tracking_code"), None);
    let long = "1".repeat(41);
    assert!(
        act(&st, "shop_order.set_state", to("sent", &long))
            .await
            .is_err()
    );
    act(&st, "shop_order.set_state", to("sent", " 21130-4455 "))
        .await
        .unwrap();
    assert_eq!(data(&st, &id).await["tracking_code"], "21130-4455");
    let back = json!({"id": id, "step": "state", "reason": "نرفت"});
    act(&st, "shop_order.step_back", back).await.unwrap();
    assert_eq!(data(&st, &id).await.get("tracking_code"), None);
}

#[tokio::test]
async fn waiting_orders_are_counted_without_naming_any() {
    let st = store().await;
    let agent: Actor = st.s.agent();
    let count = async || {
        st.s.run_as(&agent, "shop_order.waiting", json!({}))
            .await
            .unwrap()
    };
    assert_eq!(
        count().await,
        json!({"new": 0, "payment_claimed": 0, "oldest_hours": 0})
    );
    let (first, token) = placed(&st).await;
    let (second, _) = placed(&st).await;
    let (gone, _) = placed(&st).await;
    act(&st, "shop_order.cancel", json!({"id": gone, "reason": "x"}))
        .await
        .unwrap();
    act(
        &st,
        "shop_order.set_state",
        json!({"id": first, "state": "confirmed"}),
    )
    .await
    .unwrap();
    let visitor = st.s.visitor();
    st.s.run_as(
        &visitor,
        "shop_payment_claim.intake",
        json!({"data": {"page": format!("orders/{token}"), "digits": "1234"}}),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE shop_shop_order SET created_at = ? WHERE id = ?")
        .bind("2026-01-01T00:00:00.000Z")
        .bind(&second)
        .execute(st.s.pool())
        .await
        .unwrap();
    let logged = async || -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
            .fetch_one(st.s.pool())
            .await
            .unwrap()
    };
    let before = logged().await;
    // Counting while another transaction holds the write lock, and writing
    // nothing: the menu asks again and again.
    let mut held = st.s.pool().begin_with("BEGIN IMMEDIATE").await.unwrap();
    sqlx::query("DELETE FROM shop_claim_noted")
        .execute(&mut *held)
        .await
        .unwrap();
    let out = count().await;
    held.rollback().await.unwrap();
    assert_eq!(logged().await, before);
    // Exactly these three keys, all whole numbers.
    let keys: Vec<&String> = out.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["new", "oldest_hours", "payment_claimed"]);
    assert_eq!(out["new"], 1);
    assert_eq!(out["payment_claimed"], 1);
    assert!(out["oldest_hours"].as_i64().unwrap() > 24, "{out}");
    let text = out.to_string();
    for value in BUYER.iter().copied().chain([first.as_str(), &second]) {
        assert!(!text.contains(value), "{value}");
    }
    assert!(
        st.s.run_as(&visitor, "shop_order.waiting", json!({}))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_claim_never_keeps_a_card_number() {
    let st = store().await;
    let (_, token) = accepted(&st).await;
    let page = format!("orders/{token}");
    for typed in [
        "6037997599999993",
        "6037 9975 9999 9993",
        "6037-9975-9999-9993",
        "۶۰۳۷۹۹۱۲۳۴۵۶۷۸۹۰",
        "۶۰۳۷ ۹۹۱۲ ۳۴۵۶ ۷۸۹۰",
        "١٢٣٤-٥٦٧٨-٩٠١٢-٣",
    ] {
        let err = claim(&st, &page, typed).await.unwrap_err();
        assert_eq!(
            codes(err),
            [("/data/digits".to_owned(), "digits".to_owned())]
        );
    }
    assert!(st.s.list("shop_payment_claim").await.is_empty());
    for (typed, kept) in [("۱۲ ۳۴", "1234"), ("123-456 789012", "123456789012")] {
        claim(&st, &page, typed).await.unwrap();
        let claims = st.s.list("shop_payment_claim").await;
        assert!(
            claims.iter().any(|c| c["data"]["digits"] == kept),
            "{typed}"
        );
    }
    // Nor by editing a claim afterwards.
    let row = st.s.list("shop_payment_claim").await.remove(0);
    let mut data = row["data"].clone();
    data["digits"] = json!("6037997599999993");
    let out =
        st.s.run(
            "shop_payment_claim.update",
            json!({"id": row["id"], "data": data, "version": row["version"]}),
        )
        .await;
    assert!(out.is_err(), "{out:?}");
}

#[tokio::test]
async fn a_total_that_is_no_longer_true_is_not_taken() {
    let st = store().await;
    let shown = |total: i64| format!("other=1;{}={total};", st.courier);
    let send = async |total: i64| {
        let token = token();
        let mut form = order(&st, &token);
        form["quoted"] = json!(shown(total));
        intake(&st, form).await
    };
    for total in [9_599_999, 960_000, 0] {
        assert_eq!(
            codes(send(total).await.unwrap_err()),
            [("/data/quoted".to_owned(), "price".to_owned())]
        );
    }
    // A form that says no total is not one the store showed.
    let visitor = st.s.visitor();
    let by_hand = json!({"data": order(&st, &token())});
    let out = st.s.run_as(&visitor, "shop_order.intake", by_hand).await;
    assert_eq!(
        codes(out.unwrap_err()),
        [("/data/quoted".to_owned(), "price".to_owned())]
    );
    assert_eq!(orders(&st).await, 0);
    let id = send(9_600_000).await.unwrap();
    let row = data(&st, &id).await;
    // A refused send takes no order number.
    assert_eq!(row["number"], 1001);
    assert_eq!(row["quoted"], "");
}

#[tokio::test]
async fn a_claim_tells_the_owner_the_order_number_and_nothing_else() {
    let st = store().await;
    st.s.link_owner_chat("chat-1").await;
    let (_, token) = accepted(&st).await;
    let page = format!("orders/{token}");
    claim(&st, &page, "4321").await.unwrap();
    // A repeat of the same words tells nothing new.
    assert!(claim(&st, &page, "4321").await.is_err());
    let out = st.s.outbox().await;
    assert_eq!(out.len(), 2, "the order and the claim");
    let text = &out[1].2;
    assert_eq!(text, "سفارش ۱۰۰۱: خریدار می‌گوید پول را واریز کرده است");
    for value in BUYER
        .iter()
        .copied()
        .chain(["4321", "۴۳۲۱", token.as_str()])
    {
        assert!(!text.contains(value), "{value}");
    }
}

#[tokio::test]
async fn cancelling_keeps_a_payment_to_check_or_return_on_the_count() {
    let st = store().await;
    let count = async || st.s.run("shop_order.waiting", json!({})).await.unwrap();
    let (claimed, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "1234")
        .await
        .unwrap();
    let (paid, _) = placed(&st).await;
    act(&st, "shop_order.confirm_payment", json!({"id": paid}))
        .await
        .unwrap();
    let (unpaid, _) = placed(&st).await;
    for id in [&claimed, &paid, &unpaid] {
        act(&st, "shop_order.cancel", json!({"id": id, "reason": "x"}))
            .await
            .unwrap();
    }
    sqlx::query("UPDATE shop_shop_order SET created_at = ? WHERE id = ?")
        .bind("2026-01-01T00:00:00.000Z")
        .bind(&paid)
        .execute(st.s.pool())
        .await
        .unwrap();
    let out = count().await;
    assert_eq!(out["new"], 0);
    assert_eq!(out["payment_claimed"], 2, "the claim and the money taken");
    assert!(out["oldest_hours"].as_i64().unwrap() > 24, "{out}");
}

#[tokio::test]
async fn a_cancelled_orders_money_is_closed_by_a_person() {
    let st = store().await;
    let today: String = sqlx::query_scalar("SELECT date('now')")
        .fetch_one(st.s.pool())
        .await
        .unwrap();
    let close = async |id: &str, outcome: &str, day: Option<&str>| {
        act(
            &st,
            "shop_order.close_money",
            json!({"id": id, "outcome": outcome, "day": day}),
        )
        .await
    };
    let waiting = async || {
        st.s.run("shop_order.waiting", json!({})).await.unwrap()["payment_claimed"].clone()
    };
    let claimed = async || {
        let (id, token) = accepted(&st).await;
        claim(&st, &format!("orders/{token}"), "1234")
            .await
            .unwrap();
        id
    };
    let cancel = async |id: &str| {
        act(&st, "shop_order.cancel", json!({"id": id, "reason": "x"}))
            .await
            .unwrap();
    };

    // An order still alive is not closed this way.
    let first = claimed().await;
    assert!(close(&first, "nothing_arrived", None).await.is_err());
    cancel(&first).await;
    // Neither an agent nor a visitor.
    for actor in [st.s.agent(), st.s.visitor()] {
        let out =
            st.s.run_as(
                &actor,
                "shop_order.close_money",
                json!({"id": first, "outcome": "nothing_arrived"}),
            )
            .await;
        assert!(out.is_err(), "{out:?}");
    }
    for day in [None, Some("2000-01-01"), Some("2999-01-01"), Some("امروز")] {
        let err = close(&first, "returned", day).await.unwrap_err();
        assert_eq!(codes(err), [("/day".to_owned(), "day".to_owned())]);
    }
    let second = claimed().await;
    cancel(&second).await;
    assert_eq!(waiting().await, 2);

    let out = close(&first, "returned", Some(&today)).await.unwrap();
    assert_eq!(out["payment_state"], "refunded");
    assert_eq!(data(&st, &first).await["returned_on"], today.as_str());
    let out = close(&second, "nothing_arrived", None).await.unwrap();
    assert_eq!(out["payment_state"], "unpaid");
    assert_eq!(waiting().await, 0);
    for id in [&first, &second] {
        assert!(close(id, "returned", Some(&today)).await.is_err(), "once");
    }

    // Money that arrived can be returned, not declared missing.
    let (paid, _) = placed(&st).await;
    act(&st, "shop_order.confirm_payment", json!({"id": paid}))
        .await
        .unwrap();
    cancel(&paid).await;
    assert!(close(&paid, "nothing_arrived", None).await.is_err());
    close(&paid, "returned", Some(&today)).await.unwrap();

    // The database holds the new moves to cancelled orders.
    let (alive, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "1234")
        .await
        .unwrap();
    for to in ["unpaid", "refunded"] {
        let out = sqlx::query(
            "UPDATE shop_shop_order SET data = json_set(data, '$.payment_state', ?) WHERE id = ?",
        )
        .bind(to)
        .bind(&alive)
        .execute(st.s.pool())
        .await;
        assert!(out.is_err(), "claimed>{to}");
    }
}

#[tokio::test]
async fn an_action_from_an_old_screen_changes_nothing() {
    let st = store().await;
    let (id, token) = accepted(&st).await;
    let version = st.s.get("shop_order", &id).await.unwrap()["version"].clone();
    // The screen showed a new, unpaid order; the buyer then says they paid,
    // which raises no version.
    claim(&st, &format!("orders/{token}"), "1234")
        .await
        .unwrap();
    assert_eq!(
        st.s.get("shop_order", &id).await.unwrap()["version"],
        version
    );
    let before = st.s.get("shop_order", &id).await.unwrap();
    for (command, mut input) in [
        ("shop_order.confirm_payment", json!({"id": id})),
        (
            "shop_order.set_state",
            json!({"id": id, "state": "confirmed"}),
        ),
        ("shop_order.cancel", json!({"id": id, "reason": "x"})),
        (
            "shop_order.close_money",
            json!({"id": id, "outcome": "nothing_arrived"}),
        ),
    ] {
        // Nothing to show is refused too: an action says what it saw.
        assert!(st.s.run(command, input.clone()).await.is_err(), "{command}");
        for (state, payment) in [("confirmed", "unpaid"), ("new", "claimed")] {
            input["seen_state"] = json!(state);
            input["seen_payment"] = json!(payment);
            let err = st.s.run(command, input.clone()).await.unwrap_err();
            assert_eq!(
                codes(err),
                [("/seen_state".to_owned(), "stale".to_owned())],
                "{command}"
            );
        }
    }
    assert_eq!(st.s.get("shop_order", &id).await.unwrap(), before);
}

async fn back(store: &Store, id: &str, step: &str, reason: &str) -> Result<Value, CommandError> {
    let input = json!({"id": id, "step": step, "reason": reason});
    act(store, "shop_order.step_back", input).await
}

#[tokio::test]
async fn each_step_goes_back_one_with_its_reason() {
    let st = store().await;
    let (id, token) = placed(&st).await;
    for step in ["state", "payment"] {
        assert!(
            back(&st, &id, step, "x").await.is_err(),
            "{step} from the start"
        );
    }
    act(&st, "shop_order.confirm_payment", json!({"id": id}))
        .await
        .unwrap();
    assert!(back(&st, &id, "payment", "  ").await.is_err(), "a reason");
    let out = back(&st, &id, "payment", "اشتباه زدم").await.unwrap();
    assert_eq!(out["payment_state"], "unpaid");
    // With a claim on it, the money goes back to being claimed.
    let confirm = json!({"id": id, "state": "confirmed"});
    act(&st, "shop_order.set_state", confirm).await.unwrap();
    claim(&st, &format!("orders/{token}"), "4321")
        .await
        .unwrap();
    act(&st, "shop_order.confirm_payment", json!({"id": id}))
        .await
        .unwrap();
    let out = back(&st, &id, "payment", "نرسیده بود").await.unwrap();
    assert_eq!(out["payment_state"], "claimed");

    let go = |state: &'static str| json!({"id": id, "state": state});
    for state in ["packed", "sent", "delivered"] {
        act(&st, "shop_order.set_state", go(state)).await.unwrap();
    }
    for to in ["sent", "packed", "confirmed", "new"] {
        let out = back(&st, &id, "state", "زود زدم").await.unwrap();
        assert_eq!(out["state"], to);
        assert_eq!(out["payment_state"], "claimed", "the money is not touched");
    }
    assert!(back(&st, &id, "state", "x").await.is_err());
    let row = data(&st, &id).await;
    let backs = row["backs"].as_array().unwrap();
    assert_eq!(backs.len(), 6);
    assert_eq!(backs[0]["reason"], "اشتباه زدم");
    assert_eq!(row["returned_on"], "");
    let version = st.s.get("shop_order", &id).await.unwrap()["version"].clone();
    assert_eq!(backs[5]["version"], version, "told apart in the history");

    // Handed over without being sent: back to packed.
    let (second, _) = placed(&st).await;
    for state in ["confirmed", "packed", "delivered"] {
        let input = json!({"id": second, "state": state});
        act(&st, "shop_order.set_state", input).await.unwrap();
    }
    let out = back(&st, &second, "state", "x").await.unwrap();
    assert_eq!(out["state"], "packed");

    // A cancelled order keeps its state; a wrong confirmation on it is undone.
    let (third, _) = placed(&st).await;
    act(&st, "shop_order.confirm_payment", json!({"id": third}))
        .await
        .unwrap();
    act(
        &st,
        "shop_order.cancel",
        json!({"id": third, "reason": "x"}),
    )
    .await
    .unwrap();
    assert!(back(&st, &third, "state", "x").await.is_err());
    let out = back(&st, &third, "payment", "x").await.unwrap();
    assert_eq!(out["payment_state"], "unpaid");
    assert_eq!(out["state"], "cancelled");

    // What the screen showed, and people only.
    let stale = json!({"id": second, "step": "state", "reason": "x",
        "seen_state": "delivered", "seen_payment": "unpaid"});
    let out = st.s.run("shop_order.step_back", stale.clone()).await;
    assert!(codes(out.unwrap_err()).contains(&("/seen_state".into(), "stale".into())));
    let out =
        st.s.run_as(&st.s.agent(), "shop_order.step_back", stale)
            .await;
    assert!(
        matches!(out, Err(CommandError::Forbidden { .. })),
        "{out:?}"
    );
}

#[tokio::test]
async fn an_order_whose_money_is_still_open_is_never_blanked() {
    let st = store().await;
    let (taken, _) = placed(&st).await;
    act(&st, "shop_order.confirm_payment", json!({"id": taken}))
        .await
        .unwrap();
    // The other's buyer says they paid, and nobody has looked yet.
    let (said, token) = accepted(&st).await;
    claim(&st, &format!("orders/{token}"), "4321")
        .await
        .unwrap();
    let ids = [taken, said];
    for id in &ids {
        let cancel = json!({"id": id, "reason": "x"});
        act(&st, "shop_order.cancel", cancel).await.unwrap();
    }
    set_period(&st, 90).await;
    let owner = st.s.owner().clone();
    let run = async |input: Value| {
        st.s.run_at(
            &owner,
            "shop_order.retention",
            input,
            days_from_now(400).into(),
        )
        .await
        .unwrap()["blanked"]
            .as_u64()
            .unwrap()
    };
    assert_eq!(run(json!({})).await, 0, "the daily job");
    assert_eq!(
        run(json!({"older_than_days": 30})).await,
        0,
        "a person's run"
    );
    for id in &ids {
        assert_eq!(data(&st, id).await["mobile"], "09121234567");
    }
    // Once the money is closed, they age like any other.
    let today: String = sqlx::query_scalar("SELECT date('now')")
        .fetch_one(st.s.pool())
        .await
        .unwrap();
    let back = json!({"id": ids[0], "outcome": "returned", "day": today});
    act(&st, "shop_order.close_money", back).await.unwrap();
    let none = json!({"id": ids[1], "outcome": "nothing_arrived"});
    act(&st, "shop_order.close_money", none).await.unwrap();
    assert_eq!(run(json!({})).await, 2);
}

#[tokio::test]
async fn a_card_payment_is_claimed_only_once_the_order_is_confirmed() {
    let st = store().await;
    let (id, token) = placed(&st).await;
    let page = format!("orders/{token}");
    assert!(
        claim(&st, &page, "4321").await.is_err(),
        "not confirmed yet"
    );
    assert_eq!(data(&st, &id).await["payment_state"], "unpaid");
    assert!(st.s.list("shop_payment_claim").await.is_empty());
    let confirm = json!({"id": id, "state": "confirmed"});
    act(&st, "shop_order.set_state", confirm).await.unwrap();
    claim(&st, &page, "4321").await.unwrap();
}

/// The site's currency, as a start on a new database would have stored it.
async fn site_in(st: &Store, code: &str) {
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', ?, 1)"#)
        .bind(format!("{{\"code\":\"{code}\"}}"))
        .execute(st.s.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn an_order_of_a_rial_site_carries_no_currency_field() {
    let st = store().await;
    let (id, _) = placed(&st).await;
    assert!(data(&st, &id).await.get("currency").is_none());
}

#[tokio::test]
async fn an_order_carries_the_currency_it_was_placed_in_and_a_buyer_cannot_set_it() {
    let st = store().await;
    site_in(&st, "EUR").await;
    let (id, _) = placed(&st).await;
    assert_eq!(data(&st, &id).await["currency"], "EUR");
    // A buyer's own value is dropped at the public door (`currency` is not an
    // intake field) and the site's is written: never the buyer's.
    let mut posted = order(&st, &token());
    posted["currency"] = json!("IRR");
    let id2 = intake(&st, posted).await.unwrap();
    assert_eq!(data(&st, &id2).await["currency"], "EUR");
}

/// What `karb` writes at start for a config with `country = "PT"`.
async fn in_portugal(store: &Store) {
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('country', '{"code":"PT","sms":false}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(store.s.pool())
    .await
    .unwrap();
}

/// Invented details. No province: a Portuguese address is a street, a place
/// and a postcode.
fn portuguese_order(store: &Store, token: &str) -> Value {
    json!({"items": "case:2", "delivery": store.courier, "payment_method": "card",
        "name": "Ana Exemplo", "mobile": "912 345 678", "city": "Lisboa",
        "address": "Rua do Exemplo 7", "postal_code": "1000-001",
        "agree": "1", "token": token, "key": token})
}

#[tokio::test]
async fn a_buyer_in_portugal_places_an_order() {
    let st = store().await;
    in_portugal(&st).await;
    let id = intake(&st, portuguese_order(&st, &token())).await.unwrap();
    let row = data(&st, &id).await;
    assert_eq!(row["mobile"], "+351912345678");
    assert_eq!(row["postal_code"], "1000-001");
    assert_eq!(row["province"], "");
    // The only currency open today is the rial, so a Portuguese site's order
    // counts rials too: no `currency` on the row, and no euro anywhere.
    assert_eq!(row["total_rial"], 5_600_000);
    assert_eq!(row["currency"].as_str().unwrap_or(""), "");

    // A postcode without its hyphen is the same one.
    let mut form = portuguese_order(&st, &token());
    form["postal_code"] = json!("1000001");
    let id = intake(&st, form).await.unwrap();
    assert_eq!(data(&st, &id).await["postal_code"], "1000-001");
}

#[tokio::test]
async fn portugal_refuses_what_is_not_an_address_or_a_mobile_there() {
    let st = store().await;
    in_portugal(&st).await;
    for (field, value, code) in [
        ("mobile", "212345", "phone"),
        ("postal_code", "7134567890", "postal_code"),
        ("province", "فارس", "province"),
    ] {
        let mut form = portuguese_order(&st, &token());
        form[field] = json!(value);
        let refused = codes(intake(&st, form).await.unwrap_err());
        assert_eq!(refused, [(format!("/data/{field}"), code.to_owned())]);
    }
    assert_eq!(orders(&st).await, 0);
}
