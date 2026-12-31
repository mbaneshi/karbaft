//! Who may ask a module's dashboard read: three refusals, in one order.

use karb_core::auth::{Actor, create_user};
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::screen_reads::{ROUTE, Refused, may_ask};
use karb_core::view::{ReadDecl, Shape};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use serde_json::json;
use std::sync::Arc;

struct Shelf;

impl Module for Shelf {
    fn manifest(&self) -> &'static str {
        "id = 'shelf'\nversion = '0.1.0'\nlabel = 's'\nkernel = '>=0.0.1'"
    }
    fn register(&self, _: &mut ModuleBuilder) {}
}

const READ: ReadDecl = ReadDecl {
    name: "shelf.count",
    label: "l",
    shape: Shape::Scalar,
    filters: &["kind"],
    fields: &[],
    route: ROUTE,
    permission: "shelf:read",
};

#[tokio::test]
async fn off_before_the_right_and_the_right_before_the_filter() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![],
        vec![Box::new(Shelf)],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    let holds = Actor::visitor(vec!["shelf:read".to_owned()]);
    let lacks = Actor::visitor(vec![]);
    let ask = |actor: &Actor, filter: &'static str| {
        may_ask(&READ, &modules, &RolePolicy, actor, [filter].into_iter())
    };
    let switch = async |enabled: bool| {
        let input = json!({"module": "shelf", "enabled": enabled});
        let ctx = Ctx::system(owner.clone());
        commands
            .run(&ctx, "modules.set_enabled", input)
            .await
            .unwrap();
    };

    switch(false).await;
    assert_eq!(ask(&lacks, "nope"), Err(Refused::ModuleOff));

    switch(true).await;
    // Forbidden carries no name: the wrong filter is not looked at.
    assert_eq!(ask(&lacks, "nope"), Err(Refused::Forbidden));
    assert_eq!(ask(&holds, "nope"), Err(Refused::Filter("nope")));
    assert_eq!(ask(&holds, "kind"), Ok(()));
}
