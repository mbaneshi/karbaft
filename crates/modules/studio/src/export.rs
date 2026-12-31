//! A carousel as files: every page drawn and kept, or none.

use crate::{Brand, Composition, DrawError, RenderError, draw};
use std::future::Future;
use std::sync::Arc;

/// Where an export's pictures go: the site's own files, behind the host.
pub trait Shelf: Sync {
    type Error: Send;

    fn keep(
        &self,
        name: &str,
        png: Vec<u8>,
    ) -> impl Future<Output = Result<Kept, Self::Error>> + Send;

    /// Takes back a file this export kept; false when it is still there.
    fn take_back(&self, id: &str) -> impl Future<Output = bool> + Send;
}

/// A stored picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: String,
    pub filename: String,
    pub size_bytes: Option<u64>,
}

#[derive(Debug)]
pub enum ExportError<E> {
    Draw(DrawError),
    Keep(E),
    /// A page failed and these stored ones could not be taken back.
    Partial(Vec<String>),
}

/// A file name that tells one export from another: the record (the end of
/// its id), its version and the page, counted from 1.
fn filename(id: &str, version: i64, page: u32) -> String {
    let tail: String = id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("carousel-{tail}-v{version}-{:02}.png", page + 1)
}

/// Draws and stores page after page, so one picture is in memory at a time.
/// Each page takes its own turn and keeps it until the page is stored. All or
/// nothing: when a page fails, those already stored are taken back.
pub async fn export<S: Shelf>(
    shelf: &S,
    id: &str,
    version: i64,
    composition: Arc<Composition>,
    brand: Arc<Brand>,
) -> Result<Vec<Kept>, ExportError<S::Error>> {
    let drawn = |e| ExportError::Draw(e);
    let pages = composition.pages_to_draw();
    let pages = pages.map_err(|e| drawn(DrawError::Page(e)))?;
    let mut files: Vec<Kept> = Vec::with_capacity(pages as usize);
    let mut failed = None;
    for page in 0..pages {
        let one = async {
            // Held to the end of this block: the store decodes the PNG.
            let picture = draw(composition.clone(), page, brand.clone()).await;
            let (png, _turn) = picture.map_err(drawn)?;
            let name = filename(id, version, page);
            shelf.keep(&name, png).await.map_err(ExportError::Keep)
        };
        match one.await {
            Ok(kept) => files.push(kept),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    let Some(e) = failed else { return Ok(files) };
    let mut left = Vec::new();
    for file in files {
        if !shelf.take_back(&file.id).await {
            left.push(file.id);
        }
    }
    Err(if left.is_empty() {
        e
    } else {
        ExportError::Partial(left)
    })
}

impl Composition {
    /// How many pages an export draws; with none, the real reason (not paged,
    /// no canvas), else "no page 0".
    pub fn pages_to_draw(&self) -> Result<u32, RenderError> {
        let pages = self.page_count();
        if pages == 0 {
            self.page_look(0)?;
            return Err(RenderError::NoSuchPage { page: 0, pages });
        }
        Ok(pages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Keeps `room` pictures, then refuses; `stuck` cannot be taken back.
    struct Made {
        room: usize,
        stuck: Option<&'static str>,
        held: Mutex<Vec<String>>,
    }

    impl Shelf for Made {
        type Error = &'static str;

        async fn keep(&self, name: &str, png: Vec<u8>) -> Result<Kept, &'static str> {
            let mut held = self.held.lock().unwrap();
            if held.len() == self.room {
                return Err("full");
            }
            held.push(name.to_owned());
            Ok(Kept {
                id: name.to_owned(),
                filename: name.to_owned(),
                size_bytes: Some(png.len() as u64),
            })
        }

        async fn take_back(&self, id: &str) -> bool {
            if self.stuck.is_some_and(|end| id.ends_with(end)) {
                return false;
            }
            self.held.lock().unwrap().retain(|name| name != id);
            true
        }
    }

    async fn run(
        room: usize,
        stuck: Option<&'static str>,
    ) -> (Result<Vec<Kept>, ExportError<&'static str>>, Vec<String>) {
        let canvas = crate::Canvas {
            width: 1080,
            height: 1350,
        };
        let tip = Arc::new(crate::starter_tip("neutral", canvas));
        let shelf = Made {
            room,
            stuck,
            held: Mutex::default(),
        };
        let done = export(&shelf, "a-1234-5678-9", 3, tip, Arc::default()).await;
        (done, shelf.held.into_inner().unwrap())
    }

    #[tokio::test]
    async fn every_page_is_kept_or_none() {
        let (done, held) = run(9, None).await;
        assert_eq!(done.unwrap().len(), 5);
        assert_eq!(held[0], "carousel-23456789-v3-01.png");
        let (done, held) = run(2, None).await;
        assert!(matches!(done, Err(ExportError::Keep("full"))) && held.is_empty());
        // One that cannot be taken back is named.
        let (done, held) = run(2, Some("-01.png")).await;
        let Err(ExportError::Partial(left)) = done else {
            panic!("{done:?}");
        };
        assert_eq!(left, held);
        assert_eq!(left, ["carousel-23456789-v3-01.png"]);
    }
}
