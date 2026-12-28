use karb_core::{capability::Capabilities, config::Config, module::Module, site::SiteModule, text::Lang};
#[tokio::test]
async fn probe() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let _s = karb_server::app::build_state(Config::minimal(dir.path()), modules, Capabilities::default()).await.unwrap();
    let mut out = String::new();
    for k in std::fs::read_to_string(std::env::var("LITERALS").unwrap()).unwrap().lines() {
        for l in [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt] {
            let v = karb_server::wording::t(l, k);
            if v != "??" { out += &format!("{}\t{k}\t{}\n", l.as_str(), v.replace('\n', "\\n")); }
        }
    }
    std::fs::write(std::env::var("PROBE_OUT").unwrap(), out).unwrap();
}
