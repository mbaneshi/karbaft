# Lane C state (engine-spec), code at 1f8c40d3. A working note; drop it when joining.

1. Waiting on: only the approval card for `mcp__claude-code-remote__send_message` to the supervisor session (its wording and options are not visible to me). It blocks messages, not the work.
2. Now works, on a `country = "PT"` site: a PT mobile and postcode `1000-001` place an order through the real checkout; with `pt` as base language, cart and checkout are in Portuguese. Amounts are still rials (euro closed).
3. Also fixed: an order on a non-Persian base language stored the Persian consent line; now the base language (`ar`/`en` sites change too, `fa` unchanged).
4. Step 3 done: crm client list and offer nudge, channels SMS send and the proactive phone hash read numbers by the site's country. Do-not-contact holds for PT (stored numbers are already `+351…`). Still Persian-only: shop owner alerts.
5. Exactly three languages: 279 fa/ar/en entries (server `wording.rs` 143, shop `order_pages.rs` 90, shop `pages.rs` 44, appointments `block.rs` 2). Separately, 14 `.rs` files match on `Lang` variants and 8 public templates branch on language.
6. Already data: any word shown through `t()`. Not data: text a module writes itself (it cannot read the language tables), and a 5th language (needs a `Lang` variant).
7. Proposal, a paper only (not built; no feature growth before 3 January): (a) one sdk function `sdk::wording(key, lang)` over a language-table registry in core, so module-written text comes from data. In it the language is an open identifier, not a type in code, so that a new language could one day come without a release. (b) later, `Lang` as a registry instead of an enum.
8. Decided by me: address rule in the shop module behind an exhaustive match; PT buyers are asked no district; postcode stored as `1000-001`; consent line repeated in the module, held equal by a test.
9. Assumed: a PT address needs no district; my Portuguese wording is acceptable as a draft (no native reader).
10. Ran: shop 105, server `shop_order_path` 31, wording 4; after step 3: crm+channels 295, server `kernel_invariants` 36 and `proactive` 15; clippy `-D warnings` on shop, crm, channels, server; fmt. No PT test of the nudge or the proactive hash.  Full run of 328b7dcb joined with dev b812767b: 465 targets, 4708 passed, 0 failed, 13 ignored; clippy -D warnings and fmt clean. No browser suites.
11. Join check with `claude/lane-a-any-look` (1228b0a8): no common Portuguese key (88 new here, 14 there); trial merge of 396032c6 clean.
