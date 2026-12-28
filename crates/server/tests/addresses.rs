//! The addresses that may write on a GET or send a caller to another site are
//! listed here; a new one is read before it is added.

use karb_core::config::Config;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::build_app_with;

#[tokio::test]
async fn who_may_write_on_a_get_or_leave_the_site() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(Config::minimal(dir.path()), modules, Default::default())
        .await
        .unwrap();
    let all = state.modules.addresses();
    let writes: Vec<(String, &[&str])> = all
        .iter()
        .filter(|(_, a)| !a.writes_on_get.is_empty())
        .map(|(_, a)| (a.path.to_owned(), a.writes_on_get))
        .collect();
    let demo: &[&str] = &["crm.demo_link.open"];
    assert_eq!(writes, [("/d/{tag}".to_owned(), demo)]);
    let leaves: Vec<String> = all
        .iter()
        .filter(|(_, a)| a.leaves_site)
        .map(|(_, a)| a.path.to_owned())
        .collect();
    assert_eq!(leaves, ["/d/{tag}"]);
}
