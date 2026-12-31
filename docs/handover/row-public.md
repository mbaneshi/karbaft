# karb-public: what the kernel gives it (for F), and how far it is

31 December 2026, by r1. Branch `claude/row-public`: `train/b2` with k1's `8879317dd` (`Answer::Text`). The cut is F's, 03:19 UTC. Names are proposals; each can still be changed.

| Needed | Shape | Where | Lines, guessed |
|---|---|---|---|
| the site's full address | `req.address: String`, filled by the server, as `forms_closed` is | robots, sitemap, rss, head | core 3, server 1 |
| a text as it is sent today | on a `Who::Anyone` address `Answer::Text` goes out with its type alone. Everywhere else it keeps k1's `nosniff` and `sandbox` | robots, sitemap, rss | server 5 |
| a text the reader may keep | `Answer::Text { .., keep: Option<u32> }`, seconds. The **kernel** makes the tag from the text and answers 304; the program never sees `If-None-Match` | rss | core 3, server 15 |
| is this a sample | `req.sample: bool`, filled by the server | sitemap, rss | core 2, server 1 |
| what modules list | `req.sitemap() -> Vec<SitemapEntry>`: today's `module_pages::sitemap_entries`, moved to the registry | sitemap | core 15, server -14 |
| the ready languages | **no kernel line**: the named read `translations.ready`, given by the built-in part `translations` | sitemap | 0 |

Together about 23 lines in core. For F2: is "no `nosniff` for anyone" right? The bytes stay today's only so; adding the header later would be a change of its own, for all three.

**All of it is there now,** otherwise than guessed: the address, `sample` and `languages` by `site()` (`provision-fixes`), what modules list by `kernel.sitemap`, the kept text as above. New beside the table: `req.now()`.


## Asked by 5: visitor numbers as a crate

`begin_write_in` and `came_from` are public names of the kernel, so they only keep the crate from being a clean one. `counted_as` **does** stop it: it stands in the server (`addresses.rs:258`), which no crate can call, so first one small change: the server gives the path it has already cleaned, by value (`analytics.rs:203`). The other direction, `addresses.rs:251` calling `is_language`, may stay.

## Done

| Step | State |
|---|---|
| 0 | `37df12829`: today's answers, six sites. Not touched since |
| 1 | `/robots.txt` and `url` |
| 2, 3 | `/rss.xml` and `/sitemap.xml` whole: address, text and data. Nothing of them is left in the server |
| 4 | the head: `seo.rs`, 80 lines, is all that is left of the row |

"Search engines" in `LEAVES.md`: 397 -> 80 lines.

**How the data comes.** `site.addresses` and `site.posts`: the server's queries, word for word, now in `core/site/reads.rs`. `seo.hidden` takes the paths, one a line, and gives back the hidden ones as they were written; the comparison stays in `seo` alone, so the third copy of the path helper is not needed. `kernel.sitemap`: what the modules list.

**For modular:** `core/kernel_reads.rs` is the home of the kernel's own named reads: a closed list `NAMES` and one `match`. The next one is a name and an arm there. A manifest that asks a `kernel.` name which is not in the list stops the start.

**Numbers that rise,** each with its line in the commit: the kernel by the two queries' file and the first own read; the circle 18,050 -> 18,194 and "Page builder and look" by 120 lines, both because the queries now stand beside the pages. They leave with the pages.

**One rule to know of:** an address that ends in `.xml` and is not there answers a bare 404, not the site's page, as a sample site's `/rss.xml` always did.

`ModuleRegistry::sitemaps()` is called by a test of the kernel alone now; it can go when that test asks `kernel.sitemap`.

**Small check, green:** `public_same_bytes` (also in a build without `seo`), `rss_feed`, `feed_addresses`, `seo_head`, `public_site`, `language_public`, `sample_site`, `module_pages`, `addresses`, `licenses_pages`, `entitlement`, `shop_order_path`, `h0_safety`, `command_list`, `boundary_ratchet`, `kernel_invariants`, `aliases`, `redirects`, the server's own unit tests · core `named_read`, `public_pages`, `module`, `site`, `site_facts`, `address` · `scripts/boundary-check` · clippy with `-D warnings`. **Not run:** the 22 parts.
