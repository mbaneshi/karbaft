//! The AI gate (ADR 0052): one door for a model call. It decides by the
//! site's `ai` setting, redacts, holds the wallet, calls, captures and writes
//! one `ai_invocation` row.

use async_trait::async_trait;
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::telemetry::{
    self, ErrorCategory, InvStatus, Invocation, InvocationFilter,
};
use karb_core::capability::{
    AiCall, AiGate, AiGateError, AiMode, AiProvider, AiRequest, AiResponse, AiSender, AiSettings,
    AiUsage, CapabilityError, FakeAi, Message, PICTURE_UNIT, Picture, Redactor, ToolCall, ToolSpec,
};
use karb_core::command::Command;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::settings::commands::{UpdateSettings, UpdateSettingsInput};
use karb_core::settings::{Registry, SettingsStore};
use karb_core::wallet::{self, PriceList, UnitPrice, WalletCtx, WalletError};
use serde_json::json;
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    settings: Arc<SettingsStore>,
    gate: AiGate,
    fake: Arc<FakeAi>,
    /// The assistant acting for the owner `u1`.
    agent: Ctx,
}

fn owner() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<AiSettings>();
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        Bus::new(),
    ));
    let fake = Arc::new(FakeAi::default());
    let gate = AiGate::new(
        pool.clone(),
        settings.clone(),
        AiSender::new(vec![fake.clone()]),
    );
    T {
        _dir: dir,
        pool,
        settings,
        gate,
        fake,
        agent: Ctx::system(Actor::agent_for(&owner())),
    }
}

async fn fund(t: &T, rial: i64) {
    let ctx = Ctx::system(Actor::system());
    wallet::topup(&WalletCtx::new(&t.pool, &ctx), rial, "seed")
        .await
        .unwrap();
}

async fn set_mode(t: &T, mode: &str) {
    save_ai(t, json!({"mode": mode})).await;
}

async fn save_ai(t: &T, value: serde_json::Value) {
    UpdateSettings::new((*t.settings).clone())
        .execute(
            &Ctx::system(owner()),
            UpdateSettingsInput {
                group: "ai".into(),
                value,
                version: 0,
            },
        )
        .await
        .unwrap();
}

fn a_call(turn_ref: &str, call_index: i64, text: &str) -> AiCall {
    AiCall {
        request: AiRequest {
            messages: vec![Message::user(text)],
            ..Default::default()
        },
        turn_ref: turn_ref.into(),
        call_index,
        conversation_id: "c1".into(),
        owner: "u1".into(),
    }
}

fn priced(s: &str, cost_rial: i64) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: s.into(),
        tool_calls: vec![],
        usage: Some(AiUsage {
            prompt_tokens: 800,
            completion_tokens: 200,
            cost_rial: Some(cost_rial),
            model: "gpt-4o-mini".into(),
            ..Default::default()
        }),
    })
}

async fn rows(t: &T) -> Vec<Invocation> {
    let mut rows = telemetry::list(&t.pool, &InvocationFilter::default())
        .await
        .unwrap();
    rows.sort_by_key(|r| r.inv.call_index);
    rows.into_iter().map(|r| r.inv).collect()
}

/// `(ref, state)` of every hold, oldest first.
async fn holds(t: &T) -> Vec<(String, String)> {
    sqlx::query_as("SELECT ref, state FROM wallet_hold ORDER BY id")
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

fn seen(f: &FakeAi) -> usize {
    f.seen.lock().unwrap().len()
}

/// A model on the site's own machines.
struct Local(FakeAi);

#[async_trait]
impl AiProvider for Local {
    fn id(&self) -> &str {
        "local"
    }
    fn is_local(&self) -> bool {
        true
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        self.0.complete(req).await
    }
}

#[tokio::test]
async fn a_call_holds_captures_and_writes_one_row() {
    let t = setup().await;
    fund(&t, 100_000).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .push_back(priced("سلام", 3_000));

    let resp = t
        .gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await
        .unwrap();
    assert_eq!(resp.content, "سلام");

    assert_eq!(
        holds(&t).await,
        [("ai:t1:0".to_owned(), "captured".to_owned())]
    );
    let s = wallet::status(&t.pool).await.unwrap();
    assert_eq!((s.balance_rial, s.held_rial), (97_000, 0));
    let rows = rows(&t).await;
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    assert_eq!((r.turn_ref.as_str(), r.call_index), ("t1", 0));
    assert_eq!(r.conversation_id, "c1");
    assert_eq!(
        (r.actor_sub.as_str(), r.agent_sub.as_str()),
        ("u1", "agent:u1")
    );
    assert_eq!(r.status, InvStatus::Ok);
    assert_eq!(r.provider.as_deref(), Some("fake"));
    assert_eq!(r.prompt_tokens, Some(800));
    assert_eq!(r.customer_charge_rial, 3_000);
    assert!(r.latency_ms.is_some());
    // The ledger and the telemetry agree: no capture is left without a row.
    assert!(
        telemetry::captures_without_invocation(&t.pool)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn an_existing_site_is_online() {
    let t = setup().await;
    let saved: AiSettings = t.settings.get_typed().await.unwrap();
    assert_eq!(saved.mode, AiMode::Online);
    t.gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await
        .unwrap();
    assert_eq!(seen(&t.fake), 1);
}

#[tokio::test]
async fn a_site_switched_off_makes_no_call() {
    let t = setup().await;
    fund(&t, 100_000).await;
    set_mode(&t, "off").await;

    assert!(matches!(t.gate.check().await, Err(AiGateError::Off)));
    let r = t
        .gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await;
    assert!(matches!(r, Err(AiGateError::Off)), "{r:?}");
    assert_eq!(seen(&t.fake), 0);
    assert!(holds(&t).await.is_empty());
    assert!(rows(&t).await.is_empty());
}

#[tokio::test]
async fn local_only_asks_only_a_local_model() {
    let mut t = setup().await;
    set_mode(&t, "local_only").await;

    // No local model: nothing is asked, nothing is held.
    assert!(matches!(
        t.gate.check().await,
        Err(AiGateError::NoLocalModel)
    ));
    let r = t
        .gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await;
    assert!(matches!(r, Err(AiGateError::NoLocalModel)), "{r:?}");
    assert!(holds(&t).await.is_empty() && rows(&t).await.is_empty());

    // With one: it answers, and the online provider ahead of it sees nothing.
    let local = Arc::new(Local(FakeAi::default()));
    t.gate = t
        .gate
        .over(AiSender::new(vec![t.fake.clone(), local.clone()]));
    t.gate.check().await.unwrap();
    t.gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await
        .unwrap();
    assert_eq!((seen(&t.fake), seen(&local.0)), (0, 1));

    // Online again: the first provider in order answers.
    UpdateSettings::new((*t.settings).clone())
        .execute(
            &Ctx::system(owner()),
            UpdateSettingsInput {
                group: "ai".into(),
                value: json!({"mode": "online"}),
                version: 1,
            },
        )
        .await
        .unwrap();
    t.gate
        .call(&t.agent, a_call("t1", 1, "سلام"), &mut Redactor::default())
        .await
        .unwrap();
    assert_eq!((seen(&t.fake), seen(&local.0)), (1, 1));
}

#[tokio::test]
async fn a_failed_call_releases_the_hold_and_writes_an_error_row() {
    let t = setup().await;
    fund(&t, 100_000).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .push_back(Err(CapabilityError::Unavailable("down".into())));

    let r = t
        .gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await;
    assert!(
        matches!(
            r,
            Err(AiGateError::Provider(CapabilityError::Unavailable(_)))
        ),
        "{r:?}"
    );
    assert_eq!(
        holds(&t).await,
        [("ai:t1:0".to_owned(), "released".to_owned())]
    );
    let s = wallet::status(&t.pool).await.unwrap();
    assert_eq!((s.balance_rial, s.held_rial), (100_000, 0));
    let rows = rows(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, InvStatus::Error);
    assert_eq!(rows[0].error_category, Some(ErrorCategory::Unavailable));
    assert_eq!(rows[0].customer_charge_rial, 0);
}

#[tokio::test]
async fn a_wallet_that_cannot_cover_the_call_stops_it_and_writes_a_row() {
    let t = setup().await;
    fund(&t, 10).await;

    let r = t
        .gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await;
    assert!(
        matches!(
            r,
            Err(AiGateError::Wallet(WalletError::InsufficientFunds { .. }))
        ),
        "{r:?}"
    );
    assert_eq!(seen(&t.fake), 0);
    assert!(holds(&t).await.is_empty());
    let rows = rows(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].error_category,
        Some(ErrorCategory::InsufficientFunds)
    );
}

/// A provider that voids its own hold mid-call, so the capture that follows
/// fails after the model call really happened.
struct VoidsHold(sqlx::SqlitePool);

#[async_trait]
impl AiProvider for VoidsHold {
    fn id(&self) -> &str {
        "voids"
    }
    async fn complete(&self, _: &AiRequest) -> Result<AiResponse, CapabilityError> {
        sqlx::query("UPDATE wallet_hold SET state = 'released' WHERE ref LIKE 'ai:%'")
            .execute(&self.0)
            .await
            .map_err(|e| CapabilityError::Other(e.into()))?;
        priced("پاسخ", 1_000)
    }
}

#[tokio::test]
async fn an_answer_the_wallet_did_not_charge_comes_back_with_the_error() {
    let t = setup().await;
    fund(&t, 100_000).await;
    let gate = t
        .gate
        .over(AiSender::new(vec![Arc::new(VoidsHold(t.pool.clone()))]));

    let r = gate
        .call(&t.agent, a_call("t1", 0, "سلام"), &mut Redactor::default())
        .await;
    // The caller decides whether an answer that was not charged is used.
    let Err(AiGateError::NotCaptured { response, .. }) = r else {
        panic!("{r:?}");
    };
    assert_eq!(response.content, "پاسخ");
    let rows = rows(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, InvStatus::Error);
    assert_eq!(rows[0].error_category, Some(ErrorCategory::Other));
    assert_eq!(rows[0].provider.as_deref(), Some("voids"));
    assert_eq!(rows[0].customer_charge_rial, 0);
}

#[tokio::test]
async fn personal_data_is_replaced_on_the_way_out_and_put_back() {
    let t = setup().await;
    t.fake.script.lock().unwrap().push_back(Ok(AiResponse {
        content: "به [PHONE_1] زنگ می‌زنم.".into(),
        tool_calls: vec![],
        usage: None,
    }));
    let resp = t
        .gate
        .call(
            &t.agent,
            a_call("t1", 0, "زنگ بزن به 09123456789"),
            &mut Redactor::default(),
        )
        .await
        .unwrap();
    let sent = t.fake.seen.lock().unwrap()[0].messages[0].content.clone();
    assert_eq!(sent, "زنگ بزن به [PHONE_1]");
    assert_eq!(resp.content, "به 09123456789 زنگ می‌زنم.");
    // The row holds numbers and names, never the text.
    let row = serde_json::to_string(&rows(&t).await).unwrap();
    assert!(!row.contains("0912") && !row.contains("زنگ"), "{row}");
}

#[tokio::test]
async fn the_row_names_only_the_tools_the_call_offered() {
    let t = setup().await;
    let tool = |id: &str, name: &str| ToolCall {
        id: id.into(),
        name: name.into(),
        arguments: "{}".into(),
    };
    t.fake.script.lock().unwrap().push_back(Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![tool("a", "read__pages"), tool("b", "09123456789")],
        usage: None,
    }));
    let mut call = a_call("t1", 0, "سلام");
    call.request.tools = vec![ToolSpec {
        name: "read__pages".into(),
        description: String::new(),
        parameters: json!({"type": "object"}),
    }];
    t.gate
        .call(&t.agent, call, &mut Redactor::default())
        .await
        .unwrap();
    assert_eq!(
        rows(&t).await[0].tool_call_names,
        ["read__pages", "unknown"]
    );
}

#[tokio::test]
async fn the_next_index_is_past_every_hold_and_row_of_the_turn() {
    let t = setup().await;
    fund(&t, 100_000).await;
    assert_eq!(t.gate.next_index("t1").await.unwrap(), 0);
    for n in 0..2 {
        t.gate
            .call(&t.agent, a_call("t1", n, "سلام"), &mut Redactor::default())
            .await
            .unwrap();
    }
    assert_eq!(t.gate.next_index("t1").await.unwrap(), 2);
    // Another turn whose name starts the same way is counted apart.
    assert_eq!(t.gate.next_index("t1:x").await.unwrap(), 0);
    assert_eq!(t.gate.next_index("t").await.unwrap(), 0);
    // A hold with no row (a lost row) still counts: a ref is never reused.
    wallet::hold(&WalletCtx::new(&t.pool, &t.agent), "ai", "ai:t1:7", 1)
        .await
        .unwrap();
    assert_eq!(t.gate.next_index("t1").await.unwrap(), 8);
}

#[tokio::test]
async fn release_open_frees_what_a_crashed_attempt_held() {
    let t = setup().await;
    fund(&t, 100_000).await;
    let w = WalletCtx::new(&t.pool, &t.agent);
    wallet::hold(&w, "ai", "ai:t1:0", 60_000).await.unwrap();
    wallet::hold(&w, "ai", "ai:t2:0", 10_000).await.unwrap();

    t.gate.release_open(&t.agent, "t1").await.unwrap();
    assert_eq!(
        holds(&t).await,
        [
            ("ai:t1:0".to_owned(), "released".to_owned()),
            ("ai:t2:0".to_owned(), "open".to_owned()),
        ]
    );
    assert_eq!(wallet::status(&t.pool).await.unwrap().held_rial, 10_000);
}

fn picture_call(turn_ref: &str) -> AiCall {
    let mut call = a_call(turn_ref, 0, "شماره 09121234567 در این تصویر است؟");
    call.request.messages[0].pictures.push(Picture {
        file: "f1".into(),
        content_type: "image/jpeg".into(),
        bytes: b"jpeg".to_vec(),
    });
    call
}

#[tokio::test]
async fn a_picture_is_refused_until_the_site_switches_it_on() {
    let t = setup().await;
    fund(&t, 100_000).await;
    assert!(matches!(
        t.gate.check_pictures().await,
        Err(AiGateError::PicturesOff)
    ));
    let r = t
        .gate
        .call(&t.agent, picture_call("t1"), &mut Redactor::default())
        .await;
    assert!(matches!(r, Err(AiGateError::PicturesOff)), "{r:?}");
    assert_eq!(seen(&t.fake), 0);
    assert!(holds(&t).await.is_empty());
}

#[tokio::test]
async fn a_picture_is_refused_when_ai_is_off_or_local_only() {
    for (mode, want_off) in [("off", true), ("local_only", false)] {
        let t = setup().await;
        fund(&t, 100_000).await;
        save_ai(&t, json!({"mode": mode, "pictures": true})).await;
        let r = t
            .gate
            .call(&t.agent, picture_call("t1"), &mut Redactor::default())
            .await;
        match r {
            Err(AiGateError::Off) => assert!(want_off),
            Err(AiGateError::PicturesLocalOnly) => assert!(!want_off),
            other => panic!("{mode}: {other:?}"),
        }
        assert_eq!(seen(&t.fake), 0);
        assert!(holds(&t).await.is_empty());
    }
}

/// A gate whose operator charges `rial` for each picture.
async fn priced_pictures(t: &T, rial: i64) -> AiGate {
    save_ai(t, json!({"mode": "online", "pictures": true})).await;
    t.gate.clone().with_config_prices(Some(PriceList {
        units: vec![UnitPrice {
            capability: "ai".into(),
            unit: PICTURE_UNIT.into(),
            rial_per_unit: rial,
        }],
        ..Default::default()
    }))
}

#[tokio::test]
async fn a_picture_is_priced_counted_and_the_text_still_redacted() {
    let t = setup().await;
    fund(&t, 100_000).await;
    let gate = priced_pictures(&t, 2_000).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .push_back(priced("بله", 3_000));
    gate.call(&t.agent, picture_call("t1"), &mut Redactor::default())
        .await
        .unwrap();
    let rows = rows(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].images, 1);
    assert_eq!(rows[0].customer_charge_rial, 5_000);
    let sent = t.fake.seen.lock().unwrap();
    assert!(!sent[0].messages[0].content.contains("09121234567"));
    assert_eq!(sent[0].messages[0].pictures[0].bytes, b"jpeg");
}

#[tokio::test]
async fn nothing_is_called_when_the_wallet_cannot_hold_the_picture() {
    let t = setup().await;
    // Enough for the call's own hold, not for the picture with it.
    fund(&t, 100_000).await;
    let gate = priced_pictures(&t, 200_000).await;
    let r = gate
        .call(&t.agent, picture_call("t1"), &mut Redactor::default())
        .await;
    assert!(
        matches!(
            r,
            Err(AiGateError::Wallet(WalletError::InsufficientFunds { .. }))
        ),
        "{r:?}"
    );
    assert_eq!(seen(&t.fake), 0);
}

#[test]
fn a_stored_message_keeps_the_file_id_and_never_the_bytes() {
    let message = picture_call("t1").request.messages.remove(0);
    let stored = serde_json::to_value(&message).unwrap();
    assert_eq!(stored["pictures"], json!([{"file": "f1"}]));
    assert!(!format!("{message:?}").contains("106, 112"));
}
