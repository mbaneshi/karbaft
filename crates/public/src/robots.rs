//! `/robots.txt`: what a search engine may read, and where the sitemap is.

use crate::url;
use karb_core::sdk::{Address, Answer, Refuse, Request, Who, async_trait};

pub(crate) struct Robots;

#[async_trait]
impl Address for Robots {
    fn path(&self) -> &'static str {
        "/robots.txt"
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let sitemap = url(&req.address, "sitemap.xml");
        Ok(Answer::Text {
            content_type: "text/plain",
            body: format!(
                "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /v1/\nDisallow: /f/\n\nSitemap: {sitemap}\n"
            ),
        })
    }
}
