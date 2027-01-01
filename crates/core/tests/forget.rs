//! `Tx::forget`: the update that empties personal fields and leaves the row.

use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::module_db::Db;
use karb_core::sdk::Entity;
use karb_core::testkit::TestSite;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Leaf {
    name: String,
}

impl Entity for Leaf {
    const TYPE: &'static str = "leaf";
    const LABEL: &'static str = "l";
    const LABEL_PLURAL: &'static str = "l";
    const TITLE_FIELD: &'static str = "name";
    const VERSIONED: bool = true;
}

struct Forget(Db);

#[async_trait::async_trait]
impl Command for Forget {
    const NAME: &'static str = "leaves.forget";
    const DESCRIPTION: &'static str = "Empties a leaf's name.";
    const PERMISSION: &'static str = "leaf:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let id = input["id"].as_str().unwrap_or_default();
        let mut tx = self.0.write(Self::NAME).await?;
        tx.forget(ctx, Leaf::TYPE, id, json!({"name": "-"}), 2)
            .await?;
        tx.commit().await?;
        Ok(Value::Null)
    }
}

struct Seen(Db);

#[async_trait::async_trait]
impl Command for Seen {
    const NAME: &'static str = "leaves.seen";
    const DESCRIPTION: &'static str = "A leaf as the module reads it.";
    const PERMISSION: &'static str = "leaf:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, input: Value) -> Result<Value, CommandError> {
        let id = input["id"].as_str().unwrap_or_default();
        let mut tx = self.0.write(Self::NAME).await?;
        let row = tx.records().get(Leaf::TYPE, id).await?;
        Ok(row.unwrap_or_default())
    }
}

struct Leaves;

impl Module for Leaves {
    fn manifest(&self) -> &'static str {
        "id = \"leaves\"\nversion = \"0.1.0\"\nlabel = \"l\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Leaf>();
        m.command_with(Forget);
        m.command_with(Seen);
    }
}

#[tokio::test]
async fn neither_the_row_nor_an_earlier_version_keeps_anything() {
    let s = TestSite::new(vec![Box::new(Leaves)]).await;
    let id = s.create("leaf", json!({"name": "mark-a"})).await.unwrap();
    let input = json!({"id": id, "data": {"name": "mark-b"}, "version": 1});
    s.run("leaf.update", input).await.unwrap();
    sqlx::query("UPDATE leaves_leaf SET data = json_set(data, '$.later', 'mark-c') WHERE id = ?")
        .bind(&id)
        .execute(s.pool())
        .await
        .unwrap();

    s.run("leaves.forget", json!({"id": id})).await.unwrap();

    let held: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM leaves_leaf WHERE instr(data, 'mark-'))
              + (SELECT COUNT(*) FROM document_version WHERE instr(body, 'mark-'))
              + (SELECT COUNT(*) FROM event_log
                 WHERE instr(concat(before, after, changed), 'mark-'))",
    )
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert_eq!(held, 0);
}

#[tokio::test]
async fn a_module_reads_only_the_keys_its_type_has() {
    let s = TestSite::new(vec![Box::new(Leaves)]).await;
    let id = s.create("leaf", json!({"name": "a"})).await.unwrap();
    sqlx::query("UPDATE leaves_leaf SET data = json_set(data, '$.later', 'x')")
        .execute(s.pool())
        .await
        .unwrap();
    let seen = s.run("leaves.seen", json!({"id": id})).await.unwrap();
    assert_eq!(seen["data"], json!({"name": "a"}));
}

fn callers(dir: &Path, root: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            callers(&path, root, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let code: String = text.split_whitespace().collect();
            for _ in code.matches("tx.forget(") {
                out.push(path.strip_prefix(root).unwrap().display().to_string());
            }
        }
    }
}

/// Who calls it, in every crate. The day a versioned record is to be erased
/// with `forget` (its earlier versions go with it), the founder is asked
/// before the caller is added here.
#[test]
fn every_caller_of_forget_is_listed() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut got = Vec::new();
    callers(crates, crates, &mut got);
    got.retain(|f| !f.contains("/tests/"));
    got.sort();
    assert_eq!(
        got,
        [
            "modules/charges/src/records.rs",
            "modules/shop/src/order_commands.rs",
            "modules/shop/src/order_commands.rs",
        ]
    );
}

/// The commands named `*.retention` and `*.erase` empty or delete: none calls
/// `update`, which keeps the keys a type does not have. It reads the command's
/// own block, not the functions it calls.
fn erasing_blocks(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") && !path.ends_with("target") {
                erasing_blocks(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            for block in text.split("\nimpl Command for ").skip(1) {
                let block = block.split("\n}\n").next().unwrap_or(block);
                let Some(name) = block.split("const NAME: &'static str = \"").nth(1) else {
                    continue;
                };
                let name = name.split('"').next().unwrap_or_default();
                if name.ends_with(".retention") || name.ends_with(".erase") {
                    out.push((name.to_owned(), block.split_whitespace().collect()));
                }
            }
        }
    }
}

#[test]
fn no_erasing_command_writes_with_update() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut blocks = Vec::new();
    erasing_blocks(crates, &mut blocks);
    assert!(blocks.len() >= 4, "the commands are found");
    let wrong: Vec<&str> = blocks
        .iter()
        .filter(|(_, code)| code.contains(".update("))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(wrong.is_empty(), "use forget: {wrong:?}");
}
