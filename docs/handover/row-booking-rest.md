# What is left of Booking in the server, and its first piece · `claude/row-booking-facts`

On `claude/row-booking-pages` `d1696ecd8`, with dev `182c72021` joined. For 5, F, F2 and G. Lines as
`LEAVES.md` counts them; the needs are read from the code, not tried.

## The list: 1,418 lines before this branch, 1,349 after it

| Piece | Where | Lines, about | What it still needs from the server |
|---|---|---|---|
| Questions of others | `booking_facts.rs` | 69 of 168 | **gone here**: `modules.ask(name, …)` |
| Questions of the pages below | `booking_facts.rs` | 99 | nothing; goes with them |
| The block in a page: service, person, day, time | `booking.rs` `BookingQuery`, `find_slots`, `block_view`, `service_zone` | 310 | a block whose module gives its data, with the page's `?s&p&d&w` and language, called while the page is drawn (`public.rs`); "is it filled"; "can the site send an SMS" |
| Taking a time | `hold`, `questions`, `release_hold`, `code_text` | 370 | a form that comes back **inside the page of its block**, with what was typed; one-time codes: per address, per phone, per site, each given back when nothing was sent; `send_now(phone, text, code)`; the site's own origin in the command's input |
| The code page and confirming | `render_code`, `code_page`, `confirm`, `summary` | 270 | `Address::runs()` as it is, and a count of wrong codes which only a wrong one raises |
| Shared by those three | routes, language, notices, limits, constants | 300 | goes with them |

Others that still name booking: `readiness.rs` (which pages hold its block, for
the sitemap), `onboarding.rs` (one of the first steps), `addresses.rs` (the
right of its visitors), `app.rs` (the limits, `booking_module`).

**Order:** the questions first (here): no visitor reaches them, no phone is
taken, no code is sent. What is left after it is the booking page itself; it
goes last and alone, in the order code page, block, taking a time. The block
and the form in its page need two shapes from F before any code; I write them
down as a draft first.

## Moved here

`brief`, `onboarding`, `proactive` and `karb pack` asked five functions of the
module. They ask four named reads now:

| Read | Gives | Asked by |
|---|---|---|
| `appointments.seeded` | any, as_seeded, providers | first steps, `karb pack` |
| `appointments.written_hours` | weekday, start, end | when a card may appear |
| `appointments.contact` | mobile, local_date of one booking | the brief's cards |
| `appointments.to_approve` | id, start_at, mobile, body of a day's | the evening's cards |

**Same answers:** a test asks each by name and the module's own function beside
it, with booking on and off (`what_the_program_asks_by_name_is_the_modules_own_answer`).

**For F to read:**
1. `ModuleRegistry::ask(pool, name, narrow)`, the name from the answers: what
   the program asks, on or off as before; `None` in a build without the module;
   an unknown name of a module that is there is an error. It loads as a module's
   question does: the owner's read, which asks nobody.
2. It reads with the sight `modules.read` gives, as before.
3. Two more reads give a mobile (`contact`, `to_approve`). No module asks them
   and no screen shows them; `NAMED_READS` would show one that did.

**A difference:** if one of tomorrow's messages cannot be written, no card of
that evening's bookings is made in that run; before, those ahead of it were.
Both end the rule's run with an error.

**Counts:** server lines that name a module 60 -> 52.

**Run, green:** unit tests of the server, `booking_*`, `addresses`, `proactive`,
`onboarding`, `brief_api`, `morning_brief`, `linked_cards`, `pack_*`,
`demo_packs`, `entitlement`, `role_reads`, `h0_safety`, `command_list`,
`empty_shop`, `sample_gate`, `kernel_invariants`, `named_read`, all of
`karb-module-appointments`; without booking `no_booking` and `onboarding`;
clippy in both builds; `boundary-check`. **Not run:** the 22 parts,
`join-current`.

## Draft for F: what the booking page needs · no code before an answer

Read from the code, nothing tried. Names are proposals. Three pieces, each a
branch of its own, each compared with the old answers to the byte.

**1. The code page and confirming (about 270 lines): first.** It is a page with
`runs()` and `begun()`, as they are. One thing is missing:
- *A count that only a failure raises.* A wrong code counts against the
  address that sent it; a right one does not. Today `Address` limits count
  every ask. Proposal: a command's refusal names the limit it counts for,
  `Address::counts_refused(&self) -> Option<(limit, codes)>`; the server asks
  the limit before the command and raises it after such a refusal.

**2. The block in a page (about 310): second.**
- *A block whose module gives its data for this visitor.* Proposal: beside
  what `ModuleBlock` declares, the words it takes from the page's address
  (`s p d w`) and one function
  `view(read, Shown { slug, block, props, chosen, lang, now, new_id }) -> Value`.
  The server calls it where it reads bound data, with the same time limit, and
  the template finds the answer in `block.data`. A failed read leaves the
  block's own closed sentence, not an empty place, as today.
- `Shown` also says whether the module is filled (the server asks readiness
  now) and whether an SMS can be sent. Does `db.has("sms")` mean the same as
  today's `sms.configured()`? I check that before use.
- Such a page is never kept for the next visitor. I check what decides that
  today and write a test for it first.

**3. Taking a time (about 370): last, alone.**
- *A form that comes back in the page of its block.* The address is
  `/b/{slug}/{block}/hold`, the answer is the site's page with the block open,
  the errors and what was typed. Proposal: `Refuse::InPage { slug, block,
  status, errors, typed, chosen }`; the server draws the published page as it
  does for a form of its own, and piece 2 gets `chosen`.
- *A one-time code.* Proposal: `req.code_for(phone)` takes one from the three
  counts at once (address, phone, site) or answers how long to wait; what it
  gives sends once (`send(code, text)`) and gives the count back when dropped
  unsent. A failed send stays counted, as today. The kernel keeps the counts,
  and sign-in shares the one per phone.
- The command gets the site's own origin from the server, never from the form:
  through `fill`, which is written over what was sent.

**The shared 300 lines** (routes, language, notices, limits) fall with the
last piece; the notices stand in the module already.

**Questions, with what I would do:**
1. Is the count of refusals the address's or the command's? The address's: the
   command does not know who asks.
2. Is `view` a new thing or a named read with a visitor's words? A new thing: a
   named read gives plain values, and the times of a day are lists in lists.
3. May piece 1 begin while 2 and 3 are still open? It needs neither.

## Piece 1 is out: the code page and confirming · `claude/row-booking-code-b`

On `claude/row-booking-facts`. F's yes: `docs/answers.md`, 18:05 UTC. Booking in
the server: 1,349 -> 1,024 lines. Both addresses stand in the module
(`code_page.rs`).

**Another way than the draft, for F to read:**
1. *No `counts_refused`.* The form is sent to `/confirm`, not to its own page,
   so `runs()` would have changed the address. The second address runs the
   command itself and counts as F asked: one is taken before the command and
   given back unless the code was wrong or burnt.
2. *A page may be a POST with a form*, for a visitor with a right, private and
   `begun()`: `said()` and `page_stands()` let that through and nothing else.
   It is asked for the same origin, stands under a second language too, and
   gives a page or leads on. No new name for it.
3. `Request::switched_off()`: a page of something begun is asked while its
   module is off, and has to know it.
4. `NamedRead::for_the_program()`, F's wish: a module that says it asks such a
   read stops the start. `contact` and `to_approve` are.
5. A page that answers 503 says `Retry-After: 5`, by the server.
6. Taking a time (still in the server) takes from the module's own count of
   thirty: one count for both, as before.

**Compared, old and new:** 204 answers with their headers, on a Persian and an
English site, each in a second language too: right, wrong, burnt, empty and
Persian-digit codes, twice sent, lapsed, every status, a wrong block, no type,
too large, too many, switched off. 196 are the same to the byte.

**What differs:**
- eight answers under a language the site does not offer: the site's own
  not-found page, where it was an empty 404 or "booking is closed";
- both pages are `no-store` and `noindex`, and their referrer stays on the site;
- a confirm sent from another site is refused (403);
- "too many" says the real wait, where it always said ten minutes;
- a booking that cannot be read is the error page, not "unknown";
- a site's own copy of `booking/code.html` or `booking/expired.html` is not used;
- a refused confirm is no longer a line in the log;
- the link back after a lapsed time names the booking's own service, also where
  the owner has fixed another one on the block since; the page then shows that.

**A test's set-up changed:** `wrong_codes_from_one_address_are_limited` fills the
module's count, the server's is gone; what it asserts is as it was. The source
check of `cancel_base` reads both files, and a new line asserts the site's own
cancel link in the patient's message. New: three wrong codes at once with one
use left, two are told to wait.

**Run, green:** 26 programs of the server and the kernel, `karb-modules`, a
build without booking, clippy, `boundary-check`. **Not run:** the 22 parts,
`join-current`.

## For the release note (the four of G, as the notes are written)

- در صفحه‌های نوبت (نتیجه، بلیت، لغو و کد)، نشانیِ زبانی که سایت شما ندارد حالا همان صفحهٔ «پیدا نشد» خود سایت را نشان می‌دهد.
- اگر زبان اصلی سایت را عوض کنید، این صفحه‌ها همان لحظه به زبان تازه حرف می‌زنند.
- لینک لغوی که قبلاً استفاده شده است یک جملهٔ بیشتر می‌گوید: شاید این نوبت پیش‌تر لغو شده باشد.
- این صفحه‌ها در مرورگر و موتورهای جستجو نگه داشته نمی‌شوند.

## Piece 2: one question before any code · `claude/row-booking-block`

Read in the code, nothing run.

**The block is not the module's.** Its type is `booking`, declared by the base
catalogue (`crates/modules/blocks`), and stored pages hold that word. A module's
own block must be called `<module>_…`, so `m.block(b).view(words, f)` has
nothing to hang on, and a new name would change what is stored.

Proposal, one name: `m.draws("booking", &["s", "p", "d", "w"], view)`. A module
gives the view of a block the base catalogue declares. The start is refused when
the type is not in the catalogue, or when two modules draw it. Without the
module, or with it off, the block says its closed sentence, as today. The rest
as F wrote: only the named words, as text with a longest length; the read of a
visitor; `filled` and `can_text` from the server; the same time limit.

**Two things F asked to look at:**
- *Nobody keeps such a page.* Today a page with this block says nothing about
  being kept: `render_page_in` sets `no-store` for a preview only. So this is a
  new header, not a move: `no-store` on every page that holds a block with a
  `draws`, with a test that is red on today's code.
- *Can the site send an SMS.* `db.has("sms")` and `sms.configured()` both ask
  whether the same list of providers is empty. They can stand for each other; I
  would still let the server say it, as F wishes.

## Piece 2 is out: choosing a time · `claude/row-booking-block`

On `claude/row-booking-code-c` `3bd6b439c`, by F's third way (`docs/answers.md`,
19:08 UTC). Booking in the server: 1,025 -> 823 lines, `booking_facts.rs` holds
the shared count alone.

**How:** the catalogue's `booking` block says what it asks
(`BlockData::asking("appointments.block", words, props)`), the module answers a
named read for the program alone (`block_view.rs`), the server stands between:
switched on, filled, only the named words as text of at most 100, two seconds,
a visitor's sight. No answer, an error or too late: the block's closed sentence,
the rest of the page whole. The stored type is the same, nothing is registered
in a new way.

**Compared, old and new, to the byte:** 1,980 answers, none differs: a Persian,
an English and a Portuguese site, second languages, 22 addresses each (good, bad,
odd and too long choices), with a code, a fixed service, odd letters in names,
no hours, switched off, with and without text messages, and the refused forms
that come back in the page.

**What differs:**
- a page that holds this block says `no-store` (new, F: yes; for the release
  note: such a page is made for one visitor and is kept by nobody);
- the same word twice in an address (`?s=a&s=b`) was a 400, now the last counts;
- a site's own copy of `blocks/booking.html` reads `block.data` now, not
  `booking`; none is in this repository;
- a search that takes over two seconds closes the block; it had no limit.

**For F to read:**
1. The five words every such read is told: slug, block, lang, now, can_text.
   `now` was not in your list: the free times need the server's clock.
2. The server adds `key` to the answer: a fresh one per drawing, so that a form
   sent twice is one booking. It is the server's, as before.
3. `Reads::answers_program`: the start fails when a module of the build has no
   such read or does not take a word (`asks_are_answered`, called at the start).

**For the next piece (taking a time):** `BookingQuery`, `find_slots` for the
questions of a service, the form that comes back in the page.

**Test changed on purpose:** `render_names_no_block_type_but_booking` allowed one
name; it allows none now. New: nobody keeps a page with the block (red without the
header), a failed question closes the block alone.

## Joined onto `train/12` `4252156cf` · `claude/row-booking-block-b`

The train held none of booking's rows, so the join brings them all: done and
ticket, the named questions, the cancel link, the code page and choosing a time.
`public.rs` is split there, so the block's changes stand in `public/draw.rs`
(asking), `public/frame.rs` (the words of the address) and, two lines less, in
`karb-public`'s `draw.rs` (the booking views are gone from its context). The
train has `ask_as_host` letter for letter: ours is dropped.

**For the note of the release:** a page with the booking block is `no-store` now:
it is made for one visitor and kept by nobody.
