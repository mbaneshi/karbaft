//! `Entity::GOES_WITH`: a record that goes when the record it names goes.

use karb_core::clock::SystemClock;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::sdk::{CommandError, Entity, Value, json, sqlx};
use karb_core::testkit::TestSite;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Case {
    title: String,
}

impl Entity for Case {
    const TYPE: &'static str = "gcase";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const RETENTION_DAYS: Option<u32> = Some(30);
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    #[schemars(extend("x-ref" = "gcase"))]
    case: String,
}

impl Entity for Note {
    const TYPE: &'static str = "gnote";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const GOES_WITH: &[&str] = &["case"];
}

/// A child of the child, in another module.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Mark {
    title: String,
    #[schemars(extend("x-ref" = "gnote"))]
    note: String,
}

impl Entity for Mark {
    const TYPE: &'static str = "gmark";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const GOES_WITH: &[&str] = &["note"];
}

/// Points at a mark and stays: it holds the whole.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Pin {
    title: String,
    #[schemars(extend("x-ref" = "gmark"))]
    mark: String,
}

impl Entity for Pin {
    const TYPE: &'static str = "gpin";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
}

struct Cases;
struct Marks;

impl Module for Cases {
    fn manifest(&self) -> &'static str {
        "id = \"cases\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Case>();
        m.entity::<Note>();
    }
}

impl Module for Marks {
    fn manifest(&self) -> &'static str {
        "id = \"marks\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Mark>();
        m.entity::<Pin>();
    }
}

/// One case with a note with a mark, and a second case with a note.
struct Tree {
    s: TestSite,
    case: String,
    note: String,
    mark: String,
    other: String,
}

async fn tree() -> Tree {
    let s = TestSite::new(vec![Box::new(Cases), Box::new(Marks)]).await;
    let case = s.create("gcase", json!({"title": "a"})).await.unwrap();
    let note = json!({"title": "n", "case": case});
    let note = s.create("gnote", note).await.unwrap();
    let mark = json!({"title": "m", "note": note});
    let mark = s.create("gmark", mark).await.unwrap();
    let second = s.create("gcase", json!({"title": "b"})).await.unwrap();
    let other = json!({"title": "n", "case": second});
    let other = s.create("gnote", other).await.unwrap();
    Tree {
        s,
        case,
        note,
        mark,
        other,
    }
}

impl Tree {
    async fn delete(&self) -> Result<Value, CommandError> {
        let input = json!({"id": self.case, "version": 1});
        self.s.run("gcase.delete", input).await
    }

    async fn left(&self) -> [bool; 4] {
        [
            self.s.get("gcase", &self.case).await.is_some(),
            self.s.get("gnote", &self.note).await.is_some(),
            self.s.get("gmark", &self.mark).await.is_some(),
            self.s.get("gnote", &self.other).await.is_some(),
        ]
    }

    async fn said(&self, id: &str) -> Vec<String> {
        let all = self.s.events(id).await.into_iter();
        all.map(|(event, _)| event).collect()
    }
}

#[tokio::test]
async fn a_delete_takes_what_goes_with_it_each_with_its_event() {
    let t = tree().await;
    t.delete().await.unwrap();
    assert_eq!(t.left().await, [false, false, false, true]);
    for (id, event) in [
        (&t.case, "gcase.deleted"),
        (&t.note, "gnote.deleted"),
        (&t.mark, "gmark.deleted"),
    ] {
        assert_eq!(t.said(id).await.last().unwrap(), event);
    }
}

#[tokio::test]
async fn a_record_that_is_pointed_at_holds_the_whole_back() {
    let t = tree().await;
    let pin = json!({"title": "p", "mark": t.mark});
    t.s.create("gpin", pin).await.unwrap();
    let got = t.delete().await;
    assert!(
        matches!(got, Err(CommandError::EntityReferenced { ref by, .. }) if by == "gpin"),
        "{got:?}"
    );
    assert_eq!(t.left().await, [true; 4]);
    assert_eq!(t.said(&t.note).await, ["gnote.created"]);
}

#[tokio::test]
async fn a_database_error_on_the_way_leaves_everything() {
    let t = tree().await;
    let no = "CREATE TRIGGER no_mark BEFORE DELETE ON marks_gmark
              BEGIN SELECT RAISE(ABORT, 'disk'); END";
    sqlx::query(no).execute(t.s.pool()).await.unwrap();
    assert!(t.delete().await.is_err());
    assert_eq!(t.left().await, [true; 4]);
    assert_eq!(t.said(&t.case).await, ["gcase.created"]);
    assert_eq!(t.said(&t.note).await, ["gnote.created"]);
}

#[tokio::test]
async fn it_goes_with_its_module_switched_off() {
    let t = tree().await;
    t.s.set_enabled("marks", false).await;
    t.delete().await.unwrap();
    assert_eq!(t.left().await, [false, false, false, true]);
}

#[tokio::test]
async fn an_erasure_and_the_retention_sweep_take_it_without_its_values() {
    for verb in ["erased", "purged"] {
        let t = tree().await;
        if verb == "erased" {
            let input = json!({"id": t.case});
            t.s.run("gcase.erase", input).await.unwrap();
        } else {
            let old = "UPDATE cases_gcase SET created_at = '2000-01-01T00:00:00.000Z'
                       WHERE id = ?";
            sqlx::query(old)
                .bind(&t.case)
                .execute(t.s.pool())
                .await
                .unwrap();
            let defs = [t.s.def("gcase")];
            karb_core::retention::sweep(t.s.pool(), &defs, Arc::new(SystemClock))
                .await
                .unwrap();
        }
        assert_eq!(t.left().await, [false, false, false, true], "{verb}");
        for (id, type_) in [(&t.note, "gnote"), (&t.mark, "gmark")] {
            let last = t.s.events(id).await.pop().unwrap();
            assert_eq!(last, (format!("{type_}.{verb}"), None));
        }
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Loose {
    title: String,
}

impl Entity for Loose {
    const TYPE: &'static str = "gloose";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const GOES_WITH: &[&str] = &["title"];
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Own {
    title: String,
    #[serde(default)]
    #[schemars(extend("x-ref" = "gown"))]
    above: Option<String>,
}

impl Entity for Own {
    const TYPE: &'static str = "gown";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const GOES_WITH: &[&str] = &["above"];
}

struct Wrong<E>(std::marker::PhantomData<fn() -> E>);

impl<E: Entity> Module for Wrong<E> {
    fn manifest(&self) -> &'static str {
        "id = \"wrong\"\nlabel = \"x\"\nversion = \"0.1.0\"\nkernel = \"^0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<E>();
    }
}

async fn refused<E: Entity>() -> String {
    let wrong: Wrong<E> = Wrong(std::marker::PhantomData);
    match TestSite::try_new(vec![Box::new(wrong)]).await {
        Ok(_) => "started".to_owned(),
        Err(e) => format!("{e:#}"),
    }
}

#[tokio::test]
async fn a_name_that_is_no_reference_and_a_circle_refuse_to_start() {
    let loose = refused::<Loose>().await;
    assert!(loose.contains("not an x-ref field"), "{loose}");
    let own = refused::<Own>().await;
    assert!(own.contains("leads back"), "{own}");
}
