//! The ready roles a full build writes at start are the ones in
//! `ready_roles.txt`, right by right.

#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

mod ready_list;

use karb_core::{config::Config, module::Module};
use karb_server::app::build_app_with;
use std::collections::BTreeSet;

#[tokio::test]
async fn the_ready_roles_are_the_listed_ones() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = karb_modules::all();
    let (_, state) = build_app_with(Config::minimal(dir.path()), modules, Default::default())
        .await
        .unwrap();
    for name in ["secretary", "orders", "writer"] {
        let held: String = sqlx::query_scalar("SELECT perms FROM roles WHERE name = ?")
            .bind(name)
            .fetch_one(&state.pool)
            .await
            .unwrap();
        let held: BTreeSet<String> = serde_json::from_str(&held).unwrap();
        let listed = ready_list::role(name)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert_eq!(held, listed, "{name}");
    }
}
