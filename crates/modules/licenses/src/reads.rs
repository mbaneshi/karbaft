//! What another module may read of the catalogue, by name (journeys builds
//! its roadmap of it).

use karb_core::sdk::{
    CommandError, ModuleBuilder, NamedRead, PageError, PageInput, Read, Value, anyhow, json,
};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("licenses.one")
            .value("licence")
            .gives(&[
                "id",
                "title",
                "sector",
                "issuer",
                "source_url",
                "retrieved_at",
            ])
            .rows("items")
            .gives(&["kind", "seq", "label", "description", "amount"])
            .narrow_by(&["id"])
            .load(|read, asked| Box::pin(one(read, asked))),
    );
    m.named_read(
        NamedRead::new("licenses.finder")
            .value("page")
            .gives(&[
                "q",
                "sector",
                "filtered",
                "total",
                "page",
                "pages",
                "prev_href",
                "next_href",
            ])
            .rows("sectors")
            .gives(&["slug", "name", "count"])
            .rows("licenses")
            .gives(&["id", "title", "issuer", "sector_name"])
            .narrow_by(&["q", "sector", "p"])
            .load(|read, asked| Box::pin(finder(read, asked))),
    );
    m.named_read(
        NamedRead::new("licenses.catalogue")
            .value("catalogue")
            .gives(&["filled"])
            .load(|read, _| Box::pin(catalogue(read))),
    );
}

fn failed(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// One licence and its items in `(kind, seq)` order.
async fn one(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let Some(l) = crate::items(read, id).await.map_err(failed)? else {
        return Ok(json!({"licence": null, "items": []}));
    };
    let items: Vec<Value> = l
        .items
        .into_iter()
        .map(|i| {
            json!({"kind": i.kind, "seq": i.seq, "label": i.label,
                   "description": i.description, "amount": i.amount})
        })
        .collect();
    Ok(json!({
        "licence": {"id": l.id, "title": l.title, "sector": l.sector, "issuer": l.issuer,
                    "source_url": l.source_url, "retrieved_at": l.retrieved_at},
        "items": items,
    }))
}

/// The public finder's own answer. No page: the catalogue is empty and
/// nothing was searched, or the page asked for is past the last.
async fn finder(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let mut input = PageInput::default();
    for (key, v) in asked.as_object().into_iter().flatten() {
        if let Some(v) = v.as_str() {
            input.query.insert(key.clone(), v.to_owned());
        }
    }
    match crate::list_page(read, input).await {
        Ok(found) => Ok(json!({
            "page": found, "sectors": found["sectors"], "licenses": found["licenses"],
        })),
        Err(PageError::NotFound) => Ok(json!({"page": null, "sectors": [], "licenses": []})),
        Err(PageError::Failed(e)) => Err(failed(e)),
    }
}

async fn catalogue(read: &mut Read) -> Result<Value, CommandError> {
    let filled = crate::has_licences(read).await.map_err(failed)?;
    Ok(json!({"catalogue": {"filled": filled}}))
}
