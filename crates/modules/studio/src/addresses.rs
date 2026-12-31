//! The studio's pictures over HTTP (#617), under `/v1/studio`:
//!
//! | Route | |
//! |---|---|
//! | `GET /compositions/{id}/pages/{page}/preview` | one page of the stored composition as a PNG; `304` while the browser holds the same picture |
//! | `GET /templates/tip/starter` | `{trade, document}` of a new five-page `tip` carousel; writes nothing |
//! | `POST /compositions/{id}/export` | runs `studio_composition.export`: every page stored as a file |
//!
//! **One picture.** Both ways draw through `PageRenderer`, so an exported page
//! is the page the preview showed, and both wait for the one [`DrawQueue`].
//! **Template pages** take the site's name, address, logo, fonts and colours
//! as they are when drawn; they are not stored in the composition.
//! **Who:** the preview needs `studio_composition:read`; the export needs
//! `studio_composition:write`, and `storage:write` where it keeps a file.
//! **Log:** `studio_composition.exported` with the version and the number of
//! pages; no title and no text.
//!
//! [`DrawQueue`]: crate::DrawQueue

use crate::{
    Brand, Composition, DrawError, ExportError, Kept, LOGO_BYTES, RenderError, Shelf, SiteLook,
    TYPE, draw, export, small_logo, starter_for,
};
use karb_core::sdk::{
    Address, Answer, Audit, Autonomy, Command, CommandError, Ctx, Db, Method, Read, Refuse,
    Request, Value, Who, anyhow, async_trait, json,
};
use karb_theme::settings::{FaceId, ThemeSettings};
use karb_theme::{Mode, scale};
use schemars::JsonSchema;
use serde::Deserialize;
use std::sync::Arc;

/// A refusal with the studio's or the files' own code, on its way out of the
/// command to the address that answers with it.
#[derive(Debug)]
struct Said {
    status: u16,
    code: &'static str,
    text: String,
}

impl std::fmt::Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.text)
    }
}

impl std::error::Error for Said {}

fn said(status: u16, code: &'static str, text: impl Into<String>) -> CommandError {
    let text = text.into();
    CommandError::Other(anyhow::Error::new(Said { status, code, text }))
}

fn refused(e: CommandError) -> Refuse {
    match e {
        CommandError::Other(e) => match e.downcast::<Said>() {
            Ok(Said { status, code, text }) => Refuse::Said { status, code, text },
            Err(e) => Refuse::Command(CommandError::Other(e)),
        },
        e => Refuse::Command(e),
    }
}

fn not_drawn(e: RenderError) -> CommandError {
    let status = match e {
        RenderError::NoSuchPage { .. } => 404,
        RenderError::Engine(_) => return anyhow::Error::new(e).context("studio render").into(),
        _ => 422,
    };
    said(status, e.code(), e.to_string())
}

fn no_picture(e: DrawError) -> CommandError {
    match e {
        DrawError::Busy => said(429, "server.busy", "the server is busy; try again"),
        DrawError::Page(e) => not_drawn(e),
        DrawError::Failed(e) => anyhow::anyhow!(e).into(),
    }
}

/// The stored composition and its version.
fn stored(row: Option<Value>) -> Result<(Composition, i64), CommandError> {
    let row = row.ok_or(CommandError::EntityNotFound)?;
    let document = serde_json::from_value(row["data"]["document"].clone());
    let document = document.map_err(|_| anyhow::anyhow!("stored composition does not parse"))?;
    Ok((document, row["version"].as_i64().unwrap_or_default()))
}

/// `https://shop.example:8443/x` is `shop.example`.
fn host(address: &str) -> &str {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

/// The site's look without its logo, and the logo's id. The colours come from
/// the same derivation the public pages use, in its light mode.
async fn look(read: &mut Read) -> Result<(Brand, Option<String>), CommandError> {
    let site = read.site().await?;
    let found = read.ask("pages.look", json!({})).await?.unwrap_or_default();
    let theme = found["theme"]["json"].as_str();
    let theme: ThemeSettings = theme
        .and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default();
    let pair = &scale::data().type_pairs[&scale::row_id(theme.type_pair)];
    let derived = theme.derive_or_default();
    let tokens = &derived.modes[&Mode::Light];
    let (heading, body) = (theme.heading_face.as_ref(), theme.body_face.as_ref());
    let look = SiteLook {
        name: site.name.unwrap_or_else(|| Brand::default().name),
        address: host(site.address.as_deref().unwrap_or_default()).to_owned(),
        logo: None,
        heading: heading.map_or(pair.heading.as_str(), FaceId::as_str),
        body: body.map_or(pair.body.as_str(), FaceId::as_str),
        weight: pair.weight.as_str(),
    };
    let brand = Brand::of_site(look, |name| tokens.colors[name].to_string());
    Ok((brand, site.logo))
}

fn no_logo() -> CommandError {
    let text = "the site's logo cannot be read as a picture";
    said(422, "studio.render.logo", text)
}

/// `bytes` as the logo a template page draws.
async fn with_logo(mut brand: Brand, bytes: Vec<u8>) -> Result<Brand, CommandError> {
    let small = tokio::task::spawn_blocking(move || small_logo(bytes)).await;
    let small = small.map_err(anyhow::Error::from)?;
    brand.logo = Some(small.ok_or_else(no_logo)?);
    Ok(brand)
}

pub(crate) struct Preview;

impl Preview {
    async fn page(req: &Request) -> Result<Answer, CommandError> {
        let not_found = || CommandError::EntityNotFound;
        let page: u32 = req.param("page").parse().map_err(|_| not_found())?;
        let mut read = req.read().await?;
        let row = read.records().get(TYPE, req.param("id")).await?;
        let (composition, _) = stored(row)?;
        let mut brand = Brand::default();
        if composition.uses_template() {
            let (look, logo) = look(&mut read).await?;
            brand = match logo {
                None => look,
                Some(id) => {
                    let bytes = req.picture(&id, LOGO_BYTES).await;
                    with_logo(look, bytes.map_err(|_| no_logo())?).await?
                }
            };
        }
        drop(read);
        let tag = composition.page_tag(page, &brand).map_err(not_drawn)?;
        if req.holds(&tag) {
            return Ok(Answer::Held(tag));
        }
        let picture = draw(Arc::new(composition), page, Arc::new(brand)).await;
        let (bytes, _) = picture.map_err(no_picture)?;
        let content_type = "image/png";
        Ok(Answer::Picture {
            content_type,
            bytes,
            tag,
        })
    }
}

#[async_trait]
impl Address for Preview {
    fn path(&self) -> &'static str {
        "/v1/studio/compositions/{id}/pages/{page}/preview"
    }
    fn who(&self) -> Who {
        Who::Person(&["studio_composition:read"])
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        Preview::page(&req).await.map_err(refused)
    }
}

/// A new carousel with the example for the trade of the industry pack this
/// site was set up with. The caller creates the record.
pub(crate) struct Starter;

#[async_trait]
impl Address for Starter {
    fn path(&self) -> &'static str {
        "/v1/studio/templates/tip/starter"
    }
    fn who(&self) -> Who {
        Who::Person(&["studio_composition:write"])
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        // The story size (1080 by 1920) instead of the post (1080 by 1350).
        let story = match req.query.get("story").map(String::as_str) {
            None | Some("false") => false,
            Some("true") => true,
            Some(_) => {
                let text = "story is true or false".to_owned();
                let (status, code) = (400, "studio.starter.story");
                return Err(Refuse::Said { status, code, text });
            }
        };
        let mut read = req.read().await?;
        let packs = read.ask("kernel.packs", json!({})).await?;
        let packs = packs.unwrap_or_default()["ids"].take();
        let packs: Vec<String> = serde_json::from_value(packs).unwrap_or_default();
        Ok(Answer::Data {
            status: 200,
            body: starter_for(&packs, story),
        })
    }
}

/// The address the dashboard sends an export to.
pub(crate) struct ExportNow;

#[async_trait]
impl Address for ExportNow {
    fn path(&self) -> &'static str {
        "/v1/studio/compositions/{id}/export"
    }
    fn who(&self) -> Who {
        Who::Person(&["studio_composition:write"])
    }
    fn method(&self) -> Method {
        Method::Post
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let input = json!({ "id": req.param("id") });
        let body = req.run(Export::NAME, input).await.map_err(refused)?;
        Ok(Answer::Data { status: 200, body })
    }
}

/// `studio_composition.export`: every page as a file of the site, or none.
pub(crate) struct Export {
    pub(crate) db: Db,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportInput {
    id: String,
}

#[async_trait]
impl Command for Export {
    const NAME: &'static str = "studio_composition.export";
    const DESCRIPTION: &'static str = "Store every page of a composition (a carousel) as a PNG \
        file of the site. Either every page is stored or none.";
    const PERMISSION: &'static str = "studio_composition:write";
    /// A person's: it fills the site's storage.
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ExportInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ExportInput) -> Result<Value, CommandError> {
        // Before anything is read or drawn for whoever may not keep a file.
        if !ctx.actor.can("storage:write") {
            let reason = "missing permission storage:write".to_owned();
            return Err(CommandError::Forbidden { reason });
        }
        let id = input.id;
        let (composition, version) = stored(self.db.get(TYPE, &id).await?)?;
        composition.pages_to_draw().map_err(not_drawn)?;
        let files = self.db.files()?;
        // Read once, so every page of one export has the same look.
        let mut brand = Brand::default();
        if composition.uses_template() {
            let (look, logo) = look(&mut self.db.read().await?).await?;
            brand = match logo {
                None => look,
                Some(id) => {
                    let bytes = files.picture(&id, LOGO_BYTES).await;
                    with_logo(look, bytes.map_err(|_| no_logo())?).await?
                }
            };
        }
        let files = tokio::sync::Mutex::new(files);
        let files = &files;
        let shelf = Shelf {
            keep: |name: String, png| async move {
                let kept = files.lock().await.keep(ctx, &name, "image/png", png).await;
                let kept = kept.map_err(|e| said(e.status, e.code, e.text))?;
                Ok(Kept {
                    id: kept.id,
                    filename: kept.name,
                    size_bytes: Some(kept.size),
                })
            },
            take_back: |id: String| async move { files.lock().await.take_back(ctx, &id).await.is_ok() },
        };
        let composition = Arc::new(composition);
        let kept = export(&shelf, &id, version, composition, Arc::new(brand)).await;
        let kept = kept.map_err(|e| match e {
            ExportError::Draw(e) => no_picture(e),
            ExportError::Keep(e) => e,
            ExportError::Partial(left) => partial(&left),
        })?;
        if let Err(e) = self.log(ctx, &id, version, kept.len()).await {
            // An export that is not in the log did not happen.
            let mut left = Vec::new();
            for file in kept {
                if !(shelf.take_back)(file.id.clone()).await {
                    left.push(file.id);
                }
            }
            return Err(if left.is_empty() { e } else { partial(&left) });
        }
        let files: Vec<Value> = (kept.iter().enumerate())
            .map(|(page, f)| {
                json!({
                    "id": f.id, "page": page, "filename": f.filename, "size_bytes": f.size_bytes,
                })
            })
            .collect();
        Ok(json!({ "id": id, "version": version, "files": files }))
    }
}

/// The caller must know what is still in storage: ids, nothing else.
fn partial(left: &[String]) -> CommandError {
    let left = left.join(", ");
    let text = format!("the export failed and these stored files could not be removed: {left}");
    said(500, "studio.export.partial", text)
}

impl Export {
    /// The export's event. The write lock is taken only now: nothing is drawn
    /// while it is held.
    async fn log(
        &self,
        ctx: &Ctx,
        id: &str,
        version: i64,
        pages: usize,
    ) -> Result<(), CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let event = Audit {
            entity_type: TYPE,
            entity_id: id,
            event: "studio_composition.exported",
            changed: &["version", "pages"],
        };
        let after = json!({ "version": version, "pages": pages });
        tx.audit_values(ctx, event, None, Some(after), &[]).await?;
        tx.commit().await
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_page_names_the_sites_host_alone() {
        for (address, host) in [
            ("https://shop.example", "shop.example"),
            ("https://shop.example:8443/a?b#c", "shop.example"),
            ("http://127.0.0.1:8080/", "127.0.0.1"),
            ("", ""),
        ] {
            assert_eq!(super::host(address), host);
        }
    }
}
