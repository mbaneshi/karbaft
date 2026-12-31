//! A public page, as an address.

use super::{Address, Answer, Refuse, Request, Who};
use crate::public_page::{PageError, PageInput, PublicPage};
use async_trait::async_trait;

/// A module's public page is an address for anyone.
#[async_trait]
impl Address for PublicPage {
    fn path(&self) -> &'static str {
        self.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(self)
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let input = PageInput {
            params: req.params,
            query: req.query,
        };
        let data = (self.load)(&mut read, input).await.map_err(|e| match e {
            PageError::NotFound => Refuse::NotFound,
            PageError::Failed(e) => Refuse::Failed(e.to_string()),
        })?;
        Ok(Answer::Published {
            template: self.template,
            data,
        })
    }
}
