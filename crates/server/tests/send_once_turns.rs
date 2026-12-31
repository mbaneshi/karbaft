//! A module whose claim fails does not take the next module's turn.

use async_trait::async_trait;
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::command::{Autonomy, Caller, Command, CommandError};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::{Module, ModuleBuilder};
use karb_server::app::build_app_with;
use karb_server::send_once::{deliver_once, sends};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize, JsonSchema)]
struct Input {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    ending: Option<String>,
}

macro_rules! command {
    ($type:ident, $name:literal, $answer:expr) => {
        struct $type;

        #[async_trait]
        impl Command for $type {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "A test command.";
            const PERMISSION: &'static str = "turns:send";
            const AUTONOMY: Autonomy = Autonomy::Never;
            const CALLERS: &'static [Caller] = Caller::JOBS;
            type Input = Input;
            type Output = Value;

            async fn execute(&self, _: &Ctx, input: Input) -> Result<Value, CommandError> {
                let answer: fn(Input) -> Result<Value, CommandError> = $answer;
                answer(input)
            }
        }
    };
}

command!(Broken, "broken_box.claim", |_| Err(
    CommandError::EntityNotFound
));
command!(Never, "broken_box.finish", |_| Ok(json!({})));
command!(Claim, "good_box.claim", |_| Ok(
    json!({"next": {"id": "1", "handle": "777", "text": "t"}})
));
command!(Finish, "good_box.finish", |i| {
    assert_eq!(
        (i.id.as_deref(), i.ending.as_deref()),
        (Some("1"), Some("sent"))
    );
    Ok(json!({}))
});

struct BrokenBox;
struct GoodBox;

impl Module for BrokenBox {
    fn manifest(&self) -> &'static str {
        "id = \"broken_box\"\nversion = \"0.1.0\"\nlabel = \"b\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Broken);
        m.command(Never);
        m.sends_once(Broken::NAME, Never::NAME);
    }
}

impl Module for GoodBox {
    fn manifest(&self) -> &'static str {
        "id = \"good_box\"\nversion = \"0.1.0\"\nlabel = \"g\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Claim);
        m.command(Finish);
        m.sends_once(Claim::NAME, Finish::NAME);
    }
}

#[tokio::test]
async fn one_modules_failed_claim_leaves_the_next_its_turn() {
    let dir = tempfile::tempdir().unwrap();
    let bale = Arc::new(FakeMessenger::default());
    let modules: Vec<Box<dyn Module>> = vec![Box::new(BrokenBox), Box::new(GoodBox)];
    let built = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    );
    let (_, state) = built.await.unwrap();
    let caps = Capabilities::default().with_messenger(bale.clone());
    let sends = sends(&state);
    assert!(deliver_once(&state, &caps, &sends).await.unwrap());
    assert_eq!(bale.sent.lock().unwrap().len(), 1);
}
