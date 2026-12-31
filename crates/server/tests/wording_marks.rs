//! Every word of the public site names the same `{values}` in all four
//! languages: a `{name}` one language lacks is a customer's name missing from
//! a sentence or a text message.

use karb_core::capability::Capabilities;
use karb_core::config::Config;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_core::text::Lang;
use karb_server::app::build_state;
use karb_server::wording::t;
use std::collections::{BTreeMap, BTreeSet};

/// The keys as the source has them: the server's match arms and Portuguese table, and the modules' tables.
fn keys_in_source() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for line in include_str!("../../words/src/wording.rs").lines() {
        let line = line.trim_start();
        if let Some((key, _)) = line.strip_prefix('"').and_then(|l| l.split_once("\" => ")) {
            keys.insert(key.to_owned());
        }
    }
    for source in [
        include_str!("../../words/src/wording_pt.rs"),
        include_str!("../../modules/shop/src/pages.rs"),
        include_str!("../../modules/shop/src/order_pages.rs"),
        include_str!("../../modules/appointments/src/block.rs"),
    ] {
        for part in source.split("(\n").flat_map(|p| p.split('(')).skip(1) {
            let part = part.trim_start();
            let Some(rest) = part.strip_prefix('"') else {
                continue;
            };
            let Some((key, after)) = rest.split_once('"') else {
                continue;
            };
            let after = after.trim_start();
            let is_key = key.contains('.') || key.starts_with("bk_");
            if is_key
                && key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
                && after.starts_with(',')
            {
                keys.insert(key.to_owned());
            }
        }
    }
    keys
}

/// The words that never had Arabic: the owner's notices and one dashboard
/// line. A closed list: any other word with Persian has Arabic.
const WITHOUT_ARABIC: &[&str] = &[
    "appointments.owner.today",
    "leads.owner.unanswered",
    "licenses.not_loaded",
    "shop.owner.new_requests",
    "shop.owner.requests",
    "work.owner.late",
    "work.owner.tasks",
    "work.owner.today",
];

fn marks(text: &str) -> Vec<&str> {
    let mut marks: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}'))
        .map(|(name, _)| name)
        .collect();
    marks.sort_unstable();
    marks
}

#[tokio::test]
async fn every_word_has_the_same_marks_in_every_language() {
    // Built once, so every module has registered its wording.
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let _state = build_state(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    // The source's keys, and every word a module registered.
    let mut keys = keys_in_source();
    let mut listed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for table in karb_core::wording::tables() {
        for (code, texts) in table {
            for (key, _) in *texts {
                keys.insert((*key).to_owned());
                listed.entry(*key).or_default().push(*code);
            }
        }
    }
    // A module's word with Persian keeps its Arabic: without it the Arabic page
    // shows English and nothing says so.
    let no_arabic: Vec<&str> = listed
        .iter()
        .filter(|(key, codes)| {
            codes.contains(&"fa") && !codes.contains(&"ar") && !WITHOUT_ARABIC.contains(key)
        })
        .map(|(key, _)| *key)
        .collect();
    assert!(no_arabic.is_empty(), "no Arabic for {no_arabic:?}");
    let (mut wrong, mut marked) = (Vec::new(), 0);
    for key in &keys {
        let fa = marks(t(Lang::Fa, key));
        marked += usize::from(!fa.is_empty());
        for lang in [Lang::Ar, Lang::En, Lang::Pt] {
            let other = marks(t(lang, key));
            if other != fa {
                wrong.push(format!("{key}: fa {fa:?}, {} {other:?}", lang.as_str()));
            }
        }
    }
    // A walk that finds nothing would pass.
    assert!(
        keys.len() > 150 && marked > 0,
        "{} keys, {marked} marked",
        keys.len()
    );
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
