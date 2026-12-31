//! Which module runs a step of which other (`runs` in module.toml): every one,
//! with its reason. A step writes in its owner's tables, so a new line here is
//! read before it is joined.

/// `(runner, step)`.
const RUNS: &[(&str, &str)] = &[
    // The CRM's one outreach path: the message is counted and kept with the
    // booking, the conversation or the lead, or not at all.
    ("appointments", "crm.message.send"),
    // How a contact may be written to, read in the same write as the send.
    ("channels", "crm.contact.reach"),
    ("channels", "crm.message.send"),
    // A follow-up is held back when quiet hours begin before it can go.
    ("leads", "crm.message.check"),
    ("leads", "crm.message.send"),
];

#[test]
fn every_step_a_module_runs_is_listed() {
    let mut now: Vec<(String, String)> = Vec::new();
    for module in karb_modules::all() {
        let manifest: toml::Table = module.manifest().parse().unwrap();
        let id = manifest["id"].as_str().unwrap().to_owned();
        let runs = manifest.get("runs").and_then(|r| r.as_array());
        for step in runs.into_iter().flatten() {
            now.push((id.clone(), step.as_str().unwrap().to_owned()));
        }
    }
    now.sort();
    let listed = RUNS.iter().map(|(m, s)| ((*m).to_owned(), (*s).to_owned()));
    assert_eq!(now, listed.collect::<Vec<_>>());
}
