//! A pack may not seed a form that this build cannot accept (issue #22):
//! in a build without the leads module, the professional pack's contact
//! forms would render but never store anything.

use ground_core::{
    config::Config,
    module::{Capabilities, Module},
    site::SiteModule,
};
use ground_server::{
    app::{AppState, build_app_with},
    pack,
};

async fn site_with(modules: Vec<Box<dyn Module>>) -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    };
    let (_app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    (state, dir)
}

#[tokio::test]
async fn pack_with_a_form_for_a_missing_entity_is_refused_before_writing() {
    // No leads module: nothing can accept the professional pack's forms.
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let pro = pack::by_name("professional").unwrap();
    for dry_run in [true, false] {
        let err = pack::apply(&state, &pro, dry_run)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("lead"), "{err}");
        assert!(err.contains("form"), "{err}");
    }
    // Nothing was written: the theme is still unset.
    let (_, version) = state.settings.get("theme").await.unwrap();
    assert_eq!(version, 0);
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn pack_with_forms_applies_when_the_target_exists() {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(ground_modules::all());
    let (state, _d) = site_with(modules).await;
    let pro = pack::by_name("professional").unwrap();
    pack::apply(&state, &pro, false).await.unwrap();
}

#[tokio::test]
async fn karbaft_pack_applies_without_the_leads_module() {
    let (state, _d) = site_with(vec![Box::new(SiteModule)]).await;
    let kb = pack::by_name("karbaft").unwrap();
    let changes = pack::apply(&state, &kb, false).await.unwrap();
    let added: Vec<String> = changes.iter().map(|c| c.to_string()).collect();
    for want in [
        "+ theme theme",
        "+ page home",
        "+ page about",
        "+ page contact",
        "+ post karbaft-goes-live",
    ] {
        assert!(added.iter().any(|a| a == want), "{want} not in {added:?}");
    }
}
