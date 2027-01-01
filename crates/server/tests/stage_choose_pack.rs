//! A pack that uses the `stage` block with `choose` applies like any other: its dry run
//! lists what the apply then adds, and a second apply adds nothing.

use karb_core::{
    config::Config,
    module::{Capabilities, Module},
};
use karb_server::{
    app::build_app_with,
    pack::{self, PackChange, PackVars},
};
use karb_site::SiteModule;
use std::path::Path;

#[tokio::test]
async fn a_pack_with_a_choosing_stage_applies_and_its_dry_run_lists_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stage-choose");
    let p = pack::from_path(&from).unwrap();
    let vars = PackVars::default();

    let preview = pack::apply(&state, &p, &vars, true).await.unwrap();
    let home = PackChange::Added {
        kind: "page".into(),
        slug: "home".into(),
    };
    assert!(preview.contains(&home), "{preview:?}");
    let first = pack::apply(&state, &p, &vars, false).await.unwrap();
    assert_eq!(preview, first, "the dry run reports what the apply does");
    let second = pack::apply(&state, &p, &vars, false).await.unwrap();
    assert!(
        !second.iter().any(|c| matches!(c, PackChange::Added { .. })),
        "{second:?}"
    );
}
