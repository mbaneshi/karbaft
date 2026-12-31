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

**Since F's closed list of 03:36 UTC** two of these are other sessions' work: the site's `address`, `sample` and `languages` come with `site()` (`provision-fixes`), and the kept text with its tag with `mcp`. So `req.address` is **provisional**: it goes as soon as `site()` says the address. I build no further door here.

**One copy to know of:** `seo.hidden` gives keys, and a path must be brought to the same key before it is compared (`seo/src/address.rs`, 20 lines). That would be the third copy, after redirects and seo; the file itself says a kernel helper is due at the third. Until F says so, the program sends its paths as they are written and keeps the copy.

## Asked by 5: visitor numbers as a crate

`begin_write_in` and `came_from` are public names of the kernel, so they only keep the crate from being a clean one. `counted_as` **does** stop it: it stands in the server (`addresses.rs:258`), which no crate can call, so first one small change: the server gives the path it has already cleaned, by value (`analytics.rs:203`). The other direction, `addresses.rs:251` calling `is_language`, may stay.

## Done

| Step | State |
|---|---|
| 0 | `37df12829`: today's answers, six sites. Not touched since |
| 1 | `/robots.txt` and `url` stand in `crates/public`; the old code is gone. `req.address` is provisional |
| 2, 3 | the **texts** of `/rss.xml` and `/sitemap.xml` stand in the crate, with `day` and `escape`: moved to the letter, after one commit that leaves the hidden ones out beforehand. Their **addresses** and queries still stand in the server |
| 4 | the head: not begun |

`tests/addresses.rs` listed "anyone's addresses are only pages". It now lists the texts beside them by name, `/robots.txt` alone; any other one is red as before.

"Search engines" in `LEAVES.md`: 397 -> 275 lines.

**What each step waits for:** rss: the kept text (`mcp`) and `site()`; sitemap: `site()` and what modules list (`req.sitemap()`, about 15 lines in core, in nobody's group on F's list: mine, if F still wants it); the queries: named reads of the part `site`, asked by this crate, with `seo.hidden`; head: `seo.head` in the module `seo`. None of the last three needs a new door, but they can be asked only from an address of the crate, so they come with it.

**Small check, green** on `train/b2` `f34ba46e` joined in: `public_same_bytes` 6, `rss_feed`, `feed_addresses`, `seo_head`, `public_site`, `sample_site`, `module_pages`, `addresses`, `licenses_pages`, `entitlement` · a build without `seo` held to the same bytes · `scripts/boundary-check` · clippy with `-D warnings`. At step 1 also `language_public` and `role_reads`. **Not run:** the 22 parts.
