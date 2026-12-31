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

## Joined on train/2

On `206476e48` (batches 1 and 2), for batch 3. In `addresses.rs` `serve` has train/2's form with a body and this branch's files, texts and kept texts; `site_facts.rs` is resolved as `claude/settings-and-facts` resolved it. The feed's read is `site.feed` (F: `site.posts` is a source of blocks). After this join nobody but engine-spec touches `core/site` until the tree has moved.

Run on the joined tree: `public_same_bytes` 6, `addresses` 22, `site_public_facts`, `seo_head`, `rss_feed`, `feed_addresses`, `public_site`, `language_public`, `sample_site`, `module_pages`, `command_list`, `boundary_ratchet`, `kernel_invariants`, `entitlement`, `api_contract`, `views`, `proof_sources`, `binding_snapshots`, `catalogue_snapshots`, `bazdid`, `daftar`, the server's unit tests; every test file of the kernel; those of `karb-modules`, the system map with them (current, unchanged); `boundary-check`; clippy.

**Then on train/3 (`517e2ecf4`):** the lists of both sides held; `fleet-net`, `media` and `views` stand among the crates with a place of their own (none holds a query). `public_same_bytes` 6, `addresses` 22, `site_public_facts`, `seo_head`, `rss_feed`, `feed_addresses`, `sample_site`, `module_pages`, `command_list`, `boundary_ratchet`, `boundary-check`, clippy and `scripts/join-current` are green, but for one line of the last: the dashboard's names were not checked, its packages are not installed here. This branch touches no file of the dashboard. `role_reads`, red on the first join by train/2's own route, is green.

**The same against `dev`, for batch 3** (`scripts/by-use` of `5a1ae5a6d`; a checkout and a target for each; no dashboard; the dev profile with optimisation 3 and without its checks, both alike). Old `c014ad5f6`, sha256 `fdf0b060cc5b…`; new `9000bce6c`, sha256 `3c38f870ebaa…`. Three rounds of 4,000 requests to each of five programs in a random order; the pages are the same to the byte.

| us | median, rounds 1 / 2 / 3 | p95, rounds 1 / 2 / 3 |
|---|---|---|
| `seo` off, old | 4,287 / 4,629 / 5,433 | 5,579 / 5,968 / 6,993 |
| `seo` off, new | 4,389 / 4,746 / 5,552 | 5,698 / 6,163 / 7,209 |
| `seo` off, new, a second copy | 4,362 / 4,695 / 5,532 | 5,670 / 5,961 / 7,118 |
| `seo` on, old | 4,788 / 5,199 / 6,098 | 6,256 / 6,605 / 7,770 |
| `seo` on, new | 4,837 / 5,209 / 6,108 | 6,201 / 6,686 / 7,824 |

Off: 1.4 to 2.5 % more in the median, the read each page opens. On: 0.2 to 1 %. The machine slows from round to round, all five alike, so compare inside a round.

**F's condition is half met:** the cost is measured; the page's own snapshot is not used yet. The server asks for the head after the page is drawn, on a snapshot of its own, as the old code did. It can share the page's only when the page is drawn in the crate.

**What the head costs at each visit** (G's number 3). The home page of the pack `professional` (46 KB), release builds of `206476e48` (old) and `16ca6fa42` (new), five programs at once, each request going to all five in a random order, 4,000 each, two rounds; the pages are the same to the byte.

| | median, round 1 / 2 | p95, round 1 / 2 |
|---|---|---|
| `seo` off, old | 4,955 / 5,033 us | 6,022 / 6,707 us |
| `seo` off, new | 5,021 / 5,113 | 6,065 / 6,825 |
| `seo` off, new, a second copy | 5,008 / 5,078 | 6,016 / 6,734 |
| `seo` on with the owner's rows, old | 5,526 / 5,594 | 6,643 / 7,372 |
| `seo` on, new | 5,470 / 5,549 | 6,597 / 7,451 |

Off: about 1 to 1.6 % (50 to 80 us) more. On: no more than before. Below G's few per cent, so nothing is kept in memory. Built without link-time optimisation, both alike; measured on a shared machine of four cores.

## Done

| Step | State |
|---|---|
| 0 | `37df12829`: today's answers, six sites. Not touched since |
| 1 | `/robots.txt` and `url` |
| 2, 3 | `/rss.xml` and `/sitemap.xml` whole: address, text and data. Nothing of them is left in the server |
| 4 | the head: what goes in and how is `karb-public`'s, what the owner set comes by `seo.head`, a post's dates by `site.post_dates`. The server only puts it in (`app.rs: owner_head`) until the page is drawn in the crate |

**"Search engines" in `LEAVES.md`: 397 -> 0 lines, 0 doors, 0 calls. The row is done.**

**How the data comes.** `site.addresses` and `site.feed`: the server's queries, word for word, now in `core/site/reads.rs`. `seo.hidden` takes the paths, one a line, and gives back the hidden ones as they were written; the comparison stays in `seo` alone, so the third copy of the path helper is not needed. `kernel.sitemap`: what the modules list.

**For modular:** `core/kernel_reads.rs` is the home of the kernel's own named reads: a closed list `NAMES` and one `match`. The next one is a name and an arm there. A manifest that asks a `kernel.` name which is not in the list stops the start.

**A field about "a person" is given now,** the first one: `seo.head` hands over the business's own telephone and address. The owner wrote them to be shown to search engines on every page, and they were in every page before. It stands in `PERSONAL_FIELDS_GIVEN` with that reason; F2 and G should look at it.

**`head.rs` moved to the letter** from the module `seo`, with its 13 tests. A site with `seo` switched off now asks once, by name, whether there is anything to put in; before, a flag in memory said so. The body is still not read then.

**Numbers that rise,** each with its line in the commit: the kernel by the two queries' file and the first own read; the circle 18,050 -> 18,221 and "Page builder and look" by 147 lines, both because the three queries' file now stands beside the pages. They leave with the pages.

**One rule to know of:** an address that ends in `.xml` and is not there answers a bare 404, not the site's page, as a sample site's `/rss.xml` always did.

`ModuleRegistry::sitemaps()` is called by a test of the kernel alone now; it can go when that test asks `kernel.sitemap`.

**Small check, green:** `public_same_bytes` (also in a build without `seo`), `rss_feed`, `feed_addresses`, `seo_head`, `public_site`, `language_public`, `sample_site`, `module_pages`, `addresses`, `licenses_pages`, `entitlement`, `shop_order_path`, `h0_safety`, `command_list`, `boundary_ratchet`, `kernel_invariants`, `aliases`, `redirects`, the server's own unit tests · core `named_read`, `public_pages`, `module`, `site`, `site_facts`, `address` · `scripts/boundary-check` · clippy with `-D warnings`. **Not run:** the 22 parts.
