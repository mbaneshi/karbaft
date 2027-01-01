//! The addresses of the files service. It registers as a shared program:
//! always built in, with no switch.

use crate::{Storage, StorageError};
use karb_core::capability::files::FilesRefused;
use karb_core::sdk::{Address, Answer, Module, ModuleBuilder, Refuse, Request, Who, async_trait};

pub struct Files {
    pub storage: Storage,
}

impl Module for Files {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Media(self.storage.clone()));
    }
}

fn refused(e: StorageError) -> Refuse {
    let FilesRefused { status, code, text } = e.into();
    Refuse::Said { status, code, text }
}

/// How long a browser, or anyone on the way, keeps where a picture is. Less
/// than the address it leads to holds.
const MEDIA_SECONDS: u32 = 300;

/// `GET /media/{id}?w=640`: site media, led to the closest variant (WebP, or
/// JPEG for photos; see `karb_media`), default 1280 wide.
struct Media(Storage);

#[async_trait]
impl Address for Media {
    fn path(&self) -> &'static str {
        "/media/{id}"
    }

    /// As a visitor, not as [`Who::Anyone`]: a picture that is not there asks
    /// no old address and is no page.
    fn who(&self) -> Who {
        Who::Visitor("storage:media")
    }

    fn leaves_site(&self) -> bool {
        true
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let width = match req.query.get("w") {
            None => 1280,
            Some(w) => w.parse().map_err(|_| Refuse::Said {
                status: 400,
                code: "storage.invalid",
                text: "w is a number".to_owned(),
            })?,
        };
        let id = req.param("id");
        let url = self.0.media_url(id, width.min(4096), req.now()).await;
        Ok(Answer::Leave {
            to: url.map_err(refused)?.url,
            keep: Some(MEDIA_SECONDS),
        })
    }
}
