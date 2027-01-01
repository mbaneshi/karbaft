//! One named read: the tools that are out, also a dashboard read.

use karb_core::sdk::{CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
struct Out {
    #[schemars(extend("x-label" = "گیرنده"))]
    who: String,
    #[schemars(extend("x-label" = "تا"))]
    until: String,
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("toolshed.out")
            .rows("loans")
            .of::<Out>()
            .screen("ابزارهای بیرون", "loan:read")
            .load(|read, _| Box::pin(out(read))),
    );
}

async fn out(read: &mut Read) -> Result<Value, CommandError> {
    let all = read
        .records()
        .find("loan", &Find::all())
        .await
        .map_err(|e| CommandError::Other(anyhow::Error::from(e)))?;
    let loans: Vec<Value> = all
        .iter()
        .filter(|l| l["data"]["returned_on"] == "")
        .map(|l| json!({"who": l["data"]["who"], "until": l["data"]["until"]}))
        .collect();
    Ok(json!({ "loans": loans }))
}
