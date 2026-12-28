# Search engines leaving the server: state, and what `F` reads

Row "Search engines" of `LEAVES.md` (branch `claude/server-kernel-map`).

## Done

- `claude/leave-seo-1`: `server/seo.rs` uses no closed door (9 to 0). It asks for the pool, the base address, the ready languages, the hidden addresses and the posts by value. The handlers that read these from the running site are in `server/app.rs`. Lines 435 to 410.
- What this is not: about 100 lines of wiring moved to `server/app.rs`, a row that stays. They did not leave the server. Calls rose from 5 to 10 (written down by the map, not limited).

- `claude/leave-seo-2`: how a path is matched against the addresses marked `noindex` is in the `seo` module now. Lines 410 to 396. `SERVER_TO_MODULE_LINES` 150 to 147: the three lines were counted only because a server function was named `karb_module_seo_key`, so the server is no less tied to the module than before.

## For `F`: why the file cannot go to the `seo` module yet

No new name was opened. Three things stand in the way.

1. A module cannot answer `/robots.txt`, `/sitemap.xml` or `/rss.xml`, and cannot change a page on its way out. That is a new way to register.
2. `seo` can be switched off and is not in every build (production builds `--no-default-features --features leads`), yet the three files are always served. So the three files fit a shared program, or stay; only the page head and the per-address rows fit the module. The row needs this decided.
3. The lists read `site_page`, `site_post`, `translation` and `record_language` with raw SQL. In a module this raises the raw query and SQLite-only counters. It needs a read of published addresses through a door, which is a new SDK name.

`SERVER_TO_MODULE_LINES` 150 -> 147 is one badly named helper that was counted, not a tie that went.

For the map: in claude/leave-seo-1 about 100 lines of handlers went to `server/app.rs`. They did not leave the server.
