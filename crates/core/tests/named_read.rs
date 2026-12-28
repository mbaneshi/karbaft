//! A module's named reads: what is refused at boot, and what a caller may
//! narrow by.

use karb_core::command::Commands;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::named_read::named;
use karb_core::sdk::{Entity, Find, NamedRead};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Thing {
    name: String,
    size: i64,
    tags: Vec<String>,
}

impl Entity for Thing {
    const TYPE: &'static str = "nr_thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "name";
}

struct M(NamedRead);

impl Module for M {
    fn manifest(&self) -> &'static str {
        "id = \"nr\"\nversion = \"0.1.0\"\nlabel = \"nr\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Thing>();
        m.read(self.0.clone());
    }
}

/// The error a module with this read stops the boot with, or nothing.
async fn boot(r: NamedRead) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    ModuleRegistry::build(
        vec![Box::new(M(r))],
        pool,
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .err()
    .map(|e| format!("{e:#}"))
}

fn read(name: &'static str, find: Find) -> NamedRead {
    NamedRead::new(name, "همه", Thing::TYPE, find)
}

#[tokio::test]
async fn a_wrong_read_stops_the_boot() {
    let all = Find::all;
    for (bad, says) in [
        (read("other.list", all()), "the name must be nr."),
        (read("nr", all()), "the name must be nr."),
        (read("nr.", all()), "the name must be nr."),
        (read("nr.Bad name", all()), "the name must be nr."),
        (read("nr.a", all().eq("nope", 1)), "no field"),
        (read("nr.b", all().order_by("nope")), "no field"),
        (read("nr.c", all().order_by("tags")), "no order by"),
        (read("nr.d", all()).narrow_by(&["name", "nope"]), "no field"),
        (
            NamedRead::new("nr.e", "همه", "lead", all()),
            "is not a record of nr",
        ),
    ] {
        let name = bad.name;
        let said = boot(bad).await.unwrap_or_default();
        assert!(said.contains(says), "{name}: {said:?}");
        assert!(named(name).is_none(), "{name} is known all the same");
    }
    // The same again is fine, another under the same name is not.
    assert_eq!(boot(read("nr.f", all())).await, None);
    assert_eq!(boot(read("nr.f", all())).await, None);
    let said = boot(read("nr.f", all().limit(1))).await.unwrap();
    assert!(said.contains("declared differently"), "{said}");
}

#[test]
fn only_a_declared_field_narrows_and_only_to_one_value() {
    let r = read("nr.g", Find::all().gt("size", 1)).narrow_by(&["name"]);
    let ask = |v: Value| r.narrowed(&serde_json::from_value(v).unwrap());
    assert_eq!(ask(json!({})), Ok(r.find.clone()));
    let one = ask(json!({"name": "a"}));
    assert_eq!(one, Ok(Find::all().gt("size", 1).eq("name", "a")));
    for bad in [
        json!({"size": 1}),
        json!({"name": null}),
        json!({"name": ["a"]}),
        json!({"name": {"a": 1}}),
    ] {
        let field = bad.as_object().unwrap().keys().next().unwrap().clone();
        assert_eq!(ask(bad), Err(field));
    }
}
