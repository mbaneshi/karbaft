# A page's status, a redirect within the site, and /whats-new

Branch `claude/row-page-answers`, joined on train/4 `be1fb55e7`. For 5, F, F2 and G.

| Commit | What |
|---|---|
| `254fef702` | `Answer::Page { status, .. }` and `Answer::Go(path)`, for pages of the public site and for other addresses |
| `596829f29` | the two faults of `site()` on a broken database: a base language nobody knows, translations that cannot be read |
| `304377125` | `/whats-new` leaves the server for `karb-public` |
| after the join | what F (`a616cc915`) and F2 (`a347d9155`) asked for: below |

**Go** replaces the word `see_other` hidden in a page's data. Its first caller is the shop's `/checkout`, which had it. **status** has no caller yet that says anything but 200: it waits for booking's pages.

**After F and F2:**
- A page for a signed-in person or customer at an address is `no-store`, as their data, files and `Go` are.
- `Refuse::FullPage { wait, template, data }`: 429 on the module's own page, with `Retry-After` from the real wait. It has no caller yet; the plan pages will be the first. Their wait is always 600 seconds today and will be the true one then.
- A page's status is one of a short list: 200, 400, 403, 404, 409, 410, 422, 503. A page that says 429 itself is a fault.
- `Answer::Leave` after a send is 303; after a GET it stays 302. The one caller today is a GET.
- A test in `seo_head`: a page with `x-robots-tag` is sent as it was drawn, whatever the owner has set. The code was right.

For the join with MCP: `load` in `module_pages.rs` has to answer `Refuse::Said` too (F2).

**`/whats-new`:** GET, HEAD, POST, with a query and under `/en`, old and new: the same to the byte, headers and the counted views too. The host hands in one function, which puts the product's name into a note. Two things to know:
- Under a partner's brand it answered a bare 404; now it is the site's not-found page, 404 too.
- An address for anyone that draws a page is counted as a visit now (`addresses.rs`). `/whats-new` is the only one.

## `runs()`, and the cancel link out of the server

`/b/cancel/{token}` and its form stand in the `appointments` module (`cancel_page.rs`, two templates). Booking in `LEAVES.md`: 1,672 -> 1,567 lines.

**Compared old and new, to the byte:** the booking, an invalid link, the result of a cancel, "too many" and the request at which it comes. The test of a switched-off module is unchanged and green.

**The founder's answer** (31 December): a cancel may lead to the result with a 303 instead of answering with it. The cancel burns the token, so the address no longer opens the booking; what the command gave waits in memory for that page, half an hour at most, and a restart forgets it. After that the link says "not valid", as it did on any later visit before.

**For F to read, built as proposed:**
1. A page with `runs()` is for `Who::Visitor(right)`, private, without an intake; else the start stops.
2. The link has a limit of its own, `cancel_links`, 5 in ten minutes as before. It no longer shares one count with the site's forms.
3. Switched off, the page itself says "booking is closed", by `readable_while_off`.
4. A send is taken only where the page answers 200. The page is asked first, so an address, a limit or a closed module is judged once.
5. A look runs the same command without `cancel`, so the address names it in `writes_on_get`. A command of its own for the look would be cleaner; it is a new name.

**Other differences, all small:**
- A build without booking answers the site's not-found page there, not "booking is closed". Both are 404.
- Every answer of the address is `no-store` and `noindex` now, refusals too. The referrer goes to this site alone (`same-origin`), where it went nowhere: a private page with a form needs it.
- A cancel form sent from another site is refused.
- In a language that was switched off, the address leads to the base language, as other pages do.
- A site with its own copy of `booking/cancel.html` in its theme shows ours: the template has a new name and its values stand under `data`.
- The booking tests' own router mounts the modules' addresses now, as the program does.

**Next in Booking:** done and ticket. They need to know whether a page holds a given booking block; the page tree stands in `crates/tree` since train/4.

**Run at the end:** 52 test programs, all green: the server's unit tests, `addresses` 43, `booking_flow` 42, `booking_absent`, `booking_language`, `h0_safety`, `module_pages`, `shop_order_path`, `sample_gate`, `sample_site`, `portuguese`, `offer`, `visits_same_numbers`, `public_same_bytes`, `seo_head`, `entitlement`, `forms`, `role_reads`, `kernel_invariants` and more; all of `karb-module-appointments` and `karb-modules` (the system map); the kernel's `address`, `public_pages`, `module`; `boundary-check`, `boundary-rises`, clippy. **Not run:** the 22 parts, `join-current`.

**Run after the join with train/4:** the server's unit tests, `addresses` 41, `booking_flow`, `forms`, `h0_safety`, `module_pages`, `shop_order_path`, `offer`, `offer_preview_golden`, `public_same_bytes`, `visits_same_numbers`, `seo_head`, `site_public_facts`, `page_snapshots`, `sample_site`, `entitlement`, `boundary_ratchet`, `brand_*`, `whats_new`, `portuguese`, `command_list`, `embed_no_times`, `docker_embeds`; the kernel's `address`, `named_read`, `public_pages`, `site_facts`; `boundary-check`, `boundary-rises`, clippy. The no-store test and the robots-tag test were seen red without their line. **Not run:** the 22 parts, `join-current`.

## Done and ticket, and F's two repairs · `claude/row-booking-pages`

On batch 8 (`claude/batch-8-w3` `e58b1210e`), over everything above. For F, F2, G and 13.

**F's repairs** (`c97191182`), each seen red first, with a limit of two: a page whose own limit is full answers 429 with `Retry-After`, in the site's words; a refused send counts once, and `?again=` counts only when it is made up. The limit of the cancel link is 20 now, a commit of its own (`fix(booking): twenty looks…`), to be taken alone if that is wished. The page of a used link says that the appointment may be cancelled already.

**Looking at a cancel link** reads with `req.read()`; `writes_on_get` is gone, the command only cancels. Its input keeps `cancel` for one version.

**Moved:** `/b/{slug}/{block_id}/done/{booking}` and `…/ticket/{booking}` stand in the `appointments` module (`result_pages.rs`). Booking in `LEAVES.md`: 1,567 -> 1,418 lines.

**Compared old and new, to the byte:** 66 answers: seven statuses, both pages, each in the base language and in a second one, on a Persian site and on an English one; a page without the block, a block that is not there, an unknown booking, one without a code.

**For F to read:**
1. `site.block`: a named read: does the published page `slug` hold the block `block` of type `type`, pieces opened. It gives the block's id and nothing else.
2. `req.lang()` is `Option<Lang>`: the second language the page was asked for in; `None` is the site's own, `site().lang`.
3. `Address::begun()`: the address itself says that it is a step of something
   begun; one that runs a command is. Such a page is open while the module is
   off, not counted as a visit, not held back while the owner has not filled
   the module. As before. (It was the word `{booking}` in the path; F asked.)
4. Where a form's command is off, its page is a 404: the cancel page says "booking is closed" for a good link too, as before.
5. `portuguese::zone` moved from the words library into the kernel's `portuguese`, which the sdk gives already; the library passes it on.

**Other differences:** both pages are `no-store`, `noindex` and send no referrer now. A site with its own copy of `booking/done.html` or `booking/ticket.html` shows ours.

**What is left of Booking in the server:** the code page, confirm and hold, the block inside a page, and `booking_facts.rs`.

**Run:** 51 test programs, all green: the server's unit tests, `addresses`, `booking_*`, `h0_safety`, `module_pages`, `shop_order_path`, `sample_*`, `portuguese`, `forms`, `offer`, `public_same_bytes`, `visits_same_numbers`, `seo_head`, `entitlement`, `role_reads`, `proactive`, `kernel_invariants` and more; all of `karb-module-appointments`, `karb-modules`, `karb-words`, `karb-public`; `boundary-check`, clippy. **Not run:** the 22 parts, `join-current`.
