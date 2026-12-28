# Booking in crates/server/src: what can move today

From `dev` c7f3845da. Booking's own files are `booking.rs` (1,505 lines) and `booking_facts.rs` (222): 1,727. Shared files name it in 135 more lines; 166 of those are its words, which `refactor/booking-own-words` already takes out.

Three columns: **today** (moves now, with no new kernel piece and the same pages); **piece** (needs a kernel piece that is missing, named P1 to P6 below); **server** (the server's for good).

## The short answer

**The first column is nearly empty.** Apart from the words (already moved on their own branch), about 95 lines can move today: how a booking's day, time and status are written for a visitor. Everything else in `booking.rs` is the public form flow, and modules cannot serve such a flow yet. So the missing pieces are the real first step, above all P1 and P2.

## Why the 95 lines are not moved now

Tried on paper on 28 December and dropped; written here so nobody tries it again:

1. **It tightens the knot.** The booking block, which stays in the server until P4, uses the same formatting. So the server would call these functions in the module crate directly, through more functions in `booking_facts.rs`, which is the direct-call file the kernel work wants gone. The count of server lines would go down; the number of places where the server calls into booking would go up.
2. **It depends on a held branch.** `status_label` writes the `bk_st_*` words, which are in the module only on `refactor/booking-own-words`, held for the founder's yes.
3. **It changes nothing that matters.** Of the last 20 booking changes (`appointments-independence/LAST-20.md`), only one touched these lines (the site's time zone), and that one crosses the module anyway. It stays 4 of 20 either way.

They move with the pages, once P1 and P2 exist.

## booking.rs, by part

| Lines | Part | Column | Why |
|---|---|---|---|
| 55–92 | constants, `BookingLimits` (codes per address, per phone, per site; wrong tries) | piece P1 | a visitor's limits that a module keeps and refunds |
| 93–138 | routes `/b/...`, the same under `/{lang}` | piece P1 | a module mounts only GET pages and one POST that runs `<entity>.intake`; booking has three POSTs (hold, confirm, cancel) |
| 139–209 | language scope and gate | server | generic: `module_pages.rs` already has the same (`Lane`); these lines disappear when the pages move, nothing moves |
| 210–339 | `BookingQuery`, `find_slots`, helpers | piece P4 | the block's state comes from the visitor's choices in the query, and its data from a module function, not from a declared read |
| 340–494 | `block_view`, `booking_block` | piece P4 | the booking block rendered inside a site page, with live free times |
| 495–511 | `page_ctx` | server | the site frame; generic |
| 512–627 | `notice`, `closed`, `not_found`, `limited`, `rate_limited`, `release_hold`, `code_text`, `site_name` | piece P2 (+P1, P3) | a module's refusal turned into a page with status, title, sentence and Retry-After; the code SMS |
| 629–717 | redirects, `taken`, `expired`, the service's questions, field errors | piece P1 | steps of the form flow |
| 719–957 | `hold` | piece P1 (+P2, P3) | limits, the hold command, the code SMS sent by the server, refund on failure |
| 958–979 | `choices_of`, `booking_row` | piece P1 | read for the flow's own pages |
| **980–1053** | **`Summary`, `plain_day`, `plain_time`, `names`, `summary`** | **today** | how a visitor reads a booking's service, day and time (Jalali, Portuguese, zone). Moves into the module; the server asks for it as it asks for the names today |
| 1054–1124 | `render_code`, `code_page` | piece P1 | the code step |
| 1125–1247 | `confirm` | piece P1 (+P2) | wrong-code limit, the confirm command |
| **1248–1267** | **`status_label`, `service_zone`** | **today** | the same as `summary`, with it |
| 1268–1320 | `done_page` | piece P2 | read-only, so a module page could serve it; but while booking is off it still shows the booking (200, `booking_off_and_on.rs`), and when its block is gone it shows booking's own "closed" notice (404, booking's words). A module page that is off answers with the site's not-found. Same page only with P2 |
| 1321–1414 | cancel by link (GET and POST) | piece P1 (+P2) | a POST that is not an intake, under the general limit, with no-store, no-referrer and noindex |
| 1415–1474 | `ticket_page` | piece P2 | as `done_page` |
| 1475–1505 | tests | moves with what it tests | |

## booking_facts.rs (222 lines)

Every function is a direct call into the module, asked even while booking is off. Each goes when its user has a declared way to ask:

| Function | User | Column | Piece |
|---|---|---|---|
| `booking_names`, `booking_data` | booking's pages | piece | goes with P1/P2 (the pages) |
| `first_missing_step` | readiness | piece | P5: hook C (`refactor/owner-work-hook`, held for F) |
| `day_screen_bookings` | the brief | piece | P5: hook C |
| `unconfirmed_bookings` | the task rule | piece | P5: a task hook (leads and booking) |
| `pending_approvals`, `provider_hours` | the proactive card | piece | P5: a card with an action |
| `booking_contact` | the brief card | piece | P5 |
| `hours_as_seeded`, `has_any_hours` | onboarding, the CLI | piece | P5: a setup question a module answers |
| `sample_rows` | the pack | piece | P5: a module's sample rows for a pack |

## Shared files

| Where | Lines | Column | Why |
|---|---|---|---|
| `wording.rs`, `wording_pt.rs` | 166 | today, **done** | `refactor/booking-own-words` b5060c77f (held for the founder) |
| `public.rs` | 19 | piece P4 | the page renderer asks booking for each booking block's view |
| `app.rs`, `forms.rs` | 10 | piece P1 | the booking limiters in the server's state |
| `pack.rs` | 14 | piece P5 | a pack's booking block needs the module (a block's module, a general rule); sample rows |
| `main.rs` | 4 | piece P5 | the CLI's hours |
| `api/onboarding.rs`, `brief.rs`, `api/brief.rs`, `readiness.rs`, `work_rules.rs`, `proactive.rs` | 77 | piece P5 | the owner hooks |
| `colleagues.rs`, `home.rs`, `pack_demo.rs`, `api/keyed.rs` | 12 | server | data: role permissions, lists of records, the keyed command's name |
| comments in `language.rs`, `analytics.rs`, `action.rs`, `end_users.rs`, `opening.rs`, `phone_ui.rs` | 8 | server | comments and a test name |
| `crates/core/src/config.rs` `[appointments] codes_per_hour` | | piece P6 | a module's own config section |

## The missing pieces

- **P1, a module's public form flow with a visitor's limits**: more than one POST step, its own limits by address, by phone and site-wide, with refund when nothing was sent.
- **P2, the page frame with a module's refusal**: the module names a code; the server renders the notice frame with the status, the module's title and sentence, and Retry-After.
- **P3, a code sent by SMS from a module's flow**: today the server's own sign-in code service sends it. Could be part of P1.
- **P4, a module block with live data**: a block whose data a module function computes from the visitor's query.
- **P5, the owner hooks**: hook C (held), the task hook, the card, the setup question, sample rows.
- **P6, a module's own config section**.

P1 and P2 hold the most: about 1,000 of booking.rs's 1,505 lines, and every booking change of the last 20 that tie 1 held.

## In lines

| Column | booking.rs + booking_facts.rs | Shared files |
|---|---|---|
| today | about 95, **not moved** (see above) | 166 (done) |
| piece | about 1,560 | about 125 |
| server | about 70 that disappear (they duplicate `module_pages.rs`) | 20 |
