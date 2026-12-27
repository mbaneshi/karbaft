# Lane C state (engine-spec), code at 396032c6. A working note; drop it when joining.

1. Waiting on: only the approval card for `mcp__claude-code-remote__send_message` to the supervisor session (its wording and options are not visible to me). It blocks messages, not the work.
2. Now works, on a `country = "PT"` site: a PT mobile and postcode `1000-001` place an order through the real checkout; with `pt` as base language, cart and checkout are in Portuguese. Amounts are still rials (euro closed).
3. Also fixed: an order on a non-Persian base language stored the Persian consent line; now the base language (`ar`/`en` sites change too, `fa` unchanged).
4. Still Persian-only: shop owner alerts (new order, "buyer says paid"). Still Iran-only phone rule: crm `notice.rs`, `nudge.rs`, channels `send.rs`, server `proactive.rs` (step 3, not started).
5. Exactly three languages: 279 fa/ar/en entries (server `wording.rs` 143, shop `order_pages.rs` 90, shop `pages.rs` 44, appointments `block.rs` 2). Separately, 14 `.rs` files match on `Lang` variants and 8 public templates branch on language.
6. Already data: any word shown through `t()`. Not data: text a module writes itself (it cannot read the language tables), and a 5th language (needs a `Lang` variant).
7. Proposal, not coded: (a) one new sdk function `sdk::wording(key, Lang)` over a language-table registry in core, so module-written text comes from data; (b) later, `Lang` as a registry instead of an enum. I recommend (a) now.
8. Decided by me: address rule in the shop module behind an exhaustive match; PT buyers are asked no district; postcode stored as `1000-001`; consent line repeated in the module, held equal by a test.
9. Assumed: a PT address needs no district; my Portuguese wording is acceptable as a draft (no native reader).
10. Ran: `karb-module-shop` 105, server `shop_order_path` 31, server wording tests 4, clippy `-D warnings` on shop and server, fmt. Not run: full workspace, browser.
11. Join check with `claude/lane-a-any-look` (1228b0a8): no common Portuguese key (88 new here, 14 there); trial merge of 396032c6 clean.
