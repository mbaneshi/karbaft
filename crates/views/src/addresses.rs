//! `/v1/views` and `/v1/reads/{name}`: the views' Definitions and the dashboard
//! reads, for any signed-in person. Descriptions, and the modules' reads as the
//! person asking may have them.

use karb_core::sdk::{
    Address, Answer, Module, ModuleBuilder, Refuse, Request, Who, async_trait, json,
};
use karb_core::view;

/// The dashboard's views: a shared program, always built in, with no switch.
pub struct Views;

impl Module for Views {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(List);
        m.address(ScreenRead);
    }
}

/// `{views, reads}`: every view Definition and every dashboard read; a
/// module's also says how each field of its `parts` is shown.
struct List;

#[async_trait]
impl Address for List {
    fn path(&self) -> &'static str {
        "/v1/views"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut reads = view::reads_json();
        for (name, parts) in req.screens()? {
            for read in reads.iter_mut().filter(|r| r["name"] == name) {
                read["parts"] = parts.clone();
            }
        }
        let body = json!({"views": view::views_json(), "reads": reads});
        Ok(Answer::Data { status: 200, body })
    }
}

/// A module's dashboard read (`NamedRead::screen`).
struct ScreenRead;

#[async_trait]
impl Address for ScreenRead {
    fn path(&self) -> &'static str {
        "/v1/reads/{name}"
    }

    fn who(&self) -> Who {
        Who::Staff
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        match req.screen(req.param("name"), &req.query).await? {
            Some(body) => Ok(Answer::Data { status: 200, body }),
            None => Err(Refuse::Said {
                status: 404,
                code: "source.not_found",
                text: "no such source".to_owned(),
            }),
        }
    }
}
