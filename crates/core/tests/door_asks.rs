//! A command that reaches outside, moves money or erases runs for a person
//! only after they confirmed exactly what it would do (`docs/door-asks.md`).

use async_trait::async_trait;
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::{Clock, SystemClock};
use karb_core::command::{Autonomy, Caller, Command, CommandError, Commands, Effect, OnceBy};
use karb_core::ctx::Ctx;
use karb_core::policy::RolePolicy;
use karb_core::proposal::{NewProposal, Proposals, Provenance};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// What was sent, and where the next one would go.
#[derive(Clone, Default)]
struct World {
    sent: Arc<Mutex<Vec<String>>>,
    to: Arc<Mutex<String>>,
}

impl World {
    fn sent(&self) -> usize {
        self.sent.lock().unwrap().len()
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Text {
    text: String,
}

macro_rules! toy {
    ($type:ident, $name:literal, $effect:expr, $callers:expr, $preview:literal) => {
        toy!($type, $name, $effect, $callers, $preview, Autonomy::Ask);
    };
    ($type:ident, $name:literal, $effect:expr, $callers:expr, $preview:literal, $auto:expr) => {
        struct $type(World);
        #[async_trait]
        impl Command for $type {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "Test command.";
            const PERMISSION: &'static str = "test:write";
            const AUTONOMY: Autonomy = $auto;
            const EFFECT: Option<Effect> = $effect;
            const CALLERS: &'static [Caller] = $callers;
            type Input = Text;
            type Output = Value;
            async fn execute(&self, _: &Ctx, input: Text) -> Result<Value, CommandError> {
                self.0.sent.lock().unwrap().push(input.text);
                Ok(json!({"sent": true}))
            }
            async fn dry_run(&self, _: &Ctx, i: Text) -> Result<Option<Value>, CommandError> {
                let to = self.0.to.lock().unwrap().clone();
                Ok($preview.then(|| json!({"before": null, "after": {"to": to, "text": i.text}})))
            }
        }
    };
}
/// The toys count what they send; nothing here holds a second one back.
const FREE: OnceBy = OnceBy::State("a toy");
toy!(
    Send,
    "test.send",
    Some(Effect::Outward(FREE)),
    Caller::DEFAULT,
    true
);
toy!(
    Pay,
    "test.pay",
    Some(Effect::Money(FREE)),
    Caller::DEFAULT,
    true
);
toy!(
    Erase,
    "test.erase",
    Some(Effect::Erases),
    Caller::DEFAULT,
    true
);
toy!(
    Blind,
    "test.blind",
    Some(Effect::Outward(FREE)),
    Caller::DEFAULT,
    false
);
toy!(
    Inside,
    "test.inside",
    Some(Effect::Inside),
    Caller::DEFAULT,
    true
);
toy!(Unsaid, "test.unsaid", None, Caller::DEFAULT, true);
toy!(JobOnly, "test.job", None, Caller::JOBS, true);

fn site() -> (Commands, World) {
    let w = World::default();
    let mut c = Commands::new(Arc::new(RolePolicy));
    c.register(Send(w.clone()));
    c.register(Pay(w.clone()));
    c.register(Erase(w.clone()));
    c.register(Blind(w.clone()));
    c.register(Inside(w.clone()));
    c.register(Unsaid(w.clone()));
    c.register(JobOnly(w.clone()));
    (c, w)
}

fn who(sub: &str, kind: ActorKind) -> Ctx {
    Ctx::system(Actor {
        sub: sub.into(),
        username: sub.into(),
        perms: vec!["test:write".into(), "proposal:decide".into()],
        kind,
    })
}

fn hello() -> Value {
    json!({"text": "hello"})
}

/// What the door asks: the preview and the fingerprint.
fn asked(r: Result<Value, CommandError>) -> (Value, String) {
    match r {
        Err(CommandError::ConfirmationNeeded { preview, confirm }) => (preview, confirm),
        other => panic!("not asked: {other:?}"),
    }
}

#[tokio::test]
async fn a_person_is_asked_first_and_the_confirmed_command_runs_once() {
    let (c, w) = site();
    let ann = who("ann", ActorKind::Human);
    for name in ["test.send", "test.pay", "test.erase"] {
        let before = w.sent();
        let (preview, confirm) = asked(c.run(&ann, name, hello()).await);
        assert_eq!(preview["after"]["text"], "hello");
        assert_eq!(confirm.len(), 64);
        asked(c.run_confirmed(&ann, name, hello(), None).await);
        asked(c.run_confirmed(&ann, name, hello(), Some("")).await);
        assert_eq!(w.sent(), before, "{name} ran unasked");
        let out = c.run_confirmed(&ann, name, hello(), Some(&confirm)).await;
        assert_eq!(out.unwrap(), json!({"sent": true}));
        assert_eq!(w.sent(), before + 1);
    }
}

#[tokio::test]
async fn what_changed_since_is_asked_again_with_the_new_text() {
    let (c, w) = site();
    let ann = who("ann", ActorKind::Human);
    *w.to.lock().unwrap() = "@old".into();
    let (_, old) = asked(c.run(&ann, "test.send", hello()).await);
    *w.to.lock().unwrap() = "@new".into();
    let again = c
        .run_confirmed(&ann, "test.send", hello(), Some(&old))
        .await;
    let (preview, new) = asked(again);
    assert_eq!(preview["after"]["to"], "@new");
    assert_ne!(old, new);
    assert_eq!(w.sent(), 0);
    c.run_confirmed(&ann, "test.send", hello(), Some(&new))
        .await
        .unwrap();
    assert_eq!(w.sent(), 1);
}

/// One person, one command, one input.
#[tokio::test]
async fn a_confirmation_does_not_pass_to_anything_else() {
    let (c, w) = site();
    let ann = who("ann", ActorKind::Human);
    let (_, confirm) = asked(c.run(&ann, "test.send", hello()).await);
    let confirm = Some(confirm.as_str());
    let bob = who("bob", ActorKind::Human);
    asked(c.run_confirmed(&bob, "test.send", hello(), confirm).await);
    asked(c.run_confirmed(&ann, "test.pay", hello(), confirm).await);
    let other = json!({"text": "other"});
    asked(c.run_confirmed(&ann, "test.send", other, confirm).await);
    assert_eq!(w.sent(), 0);
}

#[tokio::test]
async fn without_a_preview_it_does_not_run() {
    let (c, w) = site();
    let ann = who("ann", ActorKind::Human);
    for confirm in [None, Some("anything")] {
        let e = c.run_confirmed(&ann, "test.blind", hello(), confirm).await;
        assert!(matches!(e, Err(CommandError::NoPreview)), "{e:?}");
    }
    assert_eq!(w.sent(), 0);
}

/// The checks come before the question: whoever may not, and whatever would
/// be refused, learns nothing else.
#[tokio::test]
async fn a_refusal_comes_before_the_question() {
    let (c, _) = site();
    let mut nobody = who("eve", ActorKind::Human);
    nobody.actor.perms.clear();
    let e = c.run(&nobody, "test.send", json!({"no": 1})).await;
    assert!(matches!(e, Err(CommandError::Forbidden { .. })), "{e:?}");
    let ann = who("ann", ActorKind::Human);
    let e = c.run(&ann, "test.send", json!({"no": 1})).await;
    assert!(matches!(e, Err(CommandError::Invalid(_))), "{e:?}");
}

#[tokio::test]
async fn nobody_else_is_asked_and_the_rest_runs_as_before() {
    let (c, w) = site();
    let ann = who("ann", ActorKind::Human);
    c.run(&ann, "test.inside", hello()).await.unwrap();
    c.run(&ann, "test.unsaid", hello()).await.unwrap();
    let job = who("job", ActorKind::System);
    c.run(&job, "test.send", hello()).await.unwrap();
    c.run(&job, "test.blind", hello()).await.unwrap();
    assert_eq!(w.sent(), 4);
    // An assistant goes to a person, with or without a confirmation.
    let bot = who("bot", ActorKind::Agent);
    for confirm in [None, Some("x")] {
        let e = c.run_confirmed(&bot, "test.send", hello(), confirm).await;
        assert!(matches!(e, Err(CommandError::NeedsApproval)), "{e:?}");
    }
}

/// A caller that applies the effect itself is told only whether it may, and
/// never for a command that would have asked.
#[test]
fn who_applies_an_effect_itself_does_not_pass_the_question() {
    let (c, _) = site();
    let ann = who("ann", ActorKind::Human);
    c.may_apply(&ann, "test.inside").unwrap();
    c.may_apply(&ann, "test.unsaid").unwrap();
    for asks in ["test.send", "test.pay", "test.erase"] {
        let e = c.may_apply(&ann, asks);
        assert!(matches!(e, Err(CommandError::NoPreview)), "{asks}: {e:?}");
    }
    let mut nobody = who("eve", ActorKind::Human);
    nobody.actor.perms.clear();
    let e = c.may_apply(&nobody, "test.inside");
    assert!(matches!(e, Err(CommandError::Forbidden { .. })), "{e:?}");
}

/// Approving what the assistant proposed is the confirmation.
#[tokio::test]
async fn an_approved_proposal_runs_without_a_second_question() {
    let (mut c, w) = site();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let props = Proposals::new(pool, clock);
    props.register_commands(&mut c);
    let c = Arc::new(c);
    props.bind(&c);
    let ann = who("ann", ActorKind::Human);
    let new = NewProposal {
        origin: "engine",
        key: "k",
        command: "test.send",
        input: &hello(),
        summary: "send hello",
        provenance: Provenance::Untrusted,
        effect_key: None,
        ttl: None,
    };
    let id = props.propose(&ann, new).await.unwrap();
    let out = props.decide(&ann, &id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(w.sent(), 1);
}

#[tokio::test]
async fn the_list_says_the_effect_and_leaves_out_what_the_caller_may_not_call() {
    let (c, _) = site();
    let all = c.list();
    let effect = |name: &str| {
        let one = all.as_array().unwrap().iter().find(|c| c["name"] == name);
        one.unwrap()["effect"].clone()
    };
    assert_eq!(effect("test.send"), "outward");
    assert_eq!(effect("test.pay"), "money");
    assert_eq!(effect("test.erase"), "erases");
    assert_eq!(effect("test.inside"), "inside");
    assert_eq!(effect("test.unsaid"), Value::Null);
    let list = all.as_array().unwrap();
    let send = list.iter().find(|c| c["name"] == "test.send").unwrap();
    assert_eq!(send["once"], json!({"state": "a toy"}));
    let has_job = |ctx: Ctx| {
        let list = c.list_for(&ctx.actor);
        list.as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "test.job")
    };
    assert!(has_job(who("job", ActorKind::System)));
    assert!(!has_job(who("ann", ActorKind::Human)));
    assert!(!has_job(who("bot", ActorKind::Agent)));
}

toy!(
    Keyed,
    "test.keyed",
    Some(Effect::Money(OnceBy::Key("text"))),
    Caller::DEFAULT,
    true
);
toy!(
    Loose,
    "test.loose",
    Some(Effect::Money(OnceBy::Key("request_id"))),
    Caller::DEFAULT,
    true
);

toy!(
    Alone,
    "test.alone",
    Some(Effect::Erases),
    Caller::DEFAULT,
    true,
    Autonomy::Auto
);
toy!(
    JobAlone,
    "test.job_alone",
    Some(Effect::Erases),
    Caller::JOBS,
    true,
    Autonomy::Auto
);

/// Why the program does not start with this command.
fn refused<C: Command + 'static>(cmd: C) -> String {
    let mut c = Commands::new(Arc::new(RolePolicy));
    let start = std::panic::AssertUnwindSafe(|| c.register(cmd));
    let why = std::panic::catch_unwind(start).unwrap_err();
    why.downcast_ref::<String>().unwrap().clone()
}

/// An assistant that may run it by itself would pass the door unasked.
#[test]
fn an_effect_an_assistant_reaches_alone_does_not_start() {
    let why = refused(Alone(World::default()));
    assert!(why.contains("test.alone") && why.contains("agent"), "{why}");
    let mut c = Commands::new(Arc::new(RolePolicy));
    c.register(JobAlone(World::default()));
}

/// The field of a once-lock is a required input, or the program does not start.
#[test]
fn a_lock_whose_field_can_be_left_out_does_not_start() {
    let mut c = Commands::new(Arc::new(RolePolicy));
    c.register(Keyed(World::default()));
    let why = refused(Loose(World::default()));
    assert!(
        why.contains("test.loose") && why.contains("request_id"),
        "{why}"
    );
}

/// Nobody approves what the inbox could not show.
#[tokio::test]
async fn a_proposal_without_a_preview_is_not_approved_blind() {
    let (mut c, w) = site();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let props = Proposals::new(pool, Arc::new(SystemClock));
    props.register_commands(&mut c);
    let c = Arc::new(c);
    props.bind(&c);
    let ann = who("ann", ActorKind::Human);
    let new = NewProposal {
        origin: "engine",
        key: "k",
        command: "test.blind",
        input: &hello(),
        summary: "send hello",
        provenance: Provenance::Untrusted,
        effect_key: None,
        ttl: None,
    };
    let id = props.propose(&ann, new).await.unwrap();
    let e = props.decide(&ann, &id, true).await;
    assert!(matches!(e, Err(CommandError::NoPreview)), "{e:?}");
    assert_eq!(w.sent(), 0);
}
