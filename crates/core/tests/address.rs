//! What the kernel holds about a module's addresses: one owner per address,
//! and a GET that writes only what it names.

use karb_core::address::Request;
use karb_core::auth::Actor;
use karb_core::command::{Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{Address, Answer, ModuleBuilder, Refuse, Who, async_trait, json};
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;

struct Here;

#[async_trait]
impl Address for Here {
    const PATH: &'static str = "/here/{id}";
    const WHO: Who = Who::Visitor("aa:see");
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

/// A module with id `.0` that declares [`Here`].
struct M(&'static str);

impl Module for M {
    fn manifest(&self) -> &'static str {
        let id = self.0;
        Box::leak(
            format!("id = \"{id}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n")
                .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Here);
    }
}

#[tokio::test]
async fn a_doubled_address_is_refused_at_start() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let boot = async |modules: Vec<Box<dyn Module>>| {
        ModuleRegistry::build(
            modules,
            pool.clone(),
            &mut Registry::new(),
            &mut Commands::new(Arc::new(RolePolicy)),
            &Capabilities::default(),
            Arc::new(karb_core::clock::SystemClock),
            Arc::new(karb_core::ids::UuidV7),
            karb_core::events::Bus::new(),
        )
        .await
    };
    let one = boot(vec![Box::new(M("aa"))]).await.unwrap();
    assert_eq!(one.addresses().len(), 1);
    let two = boot(vec![Box::new(M("aa")), Box::new(M("bb"))]).await;
    let refused = two.map(drop).unwrap_err().to_string();
    assert!(
        refused.contains("/here/{id} is declared twice"),
        "{refused}"
    );
}

struct Write;

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

#[async_trait]
impl Command for Write {
    const NAME: &'static str = "aa.write";
    const DESCRIPTION: &'static str = "writes";
    const PERMISSION: &'static str = "aa:see";
    const AUTONOMY: karb_core::command::Autonomy = karb_core::command::Autonomy::Auto;
    const CALLERS: &'static [karb_core::command::Caller] =
        karb_core::command::Caller::WITH_VISITORS;
    type Input = Nothing;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
        Ok(json!({ "written": true }))
    }
}

#[tokio::test]
async fn a_get_writes_only_what_its_address_names() {
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(Write);
    let commands = Arc::new(commands);
    let request = |writes: &'static [&'static str]| Request {
        params: Default::default(),
        head: false,
        user_agent: String::new(),
        ctx: Ctx {
            lang: None,
            actor: Actor::visitor(vec!["aa:see".to_owned()]),
            clock: Arc::new(karb_core::clock::SystemClock),
            ids: Arc::new(karb_core::ids::UuidV7),
            cause: None,
        },
        commands: commands.clone(),
        writes,
        forms_closed: false,
    };
    let refused = request(&[]).run("aa.write", json!({})).await.unwrap_err();
    assert!(
        refused.to_string().contains("this address is a GET"),
        "{refused}"
    );
    let done = request(&["aa.write"]).run("aa.write", json!({})).await;
    assert_eq!(done.unwrap()["written"], true);
}
