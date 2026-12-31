# Row "Search engines": `server/seo.rs` to the `seo` module

Base: `train/b2` at `d9f7a3ec9`. Branch: `claude/row-seo`. Measured on the base with `LEAVES_ROW="Search engines" cargo test -p karb-core --test leaves_map -- --nocapture`: 397 lines, 1 door (`ModuleRegistry`), 10 calls.

One rule shapes the list: `/robots.txt`, `/sitemap.xml` and `/rss.xml` are served whether the `seo` module is on, off or not in the build. The page head is added only while it is on.

## The 10 calls

| # | Name | Called by | Door that replaces it | Still missing |
|---|---|---|---|---|
| 1 | `takes_head` | `app.rs` `owner_head` | none needed: a plain function of the module over the path, the method, the status and two headers, reached through `karb_modules` | nothing: moves today |
| 2 | `with_head` | `app.rs` `owner_head` | none today | a way for a module to change a page on its way out; a post's two dates as a page fact or named read |
| 3 | `robots` | `app.rs` `robots` | an address `/robots.txt` | a text answer (k1's step 6); the site's base address as a fact; an address that answers while the module is off |
| 4 | `entries` | `app.rs` `sitemap` | a named read of published addresses | that read (pages, posts, their translations and languages, what other modules list); the ready languages; the base address |
| 5 | `sitemap_xml` | `app.rs` `sitemap` | an address `/sitemap.xml` | a text answer (k1's step 6); call 4; whether this is a sample site |
| 6 | `feed_rows` | `app.rs` `rss` | a named read of the newest published posts | that read |
| 7 | `FeedItem` | `app.rs` `rss` | the rows of that named read | call 6; the excerpt of a post among its fields |
| 8 | `rss_xml` | `app.rs` `rss` | an address `/rss.xml` | a text answer (k1's step 6); call 6; the site's name (`m.settings`, coming) |
| 9 | `rss_response` | `app.rs` `rss` | the same address | an answer with `ETag`, `Cache-Control` and 304 |
| 10 | `url` | `language.rs` (hreflang and canonical) | none | a place outside this row: the public pages use it with the module off too |

POST is not needed by any of the ten.

## To decide, for calls 3 to 10

The three files are served without the module. A module that answers them must answer while switched off and be in every build, or the three stay in a program that is always built in (`LEAVES.md`, "A shared program").

The row waits: these files stay served with seo off or absent, so they belong to a shared program with page drawing; shape to be decided.
