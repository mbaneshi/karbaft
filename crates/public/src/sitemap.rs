//! The text of `/sitemap.xml`.

use crate::xml::escape;
use std::fmt::Write;

pub fn sitemap_xml(entries: Vec<(String, String)>) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for (loc, lastmod) in entries {
        let _ = writeln!(
            xml,
            "<url><loc>{}</loc><lastmod>{}</lastmod></url>",
            escape(&loc),
            escape(&lastmod)
        );
    }
    xml.push_str("</urlset>\n");
    xml
}
