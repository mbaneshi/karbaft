//! `ModuleBuilder::sends_once`: the two commands must be the module's own and
//! only a job may call them, or the site does not start.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{
    Autonomy, Caller, Command, CommandError, Ctx, Module, ModuleBuilder, Value, async_trait, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

macro_rules! command {
    ($type:ident, $name:literal, $callers:expr) => {
        struct $type;

        #[async_trait]
        impl Command for $type {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "A test command.";
            const PERMISSION: &'static str = "post:send";
            const AUTONOMY: Autonomy = Autonomy::Never;
            const CALLERS: &'static [Caller] = $callers;
            type Input = Nothing;
            type Output = Value;

            async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
                Ok(json!({}))
            }
        }
    };
}

command!(Claim, "post.claim", Caller::JOBS);
command!(Finish, "post.finish", Caller::JOBS);
command!(Open, "post.open", Caller::DEFAULT);

struct Post(&'static str, &'static str);

impl Module for Post {
    fn manifest(&self) -> &'static str {
        "id = \"post_box\"\nversion = \"0.1.0\"\nlabel = \"box\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Claim);
        m.command(Finish);
        m.command(Open);
        m.sends_once(self.0, self.1);
    }
}

#[tokio::test]
async fn only_the_modules_own_job_commands_may_be_named() {
    let start = |claim, finish| TestSite::try_new(vec![Box::new(Post(claim, finish))]);
    assert!(start("post.claim", "post.finish").await.is_ok());
    for (claim, finish) in [("post.open", "post.finish"), ("post.claim", "modules.list")] {
        let refused = start(claim, finish).await.err().unwrap().to_string();
        assert!(refused.contains("not a job's command"), "{refused}");
    }
}
