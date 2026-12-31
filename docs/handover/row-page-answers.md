# A page's status, a redirect within the site, and /whats-new

Branch `claude/row-page-answers` on train/who-3 `e6dcb2807`. For 5, F, F2 and G.

| Commit | What |
|---|---|
| `254fef702` | `Answer::Page { status, .. }` and `Answer::Go(path)`, for pages of the public site and for other addresses |
| `596829f29` | the two faults of `site()` on a broken database: a base language nobody knows, translations that cannot be read |
| this one | `/whats-new` leaves the server for `karb-public` |

**Go** replaces the word `see_other` hidden in a page's data. Its first caller is the shop's `/checkout`, which had it. **status** has no caller yet that says anything but 200: it waits for booking's pages.

**`/whats-new`:** GET, HEAD, POST, with a query and under `/en`, old and new: the same to the byte, headers and the counted views too. The host hands in one function, which puts the product's name into a note. Two things to know:
- Under a partner's brand it answered a bare 404; now it is the site's not-found page, 404 too.
- An address for anyone that draws a page is counted as a visit now (`addresses.rs`). `/whats-new` is the only one.

## Next: `runs()`, with the cancel link as its first caller

`/b/cancel/{token}` needs no block on a page, so it can leave `booking.rs` first (about 105 lines). Read, not built. Four questions decide its form; my proposal comes first in each.

1. **What a send that worked answers.** Proposal: 303 to `then()`, as every other form of a module. Today the cancel page answers its POST with 200 and the page itself. The visitor sees the same page; the answer differs, and a reload no longer asks to send again.
2. **Who may run it.** Proposal: a page with `runs()` says `Who::Visitor(right)`, and the kernel runs that one command as such a visitor. Today a page is for `Who::Anyone`, which runs nothing.
3. **The limit.** Today the cancel link counts on the same limit as the site's forms. A limit shared by two rows is refused in part 4 of the list, so it gets its own, of the same size: the two no longer eat into each other.
4. **Booking switched off.** Today its addresses say "booking is closed" (404, with that text). A module's address that is off says the site's not-found page. Proposal: the page's own answer, as an open order has it (`readable_while_off`), so the words stay.

After it, done and ticket need to know whether a page holds a given booking block. That reads the page tree, and `core/site` is engine-spec's until the tree has moved.

**Run:** `addresses` 32, `module_pages`, `shop_order_path`, `offer`, `offer_preview_golden`, `public_same_bytes`, `site_public_facts`, `page_snapshots`, `sample_site`, `entitlement`, `boundary_ratchet`, `brand_*`, `whats_new`, `portuguese`, `command_list`, `embed_no_times`, `docker_embeds`, `analytics`; the kernel's `site_facts`; the tests of shop and `karb-public`; `boundary-check`, `boundary-rises`, clippy. **Not run:** the 22 parts.
