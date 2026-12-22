use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_engine::approval::{ApprovalError, ApprovalStore, register_approval_commands};
use karb_engine::identity::{role_actor, tool_permissions};
use karb_engine::policy::{GateDecision, RiskTier, check_against_registry, gate};
use karb_engine::schema;
use karb_engine::{
    AgentDef, ApprovalLookup, ApprovalStatus, Budgets, ConfigError, EngineConfig, Nodes,
    PolicyFile, Provenance, Routing, RunId,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn agent(role: &str, tools: &[&str]) -> AgentDef {
    AgentDef {
        role: role.into(),
        model_class: "m".into(),
        skills: vec![],
        tools: tools.iter().map(|s| s.to_string()).collect(),
        max_turns: 30,
        per_run_usd: 0.3,
        node: "n".into(),
        reads_untrusted: false,
        reads_sensitive: false,
    }
}

fn cfg() -> EngineConfig {
    let tiers = [
        ("read_page", RiskTier::R0),
        ("draft_reply", RiskTier::R2),
        ("send_email", RiskTier::R3),
        ("wire_money", RiskTier::R4),
        ("unrelated", RiskTier::R1),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    EngineConfig {
        agents: [(
            "writer".to_string(),
            agent(
                "writer",
                &["read_page", "draft_reply", "send_email", "wire_money"],
            ),
        )]
        .into(),
        routing: Routing {
            classes: BTreeMap::new(),
        },
        budgets: Budgets::default(),
        policy: PolicyFile {
            tiers,
            outbound_tools: BTreeSet::new(),
            internal_writes: BTreeSet::new(),
        },
        nodes: Nodes {
            this_node: "n".into(),
            roles: BTreeMap::new(),
        },
        workflows: BTreeMap::new(),
        prompts: BTreeMap::new(),
    }
}

#[test]
fn r3_tool_needs_approval() {
    assert_eq!(
        gate(&cfg(), "writer", "send_email", Some(Autonomy::Auto)),
        GateDecision::NeedsApproval
    );
    assert_eq!(
        gate(&cfg(), "writer", "read_page", Some(Autonomy::Auto)),
        GateDecision::Run
    );
    assert_eq!(
        gate(&cfg(), "writer", "draft_reply", Some(Autonomy::Auto)),
        GateDecision::Run
    );
}

#[test]
fn r4_tool_denied_for_agent() {
    assert!(matches!(
        gate(&cfg(), "writer", "wire_money", Some(Autonomy::Auto)),
        GateDecision::Deny { .. }
    ));
}

#[test]
fn tool_outside_role_allow_list_denied() {
    // Tiered R1 but not in the writer's tools; and a tool with no tier at all.
    assert!(matches!(
        gate(&cfg(), "writer", "unrelated", Some(Autonomy::Auto)),
        GateDecision::Deny { .. }
    ));
    assert!(matches!(
        gate(&cfg(), "writer", "mystery", Some(Autonomy::Auto)),
        GateDecision::Deny { .. }
    ));
    assert!(matches!(
        gate(&cfg(), "nobody", "read_page", Some(Autonomy::Auto)),
        GateDecision::Deny { .. }
    ));
}

/// One row of the "Kernel autonomy floor" table: the kernel autonomy (`None`
/// is not a registered command), the config tier, what the registry check
/// says at load, and what the gate decides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Load {
    Ok,
    Unknown,
    Below(&'static str),
}

const FLOOR_TABLE: [(Option<Autonomy>, RiskTier, Load, GateDecision2); 9] = [
    (None, RiskTier::R1, Load::Unknown, GateDecision2::Deny),
    (
        Some(Autonomy::Never),
        RiskTier::R4,
        Load::Ok,
        GateDecision2::Deny,
    ),
    (
        Some(Autonomy::Never),
        RiskTier::R3,
        Load::Below("never"),
        GateDecision2::Deny,
    ),
    (
        Some(Autonomy::Ask),
        RiskTier::R4,
        Load::Ok,
        GateDecision2::Deny,
    ),
    (
        Some(Autonomy::Ask),
        RiskTier::R3,
        Load::Ok,
        GateDecision2::NeedsApproval,
    ),
    (
        Some(Autonomy::Ask),
        RiskTier::R1,
        Load::Below("ask"),
        GateDecision2::NeedsApproval,
    ),
    (
        Some(Autonomy::Auto),
        RiskTier::R4,
        Load::Ok,
        GateDecision2::Deny,
    ),
    (
        Some(Autonomy::Auto),
        RiskTier::R3,
        Load::Ok,
        GateDecision2::NeedsApproval,
    ),
    (
        Some(Autonomy::Auto),
        RiskTier::R1,
        Load::Ok,
        GateDecision2::Run,
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GateDecision2 {
    Run,
    NeedsApproval,
    Deny,
}

fn floor_cfg(tier: RiskTier) -> EngineConfig {
    let mut c = cfg();
    c.agents.clear();
    c.agents.insert("floor".into(), agent("floor", &["probe"]));
    c.policy.tiers.insert("probe".into(), tier);
    c
}

#[test]
fn gate_applies_the_kernel_floor() {
    for (floor, tier, _, want) in FLOOR_TABLE {
        let got = match gate(&floor_cfg(tier), "floor", "probe", floor) {
            GateDecision::Run => GateDecision2::Run,
            GateDecision::NeedsApproval => GateDecision2::NeedsApproval,
            GateDecision::Deny { .. } => GateDecision2::Deny,
        };
        assert_eq!(got, want, "{floor:?} at {tier:?}");
    }
    // The other tier rows of the table that the single probe tool does not hit.
    for (floor, tier, want) in [
        (Autonomy::Never, RiskTier::R0, GateDecision2::Deny),
        (Autonomy::Ask, RiskTier::R2, GateDecision2::NeedsApproval),
        (Autonomy::Auto, RiskTier::R2, GateDecision2::Run),
    ] {
        let got = match gate(&floor_cfg(tier), "floor", "probe", Some(floor)) {
            GateDecision::Run => GateDecision2::Run,
            GateDecision::NeedsApproval => GateDecision2::NeedsApproval,
            GateDecision::Deny { .. } => GateDecision2::Deny,
        };
        assert_eq!(got, want, "{floor:?} at {tier:?}");
    }
}

#[test]
fn registry_check_follows_the_table() {
    for (floor, tier, want, _) in FLOOR_TABLE {
        let registry: BTreeMap<String, Autonomy> = floor
            .map(|a| ("probe".to_string(), a))
            .into_iter()
            .collect();
        let got = check_against_registry(&floor_cfg(tier), &registry);
        match (want, &got) {
            (Load::Ok, Ok(())) => {}
            (Load::Unknown, Err(ConfigError::UnknownTool { role, tool })) => {
                assert_eq!((role.as_str(), tool.as_str()), ("floor", "probe"));
            }
            (Load::Below(k), Err(ConfigError::TierBelowKernel { tool, kernel })) => {
                assert_eq!((tool.as_str(), *kernel), ("probe", k));
            }
            _ => panic!("{floor:?} at {tier:?}: wanted {want:?}, got {got:?}"),
        }
    }
}

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

macro_rules! stub {
    ($t:ident, $name:expr, $perm:expr) => {
        struct $t;
        #[async_trait]
        impl Command for $t {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "stub";
            const PERMISSION: &'static str = $perm;
            const AUTONOMY: Autonomy = Autonomy::Auto;
            type Input = Nothing;
            type Output = Value;
            async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
                Ok(json!({}))
            }
        }
    };
}
stub!(ReadPage, "read_page", "web:read");
stub!(DraftReply, "draft_reply", "mail:draft");
stub!(SendEmail, "send_email", "mail:send");
stub!(WireMoney, "wire_money", "bank:wire");

fn human(perms: &[&str]) -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: perms.iter().map(|s| s.to_string()).collect(),
        kind: ActorKind::Human,
    }
}

#[test]
fn role_actor_never_gains_permissions_owner_lacks() {
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    cmds.register(ReadPage);
    cmds.register(DraftReply);
    cmds.register(SendEmail);
    cmds.register(WireMoney);
    let tp = tool_permissions(&cmds);
    assert_eq!(tp["send_email"], "mail:send");

    // Owner lacks mail:send and bank:wire, and holds a changeset grant.
    let owner = human(&["web:read", "mail:draft", "changeset:decide", "other:thing"]);
    let a = role_actor(&owner, &cfg(), "writer", &tp);
    assert_eq!(a.sub, "agent:writer");
    assert_eq!(a.kind, ActorKind::Agent);
    let got: BTreeSet<_> = a.perms.iter().cloned().collect();
    assert_eq!(
        got,
        ["web:read", "mail:draft"]
            .map(String::from)
            .into_iter()
            .collect()
    );

    // A wildcard owner yields exact permissions only, never a wildcard.
    let root = human(&["*:*"]);
    let a = role_actor(&root, &cfg(), "writer", &tp);
    assert!(!a.perms.iter().any(|p| p.contains('*')));
    assert!(a.can("mail:send") && !a.can("other:thing"));

    // Unknown role fails closed.
    assert!(role_actor(&root, &cfg(), "ghost", &tp).perms.is_empty());
    // A tool missing from the map contributes nothing.
    assert!(
        role_actor(&root, &cfg(), "writer", &BTreeMap::new())
            .perms
            .is_empty()
    );
}

#[test]
fn an_internal_write_still_needs_approval() {
    let mut cfg = cfg();
    cfg.policy.internal_writes.insert("send_email".into());
    assert_eq!(
        gate(&cfg, "writer", "send_email", Some(Autonomy::Ask)),
        GateDecision::NeedsApproval
    );
}

stub!(DecideChangeset, "decide_changeset", "changeset:decide");
stub!(DecideApproval, "decide_approval", "engine:approve");

#[test]
fn role_actor_never_holds_an_engine_grant() {
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    cmds.register(ReadPage);
    cmds.register(DecideApproval);
    let tp = tool_permissions(&cmds);
    let mut cfg = cfg();
    cfg.agents.insert(
        "reviewer".into(),
        agent("reviewer", &["read_page", "decide_approval"]),
    );
    let a = role_actor(&human(&["*:*"]), &cfg, "reviewer", &tp);
    assert_eq!(a.perms, vec!["web:read".to_string()]);
}

#[test]
fn role_actor_never_holds_a_changeset_grant() {
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    cmds.register(ReadPage);
    cmds.register(DecideChangeset);
    let tp = tool_permissions(&cmds);
    let mut cfg = cfg();
    cfg.agents.insert(
        "reviewer".into(),
        agent("reviewer", &["read_page", "decide_changeset"]),
    );

    // `*:*` covers `changeset:decide`, but an agent never decides changesets.
    let a = role_actor(&human(&["*:*"]), &cfg, "reviewer", &tp);
    assert_eq!(a.perms, vec!["web:read".to_string()]);
    assert!(!a.can("changeset:decide"));
}

struct T {
    pool: SqlitePool,
    proposals: Proposals,
    store: ApprovalStore,
    ctx: Ctx,
}

async fn setup(max_pending: u32) -> T {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    let ctx = Ctx {
        lang: None,
        actor: human(&["engine:approve", "proposal:decide"]),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let proposals = Proposals::new(pool.clone(), clock);
    proposals.limit("engine", max_pending);
    T {
        store: ApprovalStore::new(proposals.clone(), pool.clone()),
        proposals,
        pool,
        ctx,
    }
}

async fn request(t: &T, input: &Value) -> anyhow::Result<String> {
    t.store
        .request(
            &t.ctx,
            &RunId("r1".into()),
            1,
            "send_email",
            input,
            "Email the customer",
            Provenance::Untrusted,
        )
        .await
}

#[tokio::test]
async fn agent_cannot_decide_approval() {
    let t = setup(20).await;
    let id = request(&t, &json!({"to": "a"})).await.unwrap();
    let agent_ctx = Ctx {
        actor: Actor::agent_for(&human(&["engine:approve", "proposal:decide"])),
        ..t.ctx.clone()
    };
    let err = t.proposals.decide(&agent_ctx, &id, true).await.unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
    assert_eq!(t.store.status(&id).await.unwrap(), ApprovalStatus::Pending);

    // Also unreachable through the command pipeline, by autonomy `Never`
    // alone: the agent holds both decide permissions.
    let cmds = commands_of(&t);
    for name in ["proposal.decide", "engine.approval.decide"] {
        let agent_ctx = Ctx {
            actor: Actor::agent_for(&human(&["engine:approve", "proposal:decide"])),
            ..t.ctx.clone()
        };
        let err = cmds
            .run(&agent_ctx, name, json!({"id": id, "approve": true}))
            .await
            .unwrap_err();
        match err {
            CommandError::Forbidden { reason } => {
                assert!(reason.contains("agents may not run"), "{name}: {reason}")
            }
            other => panic!("{name}: {other:?}"),
        }
    }
    assert_eq!(t.store.status(&id).await.unwrap(), ApprovalStatus::Pending);
}

#[tokio::test]
async fn approval_refused_when_content_hash_changes() {
    let t = setup(20).await;
    let id = request(&t, &json!({"to": "a", "body": "x"})).await.unwrap();
    // Key order does not matter; content does.
    assert!(
        t.store
            .check_unchanged(&id, "send_email", &json!({"body": "x", "to": "a"}))
            .await
            .unwrap()
    );
    assert!(
        !t.store
            .check_unchanged(&id, "send_email", &json!({"to": "a", "body": "y"}))
            .await
            .unwrap()
    );
    assert!(
        !t.store
            .check_unchanged(&id, "other_tool", &json!({"to": "a", "body": "x"}))
            .await
            .unwrap()
    );
    assert!(
        t.store
            .check_unchanged("nope", "t", &json!({}))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn twenty_first_pending_approval_is_refused() {
    let t = setup(20).await;
    for i in 0..20 {
        request(&t, &json!({"i": i})).await.unwrap();
    }
    let err = request(&t, &json!({"i": 20})).await.unwrap_err();
    assert!(matches!(
        err.downcast_ref::<ApprovalError>(),
        Some(ApprovalError::QueueFull)
    ));
    // Deciding one frees a slot.
    let first = t.proposals.pending(None).await.unwrap().remove(0).id;
    t.proposals.decide(&t.ctx, &first, false).await.unwrap();
    request(&t, &json!({"i": 21})).await.unwrap();
}

#[tokio::test]
async fn decide_flow_events_and_lookup() {
    let t = setup(20).await;
    let id = request(&t, &json!({"secret": "hunter2"})).await.unwrap();
    let lookup: &dyn ApprovalLookup = &t.store;
    assert!(lookup.status("missing").await.is_err());
    t.proposals.decide(&t.ctx, &id, false).await.unwrap();
    assert_eq!(t.store.status(&id).await.unwrap(), ApprovalStatus::Rejected);
    // Already decided: error, state unchanged.
    assert!(t.proposals.decide(&t.ctx, &id, true).await.is_err());
    assert_eq!(t.store.status(&id).await.unwrap(), ApprovalStatus::Rejected);
    assert!(matches!(
        t.proposals
            .decide(&t.ctx, "missing", true)
            .await
            .unwrap_err(),
        CommandError::NotFound(_)
    ));

    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, after FROM event_log WHERE entity_type = 'proposal' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(names, ["proposal.proposed", "proposal.decided"]);
    for (_, after) in &rows {
        let a = after.as_deref().unwrap();
        assert!(!a.contains("hunter2") && !a.contains("Email the customer"));
    }
}

#[tokio::test]
async fn list_command_returns_pending_oldest_first() {
    let t = setup(20).await;
    let a = request(&t, &json!({"n": 1})).await.unwrap();
    let b = request(&t, &json!({"n": 2})).await.unwrap();
    t.proposals.decide(&t.ctx, &a, false).await.unwrap();
    let cmds = commands_of(&t);
    let out = cmds
        .run(&t.ctx, "engine.approval.list", json!({}))
        .await
        .unwrap();
    let ids: Vec<&str> = out
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [b.as_str()]);
    // The old shape: run and step come from the key.
    assert_eq!(out[0]["run_id"], "r1");
    assert_eq!(out[0]["step_no"], 1);
    assert_eq!(out[0]["tool"], "send_email");
    cmds.run(
        &t.ctx,
        "engine.approval.decide",
        json!({"id": b, "approve": false}),
    )
    .await
    .unwrap();
    assert_eq!(t.store.status(&b).await.unwrap(), ApprovalStatus::Rejected);
    let audit: (String, Option<String>) =
        sqlx::query_as("SELECT event, after FROM event_log WHERE event = 'proposal.listed'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert!(audit.1.unwrap().contains("\"count\":1"));
}

#[tokio::test]
async fn same_pending_request_is_not_duplicated() {
    let t = setup(20).await;
    let input = json!({"to": "a"});
    let count = |sql: &'static str| {
        let pool = t.pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let rows = "SELECT COUNT(*) FROM proposal";
    let events = "SELECT COUNT(*) FROM event_log WHERE event = 'proposal.proposed'";

    // A run that crashed before parking asks again: same row, nothing new.
    let first = request(&t, &input).await.unwrap();
    assert_eq!(request(&t, &input).await.unwrap(), first);
    assert_eq!((count(rows).await, count(events).await), (1, 1));

    // Other content, or another run, is a new approval.
    let other = request(&t, &json!({"to": "b"})).await.unwrap();
    assert_ne!(other, first);
    let elsewhere = t
        .store
        .request(
            &t.ctx,
            &RunId("r2".into()),
            1,
            "send_email",
            &input,
            "Email the customer",
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    assert_ne!(elsewhere, first);

    // The same content at another step is a new approval.
    let later_step = t
        .store
        .request(
            &t.ctx,
            &RunId("r1".into()),
            2,
            "send_email",
            &input,
            "Email the customer",
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    assert_ne!(later_step, first);
    t.proposals
        .decide(&t.ctx, &later_step, false)
        .await
        .unwrap();

    // A decided approval never matches: asking again opens a new one.
    t.proposals.decide(&t.ctx, &first, false).await.unwrap();
    let again = request(&t, &input).await.unwrap();
    assert_ne!(again, first);
    assert_eq!(
        t.store.status(&again).await.unwrap(),
        ApprovalStatus::Pending
    );
    t.proposals.decide(&t.ctx, &again, false).await.unwrap();
    let third = request(&t, &input).await.unwrap();
    assert!(third != first && third != again);
    assert_eq!((count(rows).await, count(events).await), (6, 6));
}

fn t0() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap()
}

/// The same database and ids, read at another moment.
fn store_at(t: &T, at: chrono::DateTime<Utc>) -> (Proposals, ApprovalStore) {
    let proposals = Proposals::new(t.pool.clone(), Arc::new(FixedClock(at)));
    proposals.limit("engine", 20);
    (
        proposals.clone(),
        ApprovalStore::new(proposals, t.pool.clone()),
    )
}

/// A registry holding `proposal.decide` and the engine's aliases, bound to
/// the test's proposals.
fn commands_of(t: &T) -> Arc<Commands> {
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    t.proposals.register_commands(&mut cmds);
    register_approval_commands(&mut cmds, t.store.clone());
    let cmds = Arc::new(cmds);
    t.proposals.bind(&cmds);
    cmds
}

#[tokio::test]
async fn request_records_its_step_and_expiry() {
    let t = setup(20).await;
    let id = t
        .store
        .request(
            &t.ctx,
            &RunId("r1".into()),
            7,
            "send_email",
            &json!({"to": "a"}),
            "Email the customer",
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    let (key, expires_at): (String, String) =
        sqlx::query_as("SELECT key, expires_at FROM proposal WHERE id = ?")
            .bind(&id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(key, "r1:7");
    assert_eq!(
        expires_at,
        karb_core::clock::to_db(t0() + chrono::Duration::hours(24))
    );
    let listed = t.proposals.pending(None).await.unwrap();
    assert_eq!(listed[0].key, "r1:7");
    assert_eq!(listed[0].expires_at, expires_at);
}

#[tokio::test]
async fn pending_approval_expires_after_its_ttl() {
    let t = setup(20).await;
    let id = request(&t, &json!({"to": "a"})).await.unwrap();
    let status_row = || async {
        sqlx::query_scalar::<_, String>("SELECT status FROM proposal WHERE id = ?")
            .bind(&id)
            .fetch_one(&t.pool)
            .await
            .unwrap()
    };
    let expired_events = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM event_log WHERE event = 'proposal.expired'",
        )
        .fetch_one(&t.pool)
        .await
        .unwrap()
    };

    let (_, almost) = store_at(
        &t,
        t0() + chrono::Duration::hours(24) - chrono::Duration::minutes(1),
    );
    assert_eq!(almost.status(&id).await.unwrap(), ApprovalStatus::Pending);
    // Not yet due: expire changes nothing.
    almost.expire(&t.ctx, &id).await.unwrap();
    assert_eq!(
        (status_row().await, expired_events().await),
        ("pending".into(), 0)
    );

    let (due_proposals, due) = store_at(&t, t0() + chrono::Duration::hours(24));
    assert_eq!(due.status(&id).await.unwrap(), ApprovalStatus::Expired);
    assert!(due_proposals.pending(None).await.unwrap().is_empty());
    // status is read-only.
    assert_eq!(status_row().await, "pending");

    due.expire(&t.ctx, &id).await.unwrap();
    due.expire(&t.ctx, &id).await.unwrap();
    assert_eq!(
        (status_row().await, expired_events().await),
        ("expired".into(), 1)
    );
    assert_eq!(due.status(&id).await.unwrap(), ApprovalStatus::Expired);
}
