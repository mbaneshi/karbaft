# The section «زنده ببینید» (see it live), and the home page compared with what the page builder can say

Date: 2026-12-23. Brief AW. For the coordinating session and the designer. Documents only: nothing built, run, committed or pushed.

**Code read.** `origin/dev` at `07753680` (reference worktree, detached). Branch `origin/claude/frame-block` for the frame's shape note (`docs/superpowers/specs/2026-12-22-ui-shape-frame.md`). Local notes read: the shapes under `.claude-drafts/ui-program/shapes/` (`facts-block.md`, `package-4-layout-reach.md`, `package-5-motion.md`, `video-block-and-film-background.md`, `pack-picker-by-picture.md`, `surface-of-a-piece.md`, `five-targets-first-screens-and-list.md`), `visual-kit/trades/dental/COMPOSITION.md` (the form of the count), the home target at `http://127.0.0.1:18507` and the five demo sites at `18140` to `18144`. Nothing was rendered by me except fetching pages; sizes quoted come from those fetches.

**How this file is built.** Parts 1 to 4 are written so that they can later go into the repository as they stand (repo-relative paths, guarantees with the test or step that holds each). Part 5 and Part 6 are local: they name local ports and folders. Words: **today** means on `dev`; **after #N** means that pull request or shape; **not planned** means no shape exists.

Issues this answers: #340 (demos we can provision today, and a "see it working" section on the home page) and #716 (a landing page in the style of a product landing page, with live demo sites visitors can log into; research and proposal).

---

## 1. The section

### 1.1 What it is, in five lines (the card)

1. One card per trade: dental, law office, mobile shop, salon, surveyor now; the other packs (restaurant, handicrafts, consulting) later, ten at most.
2. At the top, the first screen of the trade's real demo in a **phone frame**: a still picture of the finished first screen until the frame and a one-play movement exist (see 1.3).
3. Under the frame, the trade's name and **three short lines**: what a visitor of that business can do there.
4. **One button**, «ببینید» (see it), that opens the live demo.
5. Under the button, a closed list «چه دارد» (what it has): the features the demo really has, and the ones that can be added later, **no price anywhere**.

The words around the section say plainly that the sites are samples: «هر سایت یک نمونه با اطلاعات ساختگی است؛ چیزی ارسال نمی‌شود.» (each site is a sample with made-up data; nothing is sent.)

### 1.2 Each part of the card, and what says it

Only our own blocks, no kernel line. The card is one repeated piece (a `box` of variant `card` repeated over a list, the way `crates/modules/blocks/src/pieces/cards.json` repeats a card with `bind.each`).

| Part of the card | Block that says it today | After a piece | Missing, in the primitives' words |
|---|---|---|---|
| The phone picture | `image` (a still, `image_src` and `image_alt`) in a `box` | `frame` variant `phone` around the `image` (after #905, the frame block) | A one-play movement for the picture: an `image` prop `still_src` (shown under reduced motion and saved data) so a one-play animated WebP can be offered without breaking the reduced-motion rule. Not shaped. Until it exists the card shows the still |
| Trade name | `heading` level 3 | | |
| Three lines | three `paragraph` blocks in a `stack` | `facts` (after #903, the facts block) is for term and value pairs, not for three sentences: keep paragraphs | |
| The button | `button` `primary`, `href` the trade's door (1.5) | | |
| «چه دارد» list | `faq` `accordion` (native, closed, no script) holding `paragraph` lines: «دارد:» and «بعداً می‌شود افزود:» | `badge` dots in front of each line (after Part B of the expressiveness plan, `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md`) | A feature with its gate as a pair: `facts` rows (term the feature, value the gate) would say it better (after #903) |
| The card's tint (the trade's colour) | none: the card takes the site's colours | `surface` palette step on the card (Part A of the same plan) | |
| Cards in a row | `grid` `columns` `{base: 1, tablet: 2, desktop: 3}` | `rail` for phones (after 4-4 of `package-4-layout-reach.md`) | |

Today's card, with no new piece at all: `box card` holding `image`, `heading`, three `paragraph`s, `button`, and a `faq` accordion. It lacks the phone frame (the picture is a rectangle), the tint and the rail.

### 1.3 The moving first screen

- The founder chose hero A, "plays once and rests" (`2026-12-23-ui-shape-hero-motion-limits.md`), and the notes forbid a loop.
- So the card's movement is **one play, then rest**, and the **rested picture is the default**. A card never loads a film and never loads an iframe.
- The `frame` is inert: it is one image with a name, it cannot be focused or clicked, it holds no live page (frame note, "A picture, not a second page" and "What stays out": a live embedded site).
- Two honest forms, in this order:
  1. **Still** (first release): the finished first screen at 360 by 740, WebP, motion at rest, made by the same script that makes the pack pictures (`scripts/pack-previews.mjs` in `pack-picker-by-picture.md`, one picture per trade). It is regenerated when the pack or its media changes, the same hash test.
  2. **One-play animated WebP** (later, after the `still_src` prop): plays once, ends on the rested frame, at most 150 KB, never looping; under `prefers-reduced-motion` and saved data the browser is given `still_src` instead. Only the first card in view may animate.

### 1.4 What happens on a phone

- At 360 the section is **one column of cards** until `rail` exists. The frame is narrower than its column (a phone frame has one fixed inner measure from the Scale and never grows wider than its column), centred with the frame's `align`. The «چه دارد» list is closed, so a card is about one screen tall, not two.
- After `rail` (4-4): the cards become **one horizontal rail** (each card about 80 percent of the width, snap, the browser's own previous and next buttons, no script), and **under the rail a plain list of all the trades' names as links**. The list is also what a keyboard or screen reader user, and a search engine, gets as the quick path. It is never hidden.
- Order is the same for every width: trade name, picture, three lines, button, list. The picture comes first to the eye, and the heading is first for a reader of the page.
- Right to left: the first card sits at the inline start; every rule uses logical properties (the frame note).
- Touch targets: the button and the accordion summary are at least the touch height. A test holds that nothing overflows at 360.

### 1.5 Loading light with ten demos

| Rule | Number | How it is held |
|---|---|---|
| Pictures, not iframes, not films | 0 iframes, 0 `video` | the section's page test counts them |
| One phone picture per demo | WebP, 360 by 740, at most 40 KB each | the picture manifest test sums sizes and fails above the line |
| The section's picture weight | at most 200 KB for five demos, at most 400 KB for ten | the same test |
| What loads first | only the first card's picture is eager (`loading` default for the first image only); all others `loading="lazy"` with the width and height written, so nothing shifts | the page test reads the markup; the site browser suite checks layout shift |
| Script | **none** for the section. The page's decorative script (2 KiB gzipped budget) is untouched | `public_chrome_icon_switch_and_script_budget` (`crates/server/tests/public.rs`) stays green |
| Markup | at most 12 KB gzipped for the section, ten cards | the page test |
| Fonts and pictures | all from our own origin; no foreign host | the same rule that holds the whole site |

### 1.6 The button never goes to a broken place, and a card whose demo is down

A static page cannot know at view time that a demo is down. So **the button never points at the demo's own address.** It points at a door on our own site, `/demo/<trade>`, which always answers:

- Demo up: the door redirects to the demo's public address.
- Demo down or resting: the door draws a plain page with the card's **still picture**, one plain line «این نمونه الان در دسترس نیست؛ تصویر آن را می‌بینید.» (this sample is not available now; you see its picture), and the request form («درخواست نمونهٔ رایگان»). No frame with nothing inside, no dead button, no error page.
- A trade with no demo yet is not a card. It is a line in the list «به‌زودی» (soon) with no button.

Missing piece for this door: a small route on karbaft.ir's own instance that reads the control room's site status (the `fleet` module sits inside karbaft.ir's own instance, and the read-only site status is already merged under #206 (control room site status)), and the page it draws when the demo is down. It lives in a module, **no kernel line**. A neighbour that exists: `crates/server/src/demo_link.rs` (the `/d/{tag}` tracking door of the revenue circulation work) redirects only to the stored demo address and records an opening; the public door is the same idea without a tag. Whether to reuse it or write a sibling is for the builder, with the founder's go on any production step.

The card itself (its words and picture) stays the same whatever the demo's state; only the door changes. So the home page needs no republish when a demo sleeps.

---

## 2. What must be true before a demo may be linked in public

A demo gets a card and a door only when **all** of the following hold. The list of what is linked is not code: see 2.2.

### 2.1 The conditions, who checks each, and the proof

| # | Condition | Who checks | Proof |
|---|---|---|---|
| 1 | The **sample line** is shown on every public page of the demo, one line above the header, at 360 too | a test, then the release step | A test for the strip (named by the pull request that adds it: #863 (demo data for every module, a showcase pack and `--demo`) carries the flag; the strip's own test is its builder's). The release step fetches the home page and one inner page of each listed demo and looks for the fixed sample wording |
| 2 | It is **`noindex`**: header `X-Robots-Tag: noindex` or the robots meta tag, `robots.txt` disallowing everything, and an empty sitemap | a test, then the release step | The strip ruling says noindex and an empty sitemap come with the marker. The release step fetches `/robots.txt`, `/sitemap.xml` and the home page of each listed demo and fails the listing if any of the three is missing |
| 3 | It carries the **marker file** of a sample site (`sample-site` in the data folder), written by `karb pack apply --demo` before the first made-up row; unreadable counts as sample | a test, then the operator | A test that `--demo` writes the marker before any row, and that a site without it shows no card (the control room refuses to list it). One provisioning step adds the marker to a demo that was seeded without the flag |
| 4 | It holds **no real person's data**: made-up rows only (names, phones, addresses, reviews, photos, a doctor's name) | a test on the pack, then the operator | The pack's seed carries a check that text and phones come from the made-up range; a test fails a pack that contains a phone outside it. The operator looks once at each demo's dashboard lists (leads, bookings, customers) before listing: they must be empty or sample. A demo is **never a prospect's site**: a site made through «ساخت دمو» for a named person carries that person's mobile and is a private preview, not a public demo |
| 5 | Its **phone and message targets are not real**: a sample site carries no `tel:` or `sms:` link at all (no reserved number range can be proven): the number is plain text marked «نمونه» and the contact button leads to the form; no e-mail or messenger link points outside the sample domain | a test | A test over the demo packs and the rendered pages of each demo refuses every `tel:` and `sms:` link, and refuses any e-mail or messenger link outside the sample domain |
| 6 | **Nothing is sent and nothing is charged**: no SMS, payment or AI key in its config; the booking SMS code is off; reminders are off | a test, then the operator | The pack test checks the switches; the operator confirms the host's config has no keys (the demo rule of #340) |
| 7 | It **loads under the stated budget**: the home page and the first screen's picture | the release step | The release step fetches the home page: the HTML at most 60 KB uncompressed and 15 KB gzipped, no external host in any `src` or `href`, first-screen picture at most the section's line (1.5) |
| 8 | An **owner of the demo cannot be mistaken for a customer**: the dashboard shows a fixed strip «حساب نمونه» above every screen; the sign-in page says it is a sample; the account name is not a person's; the visitor-facing text never says «مشتری» (customer) about the demo | a test, then the operator | A dashboard test for the strip on a site that has the marker; the operator reads the sign-in page once. Whether the demo's dashboard is public at all (a shared login with a reset, or a fresh site per visitor) is #716's open question 4 for the founder; **the first version of the section links the public site only, never the dashboard** |
| 9 | It has been **opened on a phone** by a person and looked at | the operator | One look at 360 wide per listed demo, noted in the ledger (2.2) |
| 10 | The founder said **yes to making a demo public** | the founder | Public demos are exempt from the "no link before onboarding" rule (#265) only by his word, per #340's gates. Nothing becomes public without it |

### 2.2 Where the list of linkable demos lives

- **Not in code.** The list is **data the operator controls**: a ledger of demo sites in the control room (`fleet` module's site list), one row per demo: site name, trade, public address, still-picture path, a `listed` switch, the date and result of its last check, who checked.
- The operator turns `listed` on only after the conditions pass; turning it off pulls the demo from the door at once (the door answers with the down page, 1.6), and the card is removed at the next publish.
- The card list on the home page is the page's own data (a `cards` or repeated-card list of at most 12 entries). **Default:** the operator edits it in the page editor like any page; the release step (below) refuses a release whose home page links a door that has no `listed` row. **Later option:** a block that reads the ledger so the home page follows it by itself, a module block and not the kernel; it needs a decision and is not needed for the first release.

### 2.3 The release step, in one paragraph

Before each release of karbaft.ir, one step (an operator tool, read-only against the demos) reads the ledger and, for every `listed` demo, fetches the pages named in conditions 1, 2, 5 and 7 and writes pass or fail into the ledger. A failing demo is set to not listed and the release notes say which. A test in CI holds the parts that need no network (the pack checks of conditions 4, 5, 6 and the page test of the section's weight and markup).

---

A site made by the control room's «ساخت دمو» form for a prospect is never listed in the ledger and never linked: only the operator's own sample sites (made by the demo flag) can be.

## 3. What each demo has, and its gate

Read from the code and the packs on `origin/dev` at `07753680`: the default build carries `leads, appointments, shop, licenses, journeys, redirects, seo, aliases` (`crates/modules/all/Cargo.toml`); the packs are `dental`, `dental-leads`, `salon`, `law-office`, `engineering`, `mobile-shop`, `restaurant`, `handicrafts`, `professional` (`packs/*/pack.json`); the control room's «ساخت دمو» form lists the same nine (`web/dashboard/src/routes/fleet/requests/form.ts`).

### 3.1 By trade, what the visitor can do and what the demo has

| Trade (pack) | Modules in the pack | A visitor can | Pages |
|---|---|---|---|
| Dental (`dental`) | appointments, leads | pick a service and a time and book; read the doctor's page, treatments, FAQ and a blog post; leave a request | home, booking, services, about, contact, privacy, blog |
| Law office (`law-office`) | appointments, leads | book a consultation (in person or by phone); read services and a blog post; leave a request | home, booking, services, about, contact, privacy, blog |
| Salon (`salon`) | appointments, leads | pick a service and a stylist and book; look at the gallery; leave a request | home, booking, services, gallery, contact, privacy, blog |
| Mobile shop (`mobile-shop`) | shop, leads | browse the catalogue with prices and details, open a product page, send a **purchase request**; read a post | home, products, about, contact, privacy, blog |
| Surveyor (`engineering`) | leads | read the services and the projects, and send a request | home, services, projects, about, contact, privacy, blog |


### 3.2 Features and gates (one table for every card's «چه دارد» list)

A **gate** is what must be true before the feature is on for a real customer. Wording on the card is the plain one in the last column, no price.

| Feature | Demo has it | Gate | Can be added later? | Card words |
|---|---|---|---|---|
| Online booking (appointments) | dental, law office, salon | none for booking itself; the **SMS code** and **reminders** need an SMS provider key | later: yes, on any trade; the SMS part needs a key from the founder | «نوبت‌دهی آنلاین» دارد؛ «کد پیامکی و یادآوری» بعداً |
| Request form and leads | all five | none; the owner sees requests in the dashboard | built in | «فرم درخواست» دارد |
| Dashboard for the owner (pages, sections, requests, bookings) | all five | none | built in | «پنل شما» دارد |
| Catalogue with product pages and a purchase request | mobile shop | none | built in | «کاتالوگ و درخواست خرید» دارد |
| **Cart and online payment** | no | **not built** for a cart or an order on `dev` (the shop takes a purchase request only); payment needs the Zibal (or ZarinPal) account and keys, the prepaid-wallet rules (FD-20), and for commerce the national e-invoice link (سامانه مودیان). Founder decision | a decision, not a switch | «پرداخت آنلاین» نیاز به تصمیم دارد (card says: needs a decision) |
| Blog, FAQ, pages | all five | none | built in | «وبلاگ و پرسش‌ها» دارد |
| Visitor statistics, search-engine tags | all five on a real site | none (demos are `noindex` on purpose) | built in | «آمار بازدید» دارد |
| Persian and English | the language screen exists in the dashboard | a translation pass by the owner | later: yes | «زبان دوم» بعداً |
| **Booking added to the surveyor** | no | none technical: the `appointments` module is in the build; the pack needs a booking page and hours | later: yes | «نوبت‌دهی» بعداً می‌شود افزود |
| **The assistant** (AI help in the dashboard and for pages) | present but off on demos | needs a provider key (AvalAI, with a local model beside it), a budget per site and the wallet; **decision** on defaults | later: needs a decision | «دستیار هوشمند» نیاز به تصمیم دارد |
| **Sending SMS to customers** | off | provider keys (Kavenegar and a second gateway) and the founder's go | later: needs keys | «پیامک» بعداً |
| Moving an existing site | not shown | the porting service of the control room | later | not on a card |

Rows to read as **needs a decision**: cart and payment, the assistant, SMS. Rows to read as **can be added later with no decision**: booking on the surveyor, the second language. No row has a price; the home page's price slot stays empty until the numbers are approved.

---

## 4. Tests and steps that hold the section (summary)

| What | Held by |
|---|---|
| The section's markup, weight, no iframe, no script, lazy pictures | a page test in `crates/server/tests/` for karbaft.ir's pack (named by the pull request that builds the section) |
| Picture sizes and freshness | the picture manifest test (as in `pack-picker-by-picture.md`) |
| Nothing overflows at 360, order right to left, axe clean | the site browser suite, with baselines for the section at 360 and 1280, light and dark |
| The `frame` rules (inert, named, no overflow) | the frame's own tests (`layout_render.rs` and the browser suite) once #905 (the frame block) is on `dev` |
| The door always answers | a test on the door route: demo up redirects, demo down draws the still page and the form, unknown trade is a plain not-found, never an error page |
| The demo conditions 1 to 3, 5 to 8 | tests in the pack and strip builders' pull requests, plus the release step of 2.3 |
| `listed` and the ledger | the release step; a test that the home page links no door without a ledger row |

---
