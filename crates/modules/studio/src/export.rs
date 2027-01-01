//! A carousel as files: every page drawn and kept, or none.

use crate::{Brand, Composition, DrawError, RenderError, draw};
use std::future::Future;
use std::sync::Arc;

/// Where an export's pictures go: the site's own files, behind the host. Two
/// functions, so that nobody has to name what holds the files.
pub struct Shelf<K, T> {
    /// Keeps a picture under a file name.
    pub keep: K,
    /// Takes back a file this export kept, by its id; false when it is still
    /// there.
    pub take_back: T,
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
pub async fn export<K, T, F, G, E>(
    shelf: &Shelf<K, T>,
    id: &str,
    version: i64,
    composition: Arc<Composition>,
    brand: Arc<Brand>,
) -> Result<Vec<Kept>, ExportError<E>>
where
    K: Fn(String, Vec<u8>) -> F,
    F: Future<Output = Result<Kept, E>>,
    T: Fn(String) -> G,
    G: Future<Output = bool>,
{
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
            (shelf.keep)(name, png).await.map_err(ExportError::Keep)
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
        if !(shelf.take_back)(file.id.clone()).await {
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

    /// A shelf that keeps `room` pictures, then refuses; the one ending in
    /// `stuck` cannot be taken back.
    async fn run(
        room: usize,
        stuck: Option<&'static str>,
    ) -> (Result<Vec<Kept>, ExportError<&'static str>>, Vec<String>) {
        let canvas = crate::Canvas {
            width: 1080,
            height: 1350,
        };
        let tip = Arc::new(crate::starter_tip("neutral", canvas));
        let held = Mutex::new(Vec::<String>::new());
        let shelf = Shelf {
            keep: |name: String, png: Vec<u8>| {
                let held = &held;
                async move {
                    let mut held = held.lock().unwrap();
                    if held.len() == room {
                        return Err("full");
                    }
                    held.push(name.clone());
                    Ok(Kept {
                        id: name.clone(),
                        filename: name,
                        size_bytes: Some(png.len() as u64),
                    })
                }
            },
            take_back: |id: String| {
                let held = &held;
                async move {
                    let goes = !stuck.is_some_and(|end| id.ends_with(end));
                    held.lock().unwrap().retain(|name| !goes || *name != id);
                    goes
                }
            },
        };
        let done = export(&shelf, "a-1234-5678-9", 3, tip, Arc::default()).await;
        (done, held.into_inner().unwrap())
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
