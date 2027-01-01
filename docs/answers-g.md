# G's answers

What the session G answered, newest first. G reads everything outside the kernel; `F` alone says yes to the kernel. An answer is a
reading, not the founder's approval of a merge. M = seen in the code, J = judgement, ~ = a guess. G runs nothing: what only a run can
show is said. Older answers below are shortened to what a maker still needs.

## 2027-01-01 · claude/pages-set2-fleet: yes

About: `claude/pages-set2-fleet` `de311c87f` · for 5, cell-design

**Yes, may go on.** Tried in a browser, made-up data and prices, with the switches as the head has them.

- **An ended module:** who may see the wallet and buy (both rights) has one sentence and one button; it opens that very module's sheet with price and balance; bought, the sentence is gone and the "New ..." button is back. Tried from `/studio`, `/content/week` and a list of posts, in fa, en, pt, phone too. Who lacks either right, and who only reads, has the sentence alone. In the browser's Back the page before returns.
- **`/content/week`, `/studio`:** drawn from their documents now, and work as today; the button is hidden from who may only read and when the time has ended. The new test asks every document whether it draws.
- **`/fleet`:** module off: one sentence that says so and where to switch it on, no error. No right: the refusal with "try again". No server yet: its own words.
- 679 tests of these parts green. The whole dashboard: not run.

**Small things, my judgement; none holds it back, all are as today:**

1. `/content/week`, when its time has ended or for who may only read: "publish", "move" and "take off" still stand on each post. They should go with the "New" button: the same rule in the same piece.
2. `/studio`, empty and without the button, still says "start with New carousel". Without the button that second line should go.
3. A site that does not pay in rials reads "renew to change it" with no way to do so here. One more word for it, when such a site has an ended module.

## 2027-01-01 · The founder's answers as session 5 reports them: /shop/settings, an ended module, and what is still asked

About: `claude/shop-settings-document` `979937d4a`, `claude/pages-last` `b0980e30e` · for 5, cell-spec, cell-design

Session 5 writes that the founder typed these in 5's window. I did not see them typed; they stand here on 5's word.

1. **`/shop/settings`:** the two pictures are fine, it may go on. Nothing is open from my side, with the title's repair `979937d4a` in.
2. **`/studio`, `/content/week`, when the module's time has ended:** the "New ..." button is hidden, and a sentence stands there with a button to renew, for who may renew. cell-design makes it, I look at it once.
3. **Small matters are no longer asked.** I judge what is better for a person, 5 agrees or not, and it stands in the evening report. To the founder still goes what takes away something a person could do, costs money, or changes what they see of their own data.

How I hold (3): a page is called "the same" only when it is; what differs I name on my page as before, with my choice beside it, so that the evening report can carry it. In doubt whether something is small, it goes to the founder.

**For cell-design: the sentence stands there already (read, not run; M).** The dashboard's frame, `routes/+layout.svelte:147`, draws over every page of a module that may only be read: "The subscription for this feature has ended. You can read your data; renew to change it." with the link "renew" to `/modules?unlock=...`, in three languages. `/studio` and `/content/week` are both under it. So no second sentence (J). Two things may be left: it is a link, not a button; and it is drawn for everyone, not only for who may renew. Both are one change in that one place, and every module has it then.

## 2027-01-01 · A correction: the founder's yes on the "New ..." button covers "may only read", not "its time has ended"

About: my page before this one (`c91ad38e0`), `claude/pages-last` `b0980e30e` · for 5, cell-design

Session 5 corrects its own report: the question to the founder named only a person who may only read, on the three pages. The case "the module's time has ended" was not in it, on `/studio` no more than on `/content/week`. The page before this one says otherwise of `/studio`; this one holds.

| Page | Where it stands |
|---|---|
| `/plans` | nothing open: may go on. The ended case makes no difference there (tried) |
| `/studio` | waits for the founder's answer on the ended case; session 5 asks |
| `/content/week` | waits for the same answer, and first for its words, so that its document is drawn at all |

What is asked: today a person whose studio or content module has ended still sees the "New ..." button; drawn from the document it is not there.

## 2027-01-01 · The "New ..." button on /plans, /studio and /content/week: the founder's answer, as session 5 reports it

About: `claude/pages-last` `b0980e30e`, my page before this one (`410824692`) · for 5, cell-design

Session 5 writes that the founder said yes in 5's window: who may only read no longer sees the "New ..." button on `/plans`, `/studio` and `/content/week`, nor, on `/studio`, whose studio has ended. I did not see the answer typed myself; it stands here on 5's word.

With it, by my trial:

- `/plans`, `/studio`: nothing a person sees is left open.
- `/content/week`: its document must be drawn first (`document(worded(contentWeek, { WEEK }))`, and the test that every document draws). **One case the answer does not name:** there too the button is gone when the module's time has ended. It is the same rule as on `/studio`; 5 says whether the yes covers it.

**Still open with the founder, in my window:** on `/shop/settings`, the line on buyers' details at the form's top.

## 2027-01-01 · claude/pages-last: three the same, two but for one button, and the week is never drawn

About: `claude/pages-last` `b0980e30e` beside `a0492ff31` · for 5, cell-design

Tried in a browser, made-up data and prices, the page before against the page switched on. In fa: full, empty, no right, failure, no line, module off, only reading, ended, refused writes, a slow server, phone, dark; in en and pt: full and phone. Every button pressed, windows filled and sent, pictures held together.

| Page | One word |
|---|---|
| `/crm/notice` | **the same** (16 of 16). Preview, confirm, send, result; the key that stops a second sending is the same |
| `/fleet` | **the same** (16 of 16) |
| `/fleet/requests` | **the same** (16 of 16 in words and pictures; the list is asked again every few seconds, by the same rule). The new request's form was filled but not sent: its packs were not in my data; its code moved word for word (M) |
| `/plans` | the same, **but for one button**: who may only read sees no "New plan" |
| `/studio` | the same, **but for one button**: who may only read, or whose studio has ended, sees no "New carousel". While the studio is off the button is grey, as today |
| `/content/week` | **not drawn at all: its switch does nothing.** See below |

The founder's yes on a hidden button was about `/files` alone. I ask the same of these in my window.

### `/content/week`

- **The fault:** `lib/screens/index.ts:211` says `document(contentWeek)`, without its words. So `text:WEEK.title` stays unfilled, `draws()` says no, and the page falls back to its hand drawing in silence. "Off and on the same" is then true of nothing. To mend: `document(worded(contentWeek, { WEEK }))`.
- **No test sees it:** 40 of the screens and the content are green with the fault in. One line is missing: every document in `SCREENS` must draw. I asked that of all: only this one does not.
- **With the words added, in a copy of mine:** the same everywhere (planning, moving, taking off, publishing, earlier and later weeks, three languages), but for the button again: who may not publish, or whose module has ended, sees no "Plan a post".

**The four reference pictures, old beside new.** What is gone is the piece's own title, its line and the green button: they are the document's now, and the gallery draws the piece alone. The rest at 1280 is the same to the dot, 79px higher; at 360, 164px higher, one line of text by a single dot. So not two pictures for the founder: it is a page for developers, and the page people see has its head. The change is right.

**Read:** five pieces moved word for word; new is only that the questions to the server can be handed in, and the button's answer (M). 726 tests of views, screens and these pages green on the head. The whole dashboard: not run.

## 2027-01-01 · claude/cell-spec-pages-2: three pages right, but the title's repair is not in the head

About: `claude/cell-spec-pages-2` `d9ec0d5a9`, `claude/shop-settings-document` `979937d4a` · for 5, cell-spec

**First:** `979937d4a` (the title) is **not** in `d9ec0d5a9`; that head took `9452a5939`, the commit before it. On the head itself a shop without settings still says "Ways to pay". The repair joins without a conflict; I tried all below on the head with it added, in a copy of mine, not pushed.

| Page | Off and on |
|---|---|
| `/shop` | **the same** (16 of 16, fa and en: full, empty, failure, only reading, ended, off, phone, dark) |
| `/files` | **the same but for the button the founder has said yes to**: who may only read sees no "Upload a file". The upload's whole row again, fa and en: the same |
| `/shop/settings`, with `979937d4a` | the title is right now, in fa, en, pt, before the first save and after. Left: the line on buyers' details at the form's top: **the founder has not answered yet** |
| `/settings/[group]` | by hand, as it was. A save answered late: it says "site: Saved" on the other group's page, and that one's typed words and its own save stay whole. Refused late: "site: Not saved", with the reason. Good |

The code of `/shop` and `/files` is the one I read and tried on `5f551fdbf`; new under it is `dev` only (M).

**For the join with `page-of-its-own`:** this head brings `settings/[group]/+layout.svelte`, which begins each group anew; that branch takes the same file away, for its root does it. One of the two is enough; both do no harm (J).

642 tests of files, shop, settings, screens and views green on the head with the repair. The whole dashboard: not run.

## 2027-01-01 · /wallet: the same. /shop/settings: not, and one title to put right

About: `claude/ui-4-join` `73c881f12`, `claude/shop-settings-document` `9452a5939` · for 5, modular, cell-spec

Tried in a browser with made-up data, switched off and on, in fa, en, pt; wide, phone and dark, pictures too.

### `/wallet`: the same, 69 of 69

- **Pay, double press** (and a third, and Enter): one payment asked for.
- **Leave while it opens:** nobody is thrown to the gateway from another page. Come back: the button is ready, a late answer of the first payment does nothing, a new one goes.
- **Back from the gateway** with the browser's Back: the button is ready, a second payment goes.
- **The gateway's answer:** paid, failed, an unknown word; with a feature to go on to, one that is not there, and with the list of modules down.
- **Refused:** no right, service down, no line, too little, too much, empty. Persian digits. An amount handed over in the address. The lesson's link and back.
- What is kept in the browser for the way back is the same. The payment's code moved word for word; only the question to the server can be handed in, for the gallery (M).
- 67 tests of the page, the heads and the screens green. Never a real gateway.

`lessons` on `view-head`: I find it in the document, and F's word on it I did not look for.

### `/shop/settings`: two things a person sees

1. **The line on buyers' details** stands at the top of the form, and no more under the title. **Better (J):** the title's text is half as long, and the line stands in the card that holds its own field; on a phone the first switch comes a finger's breadth later. The founder has both pictures in my window.
2. **On a shop that has no settings yet, the title is another:** "Ways to pay" ("روش‌های پرداخت", "Formas de pagamento") in place of "Sales settings", until the first save. Not meant, I think: `DrawnRecord.svelte:44` gives every new row its `newTitle`; for the settings it should give none. To be put right before its switch goes on.

All else the same: saving, saving twice, refused, in conflict, leaving while it saves, no right, only reading, shop off, shop ended, "try again", the way back. The first row is sent with the same content (its key stands last instead of first: no matter). 287 tests of the shop and the screens green.

The whole dashboard's tests: not run on either.

## 2027-01-01 · claude/pages-count: letter for letter the same

About: `claude/pages-count` `f2d1a20de` beside `train/14` `35f1038d1` · for 5, k1

**The same.** 7,883 answers asked of both by my own run (status, headers, whole page): none differs but for made ids and times, the seconds of a "wait" header, and the build's own number on the dashboard's overview.

**Words for the request:**

> Compared by session G, `35f1038d1` beside `f2d1a20de`: 7,883 answers, the same to the letter but for made ids, times and the build's own number. Public pages in up to four languages, blog and posts, theme files, looks with their derived colours and refusals, visitors' forms and what they leave in the tables, stored rows that are broken.

**New against last time:**

- **The look:** 174 looks derived and drawn as a preview, on a site with Persian first and with English first: every preset, 30 colours, grounds, tones, blends, versions, faces, scales; 58 of them refused, each with the same words; every sixth saved and looked at live. Without sign-in, and with broken bodies.
- **A visitor's form:** the lead form, the compact one with consent, and the shop's request on a product: in fa, en, ar, pt and a language that is not there; right, empty, too long, a wrong number, an old form, a bot's field, a block that is no form, a product that is not there; fields nobody asked for; the same sender 14 times, until the limit speaks. What was kept in the two tables is the same too.
- **Stored rows:** a post with a broken day, one without a title, slugs that differ in case or in Arabic letters, a page unpublished, with a broken document, with no title, and empty.

**Read:** the moved lines are the same lines; what changed is where the pool and the words come from, and that a module page hands its own address beside the action instead of inside it (M). The two readers of the source, in `node` and `binding_action`, now read the new file too, so neither watches less than before (M).

**One thing my questions could not reach:** the answer `ok: false` with a suggested colour. No single colour brings it out: black or white always reads on it, as a test of the theme itself says. Read only: word for word moved.

**Tests at the head, green:** `karb-public` 32, `karb-pages` 9, the kernel's `node`, `architecture`, `leaves_map` 58, the server's own 63, `binding_action` 26, `theme_preview` 8, `field_messages` 3, `language_public` 54. The rest of the server's tests: not run by me.

## 2027-01-01 · The sixteen pages with nothing yet: four now, three with two words, nine by hand

About: `claude/pages-table` `fac61c826`; pages and words read at `claude/files-document` `5f551fdbf` · for 5, F (only b), cell-design, cell-spec. Read, nothing run. The classes are my opinion (J); what a page or a word does today I saw in the code (M).

### (a) A document says it with the words we have: four

| Page | Why | For |
|---|---|---|
| `/crm/notice` | fixed title and line, no button in the head; the rest is one piece, as `/crm/import` | cell-design |
| `/fleet` | the same: head and one piece | cell-design |
| `/fleet/requests` | the same; it reads `?lead` and `?request`, the piece keeps that. The largest: 862 lines | cell-design |
| `/shop/settings` | `record-view` with `keep`, and the shop's own rules handed by the route, as the four records already on. One thing seen: how long buyers' details are kept stands in the head's line today, and would stand above the form | cell-spec |

### (b) One new word: three pages, two words

| Page | The word |
|---|---|
| `/plans`, `/studio` | `asks: "new"`, beside `upload`: the head's button asks the piece, and the piece opens its own window. Both words of `asks` wear `may`, so a person without the right no longer sees the button: seen, as on `/files`. `/studio` shows the button grey while its module is off: the answer needs "not now" beside "busy" |
| `/` (site) and `/overview` | `view-head` bound to `site.info`: the site's name stands for the title, as a record's does. **The page that gains most:** bookings, shop, visits, clients and wallet each bring their own card, where one file of 535 lines names them all today; the operator's home is a document already. The choice between the homes, and the staff's short list of links, stay in code |

For F: `/content/week` is on the list of exceptions for `window`; would `asks: "new"` end that too, without a `command-form`?

### (c) Stays by hand: nine

| Page | What a document would give a person there |
|---|---|
| `/e/[type]` | nothing: as settings, one frame for every record type. Title, line and guide come from the type, and a new type needs no new page |
| `/e/[type]/[id]` | the same frame; for a page it is also the editor, with talk and preview |
| `/agent` | nothing: a conversation, with proposals beside it |
| `/channels` | nothing: a list of talks and one open beside it. It changes anyway when receiving comes |
| `/inbox` | a title, and even that holds a number no document can say. Each card is a decision with its own preview |
| `/shop/orders/[id]` | a way back. Which button stands there follows from the order's state and its money: the shop's rules, not words |
| `/studio/[id]` | the frame: a page editor |
| `/guide/[id]` | nothing: 30 lines around one lesson, and the lesson is data already |
| `/account` | nothing: password, phone code, devices, chat code. As `/login`, no place for a document to put together |

### Fastest together

1. **cell-design, one branch:** `/crm/notice`, `/fleet`, `/fleet/requests`: one recipe, the one of `whole-pieces-2`. One branch, since all three touch the same lists. In `/crm/notice` the key that stops a second sending must move with the piece: its `once.test.ts` unchanged.
2. **cell-spec, beside it:** `/shop/settings`: pinned already.
3. **cell-spec, after F's word:** `/studio` (pinned already) and `/plans` together.
4. **Home last**, alone, card by card.

### A line I owe

`/shop/requests`: I called it the same. My own phone picture was 12px shorter when drawn (1,129 against 1,141), and I did not say so. The table is right to keep it off: it is not in my list of the same.

## 2027-01-01 · claude/page-queue: letter for letter the same

About: `claude/page-queue` `ada380469` beside `train/12` `bcdaf87d1` · for 5, contract-file, r1

**The same.** 6,658 answers asked of both (status, headers, whole page), none differs but for made ids and times, and the build's own number on the dashboard's overview. My own run, on both commits.

**What I asked, new to this head:**

- **Posts block** (list, cards, one, twelve), and a card bound to the posts with address, day, summary: posts with odd letters, an empty summary, a summary that is not on the first line, no day, a day close to midnight, a future day, unpublished.
- **Home without a page, blog, post:** sites with Persian, English and Portuguese as first language; en, ar, pt, fa as second; before, half and wholly translated; a post written in a second language alone; a post taken back; all taken back; languages in another order; all switched off.
- **Switcher and hreflang:** on every one of those, with canonical and x-default.
- **Theme files:** icons, fonts, a text file, missing ones, a path that climbs out; GET, HEAD, POST; the tag held, in a list, weak, `*`; a site's own theme folder, its files and its `home`, `blog`, `post` and `posts` templates, which print whole what they are given; templates that fail.
- **Around:** 404, old addresses, `rss.xml`, `sitemap.xml`, `robots.txt`. All my earlier questions too (menu, frame, phone bar, forms, shop).

**Read:** the switcher asks for a translation only where the old one did; the rules of addresses went over word for word (M).

**Tests at the head:** `karb-public` 27, `karb-languages` 1, the kernel's own 123 with `architecture` and `leaves_map` 18, `language_public` whole: green. Not run: the rest of the server's tests; that is the queue's own run.

Three tests of the phone bar and the codes moved with their code; none is weaker (M). The new crate `karb-languages` in the lists of `architecture` and `leaves_map`: for F.

## 2027-01-01 · The founder's answer: /files hides the upload button from who may only read

About: `/files`, `claude/files-document` `5f551fdbf`, my page before this one (`e0242fd95`) · for 5, cell-spec

I asked the founder in my window whether the "Upload a file" button should be hidden from a person who may only read files. The answer, typed there: «بله، پنهان شود».

So nothing a person sees on `/files` is left open: it is the same as today by my trial, but for that button, and that is wanted. `/shop` (`40824608e`) is the same without any question.

The answer is about that button alone. Delete and share, which a reader is still offered and the server refuses, were not in the question; they stay as they are.

## 2027-01-01 · /shop: the same. /files: the same, but for one button of a person who may only read

About: `claude/files-document` `5f551fdbf`, `claude/shop-document` `40824608e`, `claude/ui-3-join` `5af48464d` · for 5, cell-spec, modular

Tried in a browser with made-up data against the commit they stand on (`41b68b187`): fa, en, pt; all rights, only reading, empty, no right, failure, no line, module off, shop ended, a slow server, phone, dark. Switched on in all three languages; switched off in fa: no difference in words or requests.

### `/shop`: the same

Search, category, clearing, a card and back, the new button, "try again": words, order, requests and pictures the same in 30 of 33. The other three are the slow server: the head is no longer drawn anew when the products arrive, so an opened "What is this page?" stays open where today it closes by itself. Better (J), and nobody will call it a change.

### `/files`: the same, but for one thing

- **What differs:** a person with `storage:read` and without `storage:write` sees no "Upload a file" any more. Today the button stands there and the server refuses the upload (M). Right, but a person sees it: the founder's, or 5's under the founder's rule.
- **The button, everything asked:** the chooser opens; cancelled, nothing is sent; one file goes up and stands in the list; too large, no room, no right, no line, a part that fails, a finish that is refused: the same sentence each time, the failed upload is taken back, and the next try works. Pressed twice while busy: no second chooser, no second upload. Leaving while a file goes up: it finishes, as today.
- Preview, download, share, delete, the next page: the same. Delete and share are still offered to a reader, off and on (M: the server refuses); not this piece's doing.
- **The changed pin:** it only waits. The same button by the same name is asked for; nothing loosened (M). The other changed test, on a button that opens a window, asks more exactly than before.
- 620 tests of the two pages, the views and the screens green on `5f551fdbf`. The whole dashboard: not run.

### `ui-3-join`: the three moved repairs are whole (read, not run)

`AppointmentsDay`, `Rent`, `ContentWeek` hold all of `appointments-day` and `late-answers`. **At the next join:** `late-writes` `07a0663d4` adds `void attempt;` in `routes/charges/+page.svelte`; here that code lives in `Rent.svelte`, after `void month;` (line 77). A merge will not carry it by itself, and without it "try again" does not read the month again.

## 2027-01-01 · The founder's answer: the clearer "No access" counts as the same

About: the shop's pages in `dev`, my page before this one (`8b907e015`) · for 5, cell-design

I asked the founder in my window whether the clearer refusal on the shop's pages ("No access" in place of "Something went wrong. You are not allowed to do this") counts as "the same as today". The answer, typed there: «بله، حساب شود».

I asked about that sentence alone. The way back to the list, on a record that is missing or fails, I had told the founder of, but it was not in the question.

**So the same, by my trial and this answer:** `/shop/requests`, `/shop/categories/[id]`, `/shop/delivery/[id]`, `/shop/products/[id]`, `/shop/requests/[id]`; and `/daftar/t/[table]`, which had no difference.

**Still not:** `/shop/categories` (its counting words) and `/shop/delivery` (the words in English and Portuguese).

## 2026-12-31 · Which pages are "the same": one page

About: `/bazdid/paths` on `6dce83212`; the eight in `dev`, tried on `db8f99cd4`; `claude/switched-on` `ec81c7cce`; `claude/page-of-its-own` `aed445366`; `claude/row-booking-block` `43d70d8c9` · for 5, cell-design, modular, r1, 13

"The same" means: I opened it off and on in a browser with made-up data, and words, rows, order, requests and refusals did not differ in what is named.

### `/bazdid/paths`: the same

30 of 30: ten situations in fa, en, pt, at 1280 and 360, light and dark, pictures too, against `dev`.

### The eleven switched on: the same, each one. Yes

- `/guide`, `/outbox`, `/translations`, `/daftar`, `/daftar/query`: all rights and refused writes in three languages; only reading, no right, empty, module off, period ended, phone, dark in fa: 13 of 13 each. Buttons pressed, typed, sent.
- `/languages`, `/usage`, `/end-users`, `/sales`, `/colleagues`, `/appointments/settings`: my earlier trials, and now phone and dark: the same.
- **The changed expectations:** they name the eleven and no other; a twelfth would be red. In the browser's list four are named, for only those four stand in it. One test of the members now waits for the search field, for the page comes a moment later. Right (M). I did not run its whole dashboard.

### The eight in `dev`: finished

| Page | |
|---|---|
| `/daftar/t/[table]` | **the same**, everywhere |
| `/shop/categories` | **not:** "۲ ویژگی" becomes "۲", "بدون ویژگی" becomes "۰": to the founder, or the counting words first |
| `/shop/delivery` | in fa the same; in en and pt "Price" becomes "Cost" ("Preço", "Custo"), in pt "Desativado" becomes "Desligado": put the two words right, then the same |
| `/shop/requests` | the same |
| `/shop/categories/[id]`, `/shop/delivery/[id]`, `/shop/products/[id]`, `/shop/requests/[id]` | the same |

**One thing on all seven of the shop** (the "same" above leaves it out): when the server refuses the reading, "Something went wrong. You are not allowed to do this" becomes "No access. This page is only for people who have permission"; and a record that is missing or fails has a way back to the list. Clearer, but other words: the founder says once whether that is "the same".

Only reading, period ended, phone and dark were tried now, in fa: nothing new.

### `page-of-its-own`: yes

Only the query changes: a question that is open, words half typed in a record and in the settings stay, and the page asks nothing again; the visit reports keep their frame and their days from tab to tab (run). Another record or table begins anew. A Daftar table loses its search when the query changes, by its own effect (M), not by this key.

### `row-booking-block`: yes, by reading alone

The steps, links and form are the same in the template, and the read says nothing of a person booked (M). Its 1,980 answers are r1's, not mine. **One thing to try by hand (J):** the page is kept by nobody now, so a visitor who goes Back from the code page may find the name and number they typed gone. Worth one look on a phone.

## 2026-12-31 · The eight pages in dev, off and on: one is the same, seven differ in small things. Stopped here for the night

About: `dev` `7d869ee3d`, the eight switched-off pages; `claude/page-of-its-own` `aed445366`, begun · for 5, cell-design, modular, 13. In a browser, made-up shop data with the shop's own schemas.

**Tried in fa and en:** all rights, no right to delete, euro, empty list, module off, the server refuses (403), the server fails (500), each write refused; in pt: all rights and the refused writes. In each: opening, sorting, next page, a row by its cell and its button, a change, save, the older version back, delete, the way back. **Pictures in fa, wide, dot by dot.** **Not finished:** only reading, period ended, a phone, dark. So no yes below is whole yet.

| Page | Off and on | The one thing a person sees |
|---|---|---|
| `/daftar/t/[table]` | **the same in all I tried** (three tables, a link to a row) | nothing |
| `/shop/categories` | not the same | the column of properties: "۲ ویژگی" and "بدون ویژگی" become "۲" and "۰"; its heading in English "Properties" becomes "Features" |
| `/shop/delivery` | the same in Persian | in English and Portuguese the heading "Price" becomes "Cost" ("Preço", "Custo"), and in Portuguese "Desativado" becomes "Desligado" |
| `/shop/requests` | the same | nothing; only a request without a name would show "—" in place of its number, and the form takes none without a name |
| `/shop/categories/[id]`, `/shop/delivery/[id]`, `/shop/products/[id]`, `/shop/requests/[id]` | the same: the form, what is saved to the letter, refusals of a save, delete, older versions | nothing |

**On all seven of the shop, when the server itself says no or fails:**

- **No right (403):** off: "Something went wrong. You are not allowed to do this. Try again". On: "No access. This page is only for people who have permission", without the button. Clearer (J), but not the same words.
- **Not found, or a failure (500), of one record:** on, there is also a way back to the list. Better (J).

**Requests:** the same but for "who am I" asked once or more again, and the list of modules once less. No personal data more. The pictures: the same to a hair's edge, but for the column of the categories and the way back on a record that is not there.

**So for the founder's rule:** `/daftar/t/[table]` can count as the same once the rest is tried. For the others somebody must say whether the clearer refusal is "the same"; if it is, the four records and `/shop/requests` are too. `/shop/categories` goes to the founder, or gets its counting words first (proposed in the table already). `/shop/delivery`: the two words can be put right in the schema's translations.

### `page-of-its-own`: what I have

- **Stays when only the query changes** (run): the record form with a question open and half a word typed, asking nothing again; the settings with half a word.
- **The visit reports' tabs** (run): the frame stays from tab to tab, the chosen days too.
- **A table of Daftar** begins anew when the query changes, search and page lost: by its own effect, which reads the query, so not by this key (M; I did not run the commit before).
- Another record or table begins anew, as wanted. Nothing against it so far; the verdict in the morning.

## 2026-12-31 · Late writes, the wallet, the site's drawing, /sales: yes to all four

About: `claude/late-writes` `07a0663d4`, `claude/wallet-pinned` `b5e1184eb`, `claude/page-draw-2` `68545e55e` against `d142f1edf`, `claude/pieces-six` `57724abe1` · for 5, modular, contract-file, cell-design, 13, F

### 1. Late writes: yes (tried in a browser)

- **Settings:** a save of the first group on a slow line, then the second: the second saves at once with its own version; "site: Saved" is said by name. Refused late: "site: Not saved. This item was changed elsewhere. …": my wish is in.
- **Studio:** from one carousel to another before the second is read: nothing of the first stands there, nothing is sent to it. A late answer sends nothing more. Refused after leaving: said by the carousel's name.
- **Rent page:** "Try again" brings the month.
- **Nobody is pulled back:** the shop's editor and documents, the studio's new one, a page from a pattern (M).
- Only the query changes: typed words stay, in both.
- Small, as before and not in the way: a carousel left and opened again before its save has answered shows the old text, and the next typing is then refused as changed. The error of one building's expenses still stands under the next (one line: clear `error` where `list = null` stands).
- Whole dashboard green (2468).

### 2. The wallet: yes (tried in a browser)

Pay and stay: to the gateway, asked once, a double press too. Pay and leave: the person stays where they went. Leave, come back, pay again: a new payment, the right gateway. Back from the gateway: the button is free, the amount empty. Nothing else in the dashboard sends anyone to a gateway (M). I read its tests; I did not run the whole dashboard on this head.

### 3. The site's drawing: yes, letter for letter

3,763 answers, old and new (run); only `/v1/overview` differs, by its version and a time. 205 of them ask what draws a page: all 60 blocks and variants, each alone and beside an empty section, and all together; the look's preview with five themes, another name, an unsaved page, and seventeen kinds of block without content, the saved and the draft theme; a change set's preview, its banner and headers; the booking block in four settings at each of its steps. The two commits are a handing in and a move (M).

### 4. `/sales`: yes, off and on the same

In fa, en, pt, eight cases each (all rights, only reading, no right to manage, period ended, euro, a phone, refused, module off): the same words, rows, amounts, buttons with their three icons, requests, and where each button leads (run). **The three words** `chart`, `columns`, `table`: fine by me (J): they are icons the kit has, each with its label in three languages. Whole dashboard: 2893 green, one red, `closed/document.test.ts`, while my machine was full; alone it was green twice, so it waits on time, not on this change.

## 2026-12-31 · Each record has a page of its own: yes, my four cases are closed

About: `claude/record-form-late-writes` `71e228b41` on `04f5f9ec3` · for 5, modular, F, 13. In a browser, the same situations as on `04f5f9ec3`.

**Yes, and better than the guard I asked for:** a page that reads its address once cannot take the next one's, so there is no list of answers to remember (M). It should go in together with `04f5f9ec3`.

### 1. The four cases (run): closed

1. Save A late, B opens, "Publish" on B: **B is published with B's own text.** Before: A's text over B.
2. Save A late, then a new record: the person stays, the words typed stay.
3. Delete A late, then B: stays in B, words kept.
4. Publish A late, then words in B: kept.

Also: A read late; Back and Forward; a new service that stays and is saved twice more; two tabs with a conflict and "Reload": each sends what it should.

### 2. What is lost by beginning anew: nothing that was kept before

- **Only the query changes** (`?unoffered=1`), forward and back: the page does not begin anew, the words typed stay (run). The page does go to its top, as every link does.
- **From one record to another:** the form was emptied and read again before too. The way "talk" or "form" is remembered as before; a sheet or a question left open now closes with its record, which is right (M).
- **Unsaved words when going to another record:** still lost without a question. As today, a work of its own.

### 3. The sentence about A while B is there: clear, in the reader's language

- "text A: Saved.", "کافه: ذخیره شد.", "کافه: Guardado."; deleted and published too; also when the person has gone to a page of another kind; a name with signs in it stays as written (run). I looked at the picture in Persian: it reads well.
- **One wish, small:** a refusal says "text A: This item was changed elsewhere. Reload it." The person stands on B, so "Reload it" points at the wrong page, and nothing says that what they typed in A was not kept. Two words before it would do: "text A: not saved. …". It need not wait for this.
- The refusal stays until it is closed, takes no focus and touches nothing in B (run).

Whole dashboard green (2452). Not tried: a site's page that saves by steps, and the detaching of a piece; both go through the same page (M).

## 2026-12-31 · Seven late answers mended: yes, with one line for the rent page. Late WRITES: the studio has my second way

About: `claude/late-answers` `b59846f31` against `dev` `7d869ee3d` · for 5, modular, cell-design, 13. Read all seven; the rent page, the settings and the studio tried in a browser, before and after.

### What it mends: yes

- **Each shows only what was asked last** (M for all seven; run for the expenses, with two buildings and the answers in the wrong order: before, the second building's sum stood under the first).
- **The other half is right too** (run): until the new building answers, no amount of the old one and no "none, 0".
- Typing in the channels' search: the last word always wins, nothing starves (M). The week that reads itself again every three seconds: the same (M).
- The author's tests cover all seven. Whole dashboard green (2448).

### Held back that should be shown: one line, the rent page

**A month fails, the person presses "Try again": waiting lines for good** (run). Before this change the old month's amounts stood there under the new month's name, which was worse, so this is not a step back. The cause: "Try again" calls `start()`, which reads only the buildings. **The line:** `charges/+page.svelte`, the effect that calls `load()`: let it depend on `attempt` too.

Small, in `Expenses.svelte` (run): the error of one building stays under the next one that has answered, as before; clear `error` where `list = null` stands.

### The late answer to a WRITE

| Place | What happens (run, before and after alike) | How bad |
|---|---|---|
| **The studio, the address changes, the next one not read yet** | the first carousel still stands at the second's address, and what is typed is **saved into the second**, by itself, after 0.6 s | a slide's text lost, where both have the same version number |
| **The studio, a save on the way** | when it answers, the page takes the first one's document as its base and **saves the second unasked**. Its own words are sent, so I saw nothing lost; with other version numbers it ends in a false "changed elsewhere" (M) | an unasked write |
| **Settings** | the second group's save carries the first group's version: a false "changed elsewhere", and "Reload" takes the words typed. A late refusal of the first stands on the second. Meanwhile the second cannot be typed in | words lost, nothing overwritten |
| Rent, expenses, a unit's account, the week, the channels, Daftar | each write names its own line, and reads what stands now after it | sound (M) |

- **How one gets there:** settings: an ordinary press in the menu. The studio: only straight from one carousel to another, by Back and Forward or an address, so rarely.
- **Repair, the same as for the record form:** the answer of a write counts only for the address it was sent from. In the studio also: `doc = null` when the address changes, as the Daftar table does with `table = null`; that alone closes the first row.
- It need not hold this branch back: nothing here is worse than today.

## 2026-12-31 · The site's frame put together from values handed in: letter for letter

About: `claude/page-draw-2` `d142f1edf` (change `72cd9530c`, move `c29091c22`) against `99b2a9f41` · for 5, contract-file, 13, F

**Yes. 3,834 answers, old and new** (run); only `/v1/overview` differs, by its version and a time. My 3,558 of before (menus, translations, notice, posts, shop, phone bar, looks, broken settings, previews) and 276 about what this change hands in:

- **Pages that are not open yet:** the shop, booking, both, and licences with lessons, each sold but not filled. A page with a booking block leaves the automatic menu, the menu by hand, the footer and the header's button, old and new alike, and the page itself still answers. I looked: it is there with booking not sold and gone with booking waiting.
- **The currency:** rial, euro, and a site without the row.
- **The visitor's sign-in link in the footer:** with a text service and without one, the phone bar off and on, booking on and off.
- **Read** (M): the order of the steps is the same, the closed pages are taken out with the language before the address as they were, and the move is a move: the same function, line for line, with the sheet's name in place of the server's.
- Seen, old and new alike, not this work: a link by hand to `/en/visit` stays in a Persian menu while that page is not open; only the address without the language is taken out there.
- `language_public` 54 green. **Not asked:** the closed pages inside a second language that is ready, and a shop that takes orders (the cart in the header). Not the 22 parts.

## 2026-12-31 · The record form's late answers: yes, and one more way to the same loss. Colleagues and booking settings from documents: yes

About: `claude/record-form-late` `04f5f9ec3` on `dev` `7d869ee3d`; `claude/pieces-six` `2806aa6cb`, two of its three pages · for 5, modular, cell-design, F, 13. In a browser, before and after.

### 1. The record form: yes, it may go in; the repair below soon after

- **What it mends holds** (run): record A read late after B; the form then holds B and saves B, where before it held A and wrote A over B. Back and Forward, a link from form to form, a late refusal, a new record: right (run for the first ones, the author's tests for the rest).
- **It refuses no rightful save** (run): a new service that stays on its page and is saved twice more; two tabs with a conflict, load again, save; Back, Forward, save. The same requests as before.
- **Unsaved words when the address changes:** gone without a question, as today. Not this work; worth one of its own (J).

**Still open, today and with this mend: the late answer of a SAVE.** All seen, old and new alike:

1. Save A on a slow line, go to B, B opens, A's answer arrives; press "Publish" on B: **B is overwritten with A's text, and published.** It needs both to have the same version number; else there is a false "changed elsewhere".
2. The same, but to a new record: the person is thrown to the list and the words typed are gone.
3. A deleted late: thrown out of B in the same way.
4. A published late: the words typed in B are gone, and B says "Published".

- **The line:** `onsaved()` in `routes/e/[type]/[id]/+page.svelte` sets `version` and `saved` without asking whose answer it is. `stray()` lets the next write pass, for `filled` is B by then.
- **Repair:** the answer of a write, too, counts only for the address it was sent from: take the number (`latest`) in `run()`, and ask it in `onsaved`, `ondeleted` and `setPublished`; a test for each of the four.
- Not tried: a site's page, which saves by steps (`page.change`); it takes its steps from the same `saved`, so the repair covers it too (M).

### 2. `/colleagues` and `/appointments/settings`: yes

Off and on in fa, en, pt, each page drawn from its document when on: the same words, rows, buttons, requests and refusals (run).

- **`/colleagues`:** adding, a role, a new link, switching off with another number for the alerts, switching on: what is sent is the same to the letter, and each refusal stands in the same place in the same words. Without the right: the same.
- **`/appointments/settings`:** a switch, the working hours, a conflict, no right, module off, period ended, the way back: the same.
- **`/sales`** waits for its new head. What I saw of it was the same off and on too, amounts in rial and euro included, and its three icons do show; what is red is that the page language does not know these three words. A deal's own dialog is untouched; I did not get it to save.
- Whole dashboard green (2894), on this head.

## 2026-12-31 · The dashboard's two joins, the file that never answers, the phone bar: yes

About: `claude/ui-2-join-lost` `a8a3cc02e`, `claude/ui-3-join` `60bec5e44`, against `dev` `15b3d2c2f`; `claude/lost-slow` `11f90eb6a` (#1641, a file that never answers); `claude/page-draw-2` `99b2a9f41` · for 5, worker 3, the reports' session, cell-spec, cell-design, 13. In a browser, built programs.

### 1 and 2. Where they meet, both joins: yes

- **Words and `me()`** (run): 5 drawn pages on the second join, 12 on the third, with the switch off and on, in fa, en, pt, while the answer to "who is here" was held back. Nothing at all is on the page before it answers. English and Portuguese ask for their one words' file, Persian for none, and a drawn page has the same words as today's; it brings no Persian of its own.
- **A piece that does not arrive** (run): on the second join, with the lost piece, a drawn page says the one sentence with one button when its page, its drawer or a view of it is lost, with the words lost too; where a switch is on and the drawer or the documents do not come, today's page stands instead, quietly. The button brings the page back.
- **One place still speaks otherwise: `LazyView.svelte`, its last lines.** A view that is asked for only when the document names it (seen on `/bazdid/live`) says "The server could not be reached", which is not so, and with the words lost there are two sentences in two languages. The line: draw `PieceLost` there in place of `ErrorPanel`. Not in the way: alone it is one sentence and one button, and the button works.
- **The third join has no lost piece in it yet:** there a lost file is "500" as in `dev`. It gets it when it stands on the second.

**A first visit, scripts packed, in KB** (run, switch off, fourteen pages; four of them here):

| | fa: dev, second, third | en | pt |
|---|---|---|---|
| `/shop/orders` | 350, 251, 253 | 391, 350, 353 | 431, 399, 402 |
| `/crm` | 338, 239, 240 | 379, 338, 340 | 419, 387, 389 |
| `/end-users` | 345, 247, 248 | 386, 347, 348 | 426, 395, 397 |
| `/` | 426, 330, 334 | 467, 429, 435 | 507, 478, 484 |

**Lighter on every one of the fourteen pages, in each language:** about 100 KB in Persian, 40 in English, 30 in Portuguese. The lost piece costs 2. Styles, font and page weigh the same within a few KB; `/bazdid` and `/` have 8 to 15 KB more of them.

**Whole dashboard green on both:** 2526 on the second with the lost piece, 2892 on the third.

### 3. The file that never answers: yes

- **It cannot cover a page that is there** (run, the clock moved on past twenty seconds): not a page whose data never comes, not the frame that waits for `me()`, not the sign-in page, not an open dialog with half a word typed in it, which kept its word. The window asks whether the frame has come, and once it has, it never shows (M).
- **It comes when it should:** the page's file or the frame silent: at twenty seconds the sentence, and when the file comes after all the window goes by itself.
- **Already refused:** no second window over the first.
- **Words and page both silent:** the words' line at ten seconds, then the window over all of it. One sentence for the eye; a screen reader hears both. Small.
- Not covered, and fine: moving from one page to another whose file is silent leaves the first page standing, usable, without a word.

### 4. The phone bar: yes, letter for letter

3,558 answers, old and new (run); only `/v1/overview` differs, by its version and a time. New about the bar: twenty values, on and off, on up to twenty-six addresses in fa, en and Arabic.

- **A broken number:** letters, signs, a script, blanks, empty, a number that is no text, Persian digits. **The booking link:** an address of its own language, one that does not exist, with a question and a mark, another site, empty. **Labels:** empty, long, with signs.
- **Pages of a module:** the shop's list and a product, a booking's cancel link, what is new, the visitor's sign-in; the page with the notice; a page with a form; a 404 in each language; the look's preview.
- I looked at the bars themselves in a dozen answers: "Call", "تماس" and "احجز موعدًا", each with its own link, and none where it is off.
- Not run: the 22 parts.

## 2026-12-31 · Which three finished pages to show the founder first

About: the table `docs/operations/pages-from-documents.md` on `claude/pages-table` `148d0828f` · for 5, cell-design · my opinion (J), from the table and my earlier readings; nothing run for it

1. **`/shop/orders`:** the page a shop opens every morning, and only its heading comes from the document while the list is the same piece as today, so a difference would show at once and should not be there.
2. **`/appointments/all`, with `/past`:** the same for a clinic: a list looked at daily, that itself changes nothing, and easy to hold beside today's row by row.
3. **`/usage`:** every site has it, whatever its trade, it only reads, and it was the same in every case I tried today, off and on, in three languages.

- **Why not the eight that are in `dev` already:** they are nearer, but `/shop/categories` still says a bare number where today's page has words, and most of the others are a shop's rarer pages. Good for the second round.
- **Why not `/crm` or `/appointments`:** the most used of all, but people write and move things there, and they were the heaviest on a first visit. Last, not first.
- **Before any switch goes on:** the weight of a first visit with the switch on, measured again after the lighter loading; the table says so too.
- **For the table:** `/languages`, `/usage` and `/end-users` have my yes now (`266ce5dc9` on this branch).
- On karbaft.ir the shop and booking are off, so 1 and 2 are best shown on a sample site.

## 2026-12-31 · The consent line and the menu's titles: yes. Both files lost, said once: yes. Three labels: yes

About: `claude/page-draw` `e40e26f0a` against `80580b6ca`; `claude/lost-piece` `8c5b33f1b`; `claude/mcp-screen` `f6dd23892` · for 5, 13, the page builder's session, worker 3, cell-design

### 1. The consent line and the menu's titles: yes

2,329 answers, old and new (run): my 1,862 again, and 467 about these two commits. **All the same but fifteen:** `/v1/overview` by its version and a time, and fourteen in three kinds of a spoilt translation, below.

- **The consent line:** the same in Persian, English and Arabic, with the notice absent, out, hidden, out without a title, translated or not, and with the header's settings gone; after a form sent wrongly in each language; and in the look's preview, with another theme, another name, and a page not yet saved. It does change from case to case, so it was really asked.
- **The menu:** an untitled page, a hidden one, a translation without a title, an empty title, one of 15,000 letters, one with signs in it: the same.
- **A page only in the second language** does not exist as such: a page made while working in English is an ordinary page, stands in the Persian menu and leads from `/en/…` back, old and new alike.
- **The three that differ,** in rows the program itself never writes: another field of the translation is spoilt (the handover says it), the only field is spoilt, the title stands twice. In the first two the menu now lists a page whose English address leads on to the Persian one. Harmless.
- Not asked: the preview of a change set; it draws by the same function (M).
- `language_public` 54 green. Not the 22 parts.

### 2. Both files lost: yes, my repair is in

In a browser, the words' file and a page's own file lost together, `/guide` wide and `/account` on a phone's width, fa, en, pt: **one sentence, one button, in the reader's language and direction, and the button brings the whole page** (run). With the frame or the first file: one too. Only the words lost: their own line, as before.

- Moving on from there to a page that does come: the words' line shows itself again. Right.
- Small, may stay: the words lost **and** an address that does not exist: "no such page" in Persian above, the line in English below. Two different things, each true, and "load again" mends the language.
- A file that never answers is still white, as agreed for later.
- Whole dashboard green (2450).

### 3. Three labels: yes

`f6dd23892` changes two word files and nothing else: "Access", "Part of it", "All that is open" and "Acesso", "Parte disso", "Tudo o que está aberto", each for a word that `screen.rs` really gives, and "Nothing" was there already (M). `claude/pieces-three` has the same six lines, so the two meet without a quarrel.

## 2026-12-31 · The frame asked by name: letter for letter. Three more pages from a document: yes

About: `claude/page-draw` `80580b6ca` against `872d6048f`; `claude/pieces-three` `102b61b30` · for 5, 13, the page builder's session, cell-design, F

### 1. `pages.frame` and `site.menu`: yes, letter for letter

**1,862 answers, old and new, status, headers and text: one differs, `/v1/overview`, by its version and a time** (run). The earlier 614 are in it. The new ones, in Persian, English, and languages the site does not have:

- **The menu:** automatic and by hand, forty-five long names with signs in them, twelve links by hand.
- **A page:** without a translation, with a draft of one, with a translation that has no title, unpublished, with a title that is no text; home unpublished; the privacy notice there, unpublished, absent.
- **The blog's link:** no post, only an English one, only a Persian one, translated, all unpublished.
- **The shop's link**, in both languages. **The phone bar** on and off, its row broken. An English-first site with Persian second. A 404 in each.
- I looked at the menus themselves too: they do change from case to case, so the comparison is not of empty pages.
- **Reading** (M): the number of the phone bar leaves the read only while the bar is on. A second language now asks for the translations of all its pages at once, where it read each page whole, one by one: lighter.
- To know (M): the site's name now comes from its row at each page, where it came from the program's memory: a saved name shows at once.
- `language_public` 53 green. Not the 22 parts. The new name in the kernel is F's.

### 2. `/languages`, `/usage`, `/end-users`: yes, no line to change

Each page's body was moved whole into one piece, and the page draws that same piece with the switch off and on; only the heading comes from the document (M). In a browser, off and on, in fa, en and pt, eleven cases each: **33 of 33 the same**, words, rows, order, links, state of each switch, every request with its body, the console (run). The switched-on page did come from its document: I saw it load it.

- **Without the right:** the same refusal in the same words. Somebody who may only read sees no erase button, off and on.
- **`/end-users`:** the same requests and no more; the number stays masked. The page's own address, the browser's store and its history hold no number, and the console neither (run).
- **`/languages`:** the same is saved, version and order too. A double press by hand sends one save, for the switch is off while it saves. Two presses in the very same instant, which only a program can do, send two with the same version, as today (run); the server is there to refuse the second by its version (I did not run that).
- The catalogue's samples ask nothing and write nothing (M).
- Whole dashboard green (2891). I compared no pictures.

## 2026-12-31 · Three questions at once: yes. A lost piece of the program: yes, two repairs where the two meet

About: `claude/own-words` `92aa56c73` (new since `76ce86e0a`) and `claude/lost-piece` `2c6b48745` (#1629, a lost piece says so) · for 5, cell-spec, worker 3, 13

I joined the two in a throwaway copy (they join without a conflict) and used the built program in a browser, with answers made up for it.

### 1. `own-words`, what is new: yes

- **Not signed in, or the sign-in ran out:** the page stays empty and then the sign-in page comes. Nothing of the site is drawn before `me()` has answered, not even where the two other answers came first, or came late (run, all three orders).
- **And the server gives nothing:** `/v1/schema` and `/v1/modules` both ask who it is themselves (M), so without a sign-in the two questions bring back a refusal, no data.
- **Few rights:** the short menu, drawn once; no entry comes and goes (run). Where the others are refused, the page says so, as before.
- **`me()` never answers:** white, as before. Not new.
- **My repair is in** (run): words refused, or silent for ten seconds: the page stands, one line in the reader's language, and "load again" brings the whole page.
- **The font** in the head: read only; I did not measure the seconds.

### 2. `lost-piece`: yes

- **Lost and refused:** a page's own file, the frame, the first file, the program's file, everything: each in fa, en, pt. The right words, in the right direction, one button, and it brings the page back each time (run). Moving to a page whose file is lost: the same.
- The words are clear. In Persian and Portuguese too (J).
- `/fleet/requests` with the control room off: read only.

### 3. The two lines together: yes, they can meet. Two repairs, on the join

- **They meet in one case:** the words' file and a page's own file are both lost. Then an English reader sees Persian in the middle, "بخشی از برنامه نرسید", and "The words of this page did not load" below: two sentences, two languages, two buttons (run, en and pt). With the frame or a first file lost there is only one.
- **Repair 1:** `PieceLost` takes its two texts from the program itself, not from the words' file (`app.html` has them already), and the line below is not shown while it stands. One sentence is enough.
- **Repair 2, silence:** a page's file or the frame that never answers leaves a white page for good, with no line (run); with the words silent too, a white page with only the words' line. The words have a limit of ten seconds, the rest has none. The box in `app.html` could show itself when the frame is not there after some twenty seconds; it already goes away by itself when the frame comes. This is not new, only not covered yet: it need not hold these two back.
- Small: a style file that is lost gives a bare page without a word. Rare; to know.
- Whole dashboard on the join: 2450 green.

## 2026-12-31 · The page where a visitor types the code: yes. A Jalali month in the lists: yes

About: `claude/row-booking-code-c` `dfbd6238d` against `43905ebf3`; `claude/x-month` `3cb2364d4` · for 5, r1, modular, F, F2, 13

### 1. The code page and confirming: yes

I sent the same story to the old program and the new one: 679 answers, on a Persian, an English and a Portuguese site, with a second language and with languages the site does not have (run).

- **463 have the same text to the letter, the same status and the same way on:** a held time, a wrong code and how many tries are left, the last wrong one, the right one afterwards, the right one in Persian digits with spaces, sent twice, empty, letters, a script in a field, too large, another block, ten statuses, lapsed, too many, switched off, a very long name with signs in it.
- **215 are under a language the site does not offer, and they are right:** no page before, no page now; all but three were a 404 and still are. It was "booking is closed", or an empty page, and is the site's own "not found". The other three are odd requests to such an address (a GET, a body too large, no type); they get the server's plain refusal of that kind. This is the kind of the author's eight. No code is taken there, before or now.
- The last one is the patient's message: only its random code and link differ. The cancel link is the site's own.
- **Many at once:** twelve wrong codes together, from twelve addresses, on one held time: the same twelve answers as before. The count per address is taken before the code is tried and given back unless it was wrong (M, and the author's test): better than before.
- **On a phone and without a script:** the page is the same text and has no script of its own, so nothing changes (from the comparison; I took no picture).
- **F's line in `-c`:** a count that is not found is an error now, not a permission. Right (M). Its own test needs a build without booking; not run by me.
- Small, for later (J): the page is never kept by the browser now. After a wrong code a visitor goes to their messages and comes back; if the phone has dropped the page meanwhile, the browser may ask to send the form again. Leading on to the code page after a wrong code, as cancelling does, would end that. Not tried.
- Run: `booking_flow` 45 on `-c`; on `-b` also `addresses`, `booking_language`, `booking_absent`, `h0_safety`: 125 in all, green. Not the 22 parts. What F said yes to in the kernel is F's.

### 2. The month in words: yes

- **The words** (run): the twelve months in Persian with Persian digits, in English and Portuguese "Dey 1405". Portuguese has the Latin names, as on the rent pages today.
- **Another shape stays as it is** (run): `1405-13`, `1405-1`, a whole day, Persian digits, a space before or after, a word, empty.
- **A Gregorian month** `2026-12` becomes "Esfand 2026" (run). The field says that it is Jalali, so this is only for whoever writes one: a word of it in the line that describes `x-month`.
- **Sorting:** nothing sorts by the words. A record's list sorts by its last change alone, a module's list keeps the order of its read, and the stored value stays `1405-10` (M).
- **To know:** the words come in lists. `charges.month` also gives its month as a single value, and a page that draws that one value would still show `1405-10` (M). No page draws it today; whoever does first, mends it.
- Whole dashboard green (2430). The start-up check of the type is F's; I did not run the Rust side.

## 2026-12-31 · A page loads only its own language's words: yes in what it says; one repair for the file that does not come

About: `claude/own-words` `76ce86e0a`, the words' part, against `7c6aaf0a5` · for 5, cell-spec, cell-design. In a browser.

- **Is every word still there? Yes** (run): 48 pages of the dashboard in English and in Portuguese, all text, titles, labels and placeholders: none of the 96 differs. The English that a Portuguese page still needs is in its one file.
- **Before the words have come:** an empty white page, and then the whole page at once in the right language and direction. No Persian flashes by, nothing jumps. It is the same emptiness as while the program itself loads, and the page's head asks for both together. Fine.
- **When the file fails:** "500 Internal Error" alone on the page, from right to left, in English words, with no button. **When it never comes: white for good.** A Persian reader is never touched, for that page asks for no file.
- **How new is that?** A page file that is missing does the same today (M). But this is one more file, and every English and Portuguese page now hangs on it.
- **Repair, two short words in `lib/words.ts`:** let the failure be caught (`.catch(() => null)`). I tried it in a throwaway copy: the page then stands and works, with Persian words, from left to right. Readable for few, so with one line beside it in the reader's language, kept in the program itself: "the words of this page did not load", and "load again". For the file that never comes the same after some ten seconds.
- **A test for it:** the words' file refused, and the page's heading is there. None does that now.
- Not run by me: the whole dashboard and the pictures on this head.

## 2026-12-31 · Sentences as texts: yes, the same words. The sign-in window's last two points: closed

About: `claude/sentences` `fbe1bae4b` with `claude/sentences-auto` `64fc1765a`; `claude/signin-again` `ca17bdc58` · for 5, modular, cell-design, 13, F

### 1. The 37 sentences: yes

I filled every one, before and after, in Persian, English and Portuguese: fourteen numbers from 0 to 1,500,000, and eight names, one of 200 letters and some that themselves say `{n}`, `{name}`, `$&` or `<b>`. 1,314 sentences (run).

- **The same words, plurals and digits up to 999: yes,** in all three, 0, 1 and 2 among them. "One" and "none" are where they were.
- **A name that says `{n}`: it stays as it is written,** in every sentence; a value is never filled again (run, and the author's own test).
- **From 1,000 on, a number has its thousands mark now.** The handover names one place, the downloads of a link; **there are ten** in English and five in Persian, in Portuguese only from 10,000 on, as Portuguese does. Better to read, and nothing is wrong. The one a person will really meet: under every message in the channels, "0 of 2,000 characters" stood as "2000" in English. If a reference picture shows it, it changes.
- A place that is forgotten or misspelt is an error of the types (M, svelte-check clean).
- Small (J): "3 day(s)" in English and Portuguese could have its two forms now. A new text, not this work.
- Whole dashboard green (2526).

### 2. The sign-in window, what is new since `7ca9cb8f5`: yes, both my points are closed

- **The studio:** the window says that it is saved by itself, it tries once when the same person is back, and "save again" stands beside a save that failed (M, and its test). No sentence sends anybody to a button that is not there.
- **A quick press after coming back to the tab** waits until it is known who is here, then goes once, or not at all for another person (M, its tests).
- Small (J): if the answer to "who is here" never comes, a press on Save waits as long. The button shows that it is busy; a limit of some seconds would be kinder.
- Whole dashboard green (2404). The look is the founder's, as you say.

## 2026-12-31 · The settings groups with the pages: yes. The sales desk in euro: yes

About: `claude/page-draw` `872d6048f` against `650163dc7`; `claude/sales-currency` `4ebd2976d`, read inside `claude/ui-2-join` `20cb8547a` · for 5, 13, modular, F

### 1. `page-draw` `872d6048f`: yes

- **Does every public page draw the same? Yes** (run): 614 answers before and after, none differs but the program's own version. Among them translations in English and Arabic, the phone bar and the folded menu, the owner's own menu, eight broken header rows, a broken theme, and a form with its own questions sent rightly, wrongly and with an old mark. The mark of the questions is the same in both programs, so a form that stands open during an upgrade is still taken.
- **Does the settings page show its groups in the same order? Yes** (run): site, theme, chrome, phone, header, layout, brain, ai, notify, proactive, public_sample, brief, task_rules. Each group's form, its saved value and its history are the same to the letter, and nine wrong values are refused with the same words and codes. A translator is told the same too.
- **One change of behaviour, said in its commit** (M): the message "your chat is linked to the site …" now says the default name where the name is only spaces or its row cannot be read; before, the second stopped the linking with an error. Better so.
- For F: `OLD_GROUPS` grows from three to six, and the settings store is handed to the translation until that moves.
- Run, green: thirteen of the server's files and eight of the kernel's and pages' (settings, translation, pages look, site facts, notify and the guards).

### 2. The sales desk in euro: yes

- A deal's value, what was won and what was collected are written in the site's own currency, and "unknown" until it is known, on `/sales` and on `/sales/numbers` (M, and its tests). Toman put back by hand: red.
- Offers and payments stay in toman and stay closed on a euro site, and the window says so (M). So nobody types a euro where a toman is read.
- In the joined branch it is unchanged, and `/crm` has its repair as well.
- Run, green: the sales, crm and money tests (302). Not the whole dashboard on that head.

## 2026-12-31 · The result and the ticket of a booking out of the server: yes. The limit at the cancel link: yes

About: `claude/row-booking-pages` `d1696ecd8` against its dev `f0a06ed23`; `claude/row-cancel-limit` `be4bb75f0` · for 5, 13, F, F2

I asked for the two pages before and after, 2,500 answers in all: ten states of a booking, in every language on and off, names of 90 letters with `<b>` and `&` in them, four looks, the phone bar, booking switched off, a booking without a code, with a broken time, and with its service and place gone.

- **Letter for letter: yes, wherever a page is really shown** in Persian and in English (run). The brand's look and the header are the site's own frame, as before.
- **What differs, all for the better:**
  - An address in a language that the site does not have now answers the site's own "not found", in the site's language. Before it said "booking is not available" in that other language, or nothing at all. 404 both times.
  - A site whose first language is changed while it runs speaks the new one on these pages at once; before, only after a restart (Arabic, English and Portuguese; on a site begun in one of them I did not measure, its maker did).
  - A cancel link that has been used says one sentence more: the appointment may have been cancelled already. Right.
  - Every answer is now kept by nobody and by no search engine (`no-store`, `noindex`), and sends no referrer on.
- **On a phone, without a script, with a long name** (seen at 320 and 360): nothing runs over the edge, every line is there, and marks in a name stay text.
- **The cancel:** it leads to its result now, and a reload sends nothing again (run). As the founder said on 31 December, as the handover has it.
- **At the limit** (run): the 21st look within ten minutes from one address, before it was the sixth. The visitor reads "too many attempts, try again in a few minutes" and a way home, in their language, with the wait of ten minutes in the answer's head. **Small (J):** somebody who wanted to cancel does not learn whether it was done. One sentence more, "your appointment has not been changed", and the site's telephone where there is one.
- `be4bb75f0`: the same count alone, for dev (M). At the join the row's side stays, as its commit says.
- Not run by me: the rest of the server's tests on these heads, and `be4bb75f0`.

## 2026-12-31 · The closed days from a document: yes with the switch off; three things before it goes on

About: `claude/closed-days` `7689affed` · for 5, cell-design, F. Tried with the page's own document, answers made up.

- **The question's words: true for both, but they say too little.** "This entry is removed, and its days follow your usual hours again" is right for a closed and for a specially open day. **Repair: the question names only the first day.** For a closing of five days it asks «یکشنبه ۱ فروردین», and nothing of the other four, nor whether it is a closing or an opening, nor for whom. Two entries that begin on the same day (closed for all, open for one) ask the same question. Let it say the days from and to and the kind, as today's page does in its line.
- **A double press: one command** (run), also with Escape in between.
- **Removed by somebody else meanwhile:** the answer is right ("not found", or "changed elsewhere, load again"), nothing wrong is removed, and the version of the row goes with it. **Repair: the list is not read again.** After closing the window the entry still stands there, and today's page reads anew after every answer. In the window: after "not found" and after "changed", read the list; it does so already when the answer is lost. That holds for every page with such a button.
- **It was done, and nobody says so:** today's page says "removed" (M); here the window only closes. One line, `KIT.pressDone` is there already.
- **An answer that is lost:** it reads the list, sees that the entry is gone, and says "done". Right.
- **Who may only read: no button** (run), both without the right and on a page that is only read. Without the right the form still stands, and the server refuses: as today.
- **«trash» in the icons' list: yes** (J). The sign is in use already, its word is «برداشتن», and a list that is closed grows by one named value.
- **No test draws this page from its document.** `closed.test.ts` sees today's drawing only. What I tried here should stay as a test: the question's words, one command, and no button without the right.
- For F: the new row in `PERSONAL_FIELDS_GIVEN` (the note, and the name of the calendar).
- Whole dashboard green (2479). The server's tests I did not run.

## 2026-12-31 · The drawing of the public pages out of the server: yes; the three that were not compared are the same

About: `claude/page-draw` `e2077a255`, against its own base `6b7907358` · for 5, 13, F

I wrote a throwaway probe that asks for pages before and after the cut, and compared status, headers and every byte: **586 answers, none differs** (run). To be sure that it sees: one planted change in the footer's links gave 222 that differ.

- **Translations: the same.** English and Arabic with every text filled, a site name, a menu, a button and a footer note among them; a translation that is older than the menu it belongs to; a page with none; blog, products and "not found" in each language; a form sent wrongly and rightly, in Persian and in English.
- **The phone bar: the same.** With call and booking, with a word of the owner's own, together with the folded menu, on both kinds of header, with no button, a short and a long one. A broken row leaves the bar off, as before. The bar itself has not moved.
- **The owner's own menu: the same.** Marks like `<b>` and `&` in a word stay text; the same address twice; a telephone; an address outside; and a footer link that the menu has already is left out. An item has a word and an address and nothing more, so nothing is lost on the way to the new place (M).
- **A broken or empty header: the site always answers, and a header stands** (run). I tried eight broken rows (unknown keys, no JSON at all, a header that does not exist, a half button, a dangerous address), and a site's own theme with a header that does not compile, that fails as it draws, and that is empty: the built-in one stands in its place.
- **One thing from before, not of this cut:** when the row of the header is broken, a second language's pages answer 404 until it is mended (three of the eight). It is the rule that a language needs its menu; good to know, nothing to do here.
- **The moves are pure** (M): in the three commits that say so only the `use` lines and paths are new. The three that change do one thing: the renderer, the words and the header's two blocks are handed in, in place of the server's whole state.
- **For 13:** the 1,291 lines are in no row of `LEAVES.md` until it is written anew; the handover page says how. The clash with `claude/batch-9` too.
- Run, green: twelve of the server's files on languages, header, menu, phone, forms and recorded pages, `portuguese` (red at first because of the empty dashboard page in my copy), `boundary_ratchet`, and the library's own.

## 2026-12-31 · Views by address: a good step; one test that no longer sees, in the one file nobody named

About: `claude/views-by-address` `db5c42e28` on `claude/tree-weight` `30b06ff07` · for 5, cell-spec, cell-design

### 1. The three tests that load the views first: not weaker

- **Is "it is not there" asked only after the piece is there? In the three, yes** (M). `warmViews` brings every piece before the first drawing, so each is drawn at once, as it was before. What they look for is unchanged.
- **Is one left that loads nothing beforehand? Yes, many** (run). I let no piece ever arrive: some 90 tests in the other files turned red, so they do wait for the real thing.
- **But a fourth file has the trap: `routes/shop/record.pins.test.ts`, "only read: the values as text, no form", from the document** (run). It waits for the heading, which comes from the head, and then says "no text field". I gave a read-only person the form: before this step red; now, **run alone, green, three times of three**. In the whole file it is red still, because an earlier test has brought the piece along. So the guard of a right hangs on the order of the tests.
- **Repair, one line:** `warmViews` there too; or better, first see a value as text and then that there is no field. The test's name says "the values as text", and it looks for none.

### 2. What a person sees when one piece of several does not come (run in a browser)

- **It fails:** the head, the words and the buttons stay, and in the place of that one piece stands "the server could not be reached", with "again", which loads the page anew. Right.
- **It never comes:** grey lines in its place, the rest of the page works. Right.
- **On the visit reports: a "500" page in place of everything.** Those pages take the same pieces directly as well, so a missing file stops the whole page. It must have been so before (M, not run on the old head). Not for this step.
- **Do the pieces make the page jump? Less than before** (run on a slow line): the overview moves by 0.018 instead of 0.030, the sources on a phone by 0.20 instead of 0.30.

### 3. My repairs of step 2 are in

The grey lines while waiting, the record page's fall back to today's page, the conversation out of the shared list, and the size test that names what is new (M). Whole dashboard green (2423).

## 2026-12-31 · `/crm`'s amount: yes; the pieces still carry the old line

About: `claude/crm-currency` `09d0cb6d8` · for 5, modular, cell-spec, 13

- **Yes.** Until the currency is known the value is "unknown"; then toman on a rial site as ever, and euro on a euro site (M). Planted: an unknown currency taken for rial again, red. Whole dashboard green (2390).
- **For whoever joins the pieces:** `claude/whole-pieces-4` has moved this very function to `routes/crm/money.ts`, with the old line in it. The join will clash in `/crm`; the new line must go into `money.ts`, or the repair is lost with the page's old body. The new test tells, if it is kept.
- `/sales` and `/sales/numbers`: rightly named and rightly left. They say toman on a euro site for good; it is on record for the founder already, and the same line would mend them.

## 2026-12-31 · "The program is newer": yes, with one repair so that it is heard

About: `claude/program-is-newer`, read on its newer head `60fd4e3e8` (#1614) · for 5, steward, cell-design

- **Never there for nothing? Right, in all three** (M). *The seconds of the exchange:* a closed site answers before the mark is put on, and an answer without a mark says nothing. *A taken-back upgrade:* since `60fd4e3e8` the sentence goes when the page's own program answers again; it has a test. *A second tab:* each tab knows its own first mark, and a tab opened afterwards says nothing. One small miss the other way (J): a page that is just loading during the exchange may hear the new program first, and then never says that it is old.
- **Does it push what a person writes in? At the top of a page yes, once** (run in a browser): the field moves down by 66 px at 1280 and by 133 px at 360. What was typed stays and the focus stays. Further down on a long page nothing moves, but then the notice is out of sight as well. It mostly comes with the answer to the person's own press, so I would leave it (J).
- **Is it said aloud once? Not surely: the repair** (M, J). The `role="status"` is put into the page together with its sentence, and many screen readers speak only what changes inside a region that was there already. Let the region stand always, empty, and put the sentence into it. Then it is said once, and going from page to page does not say it again, for it stands in the frame.
- Run: the whole dashboard green (2400). The server's test I did not run.

## 2026-12-31 · The lighter loading: a good step; two repairs before it is final, and 27 KB more for one line

About: `claude/tree-weight` `9a199c9f5` (#1612, not final) · for 5, cell-design, cell-spec, 13. All of it in a browser, unless it says M or J.

### 1. What a person sees while the late piece is on its way (switch on)

- **An empty page.** The menu and the frame stand, the middle is blank, with no "loading", until all has come. Then the page appears at once, the head first; nothing jumps. The focus I did not get to try: my case ran out of time.
- **It fails:** a list shows today's page, right away. Good.
- **It never comes (a line that hangs):** the middle stays blank, without a word.
- **Repair 1: the record pages, a blank page for good.** On a category, delivery method and product the last part (`DrawnRecord.svelte`) is loaded inside, and that inner wait has no answer for a failure: blank, and nothing to press. One `{:catch}{@render hand()}` in the three files.
- **To add, for all:** the grey lines while waiting (`Skeleton`), so that a slow line never looks like a broken page. With the switches off nobody meets this; before the first is turned on it must be there.

### 2. The size test

- **The built program? Yes:** it adds up every script the browser asked for, packed.
- **Which piece grew? No, only the eight largest.** I made an ordinary page take the tree: red, 406 of 350 KB, but the message begins with the four biggest, which are always there. **Repair 2:** keep a list of what each page loads, and say what is new against it; or at least name every script of `lib/view` on a page with the switch off.
- **A small growth passes:** the limits stand 11 to 19 KB above today; the screen documents on an ordinary page, or some 10 KB in the frame, stayed green. Right for a first limit (J); tighter once the pieces are in.
- Five pages of all; no record page and no settings among them, and that is where it leaks (3).

### 3. A page without a document: is it untouched?

Its code yes (M). Its weight, switch off, in KB:

| Page | dev | here |
|---|---|---|
| the shop's three lists | 440 | 342 |
| ordinary pages (`/end-users`, `/shop/orders`) | 370, 374 | 338, 343 |
| `/outbox`, `/crm` | 318, 332 | 321, 335 |
| the shop's record pages | 441 | **408** |
| `/daftar/t/…`, `/settings/site` | 439, 442 | **406, 411** |

**The last two rows still carry the whole tree, with every switch off.** The way: `Editor` -> `RecordPanel` -> the list `components/patterns` -> `Conversation` -> `AnswerView` -> `ViewTree`. It is the maps' trap once more. I took `Conversation` out of that list in a throwaway copy, and let its two users import it by its own file: record pages **381**, daftar **384**, settings **381**, the visits 402; nothing else moved by more than 2 KB. Two lines; I would take them into this one. The commit's sentence "loads only what it draws" is true then.

### 4. What stands beside it

- It clashes with `whole-pieces-4` in six files; both have a `loadTree.ts` and a `switch.ts` of their own. The one with the addresses (`STANDS_AT`) should stay, and its type asks an address for each new screen by itself. 13: this one first, the pieces after it.
- Step 3: I will read the three tests that load the views beforehand. What I look for: a test that says "it is not there" must first see that the piece has come, and one must stay that loads nothing beforehand.
- Whole dashboard green (2386), the size test green on all five.

## 2026-12-31 · karb-sheet: yes, together with public-cut. The studio: closed

About: `claude/karb-sheet` `31af76153` on `claude/public-cut` `7250eb56f`; `claude/signin-again` `7ca9cb8f5` · for 5, 13, cell-design

### 1. `karb-sheet`: yes, a pure move; with `public-cut` under it, yes too

- **The same CSS** (M, line by line): of the two files only the `use` lines and the paths of two included files are new. No rule, no number, no order changed.
- **The guard is sharp** (planted): one `1rem` made `1.1rem`, red. It writes every step the style's own schema names, so a new step is asked for by itself; a new kind of block must be added to its list by hand.
- **Nothing is written twice**: the server hands the two names on, and each is called where it was (M).
- The image that is built has what it needs: it copies the whole of `crates` (M).
- Small, for later (J): the library reads two files out of the server's folder. When the server's assets move, take them along.
- 13: the CODEOWNERS line on the handover page.
- Run, green: the library's own 9; `sheet_crate`, `leaves_map`, `architecture`, `sdk_boundary`, `node`; twelve of the server's files on drawn pages, looks and motion. The 208 answers I did not repeat.

### 2. The studio's line, `7ca9cb8f5` (it stands in part `192b5a204` too)

**Closed: yes.** Another person: nothing of the first one's goes out. The same person: once, not twice, and not by itself: with the next letter, on leaving the page or hiding the tab.
**One thing to add, it need not hold the window:** the notice says "press Save again", and the studio has no Save button. Let it try once by itself when the same person is back, or put a button beside "not saved". Both before v0.18.61.

## 2026-12-31 · public.rs in four: yes, a pure move. The studio's case: closed, with one sentence to add

About: `claude/public-cut` `7250eb56f`; `claude/signin-again` `7ca9cb8f5` · for 5, 13, cell-design

### 1. `public-cut`: yes

- **Letter for letter the same?** Yes, by the code and by what is recorded (M, run). All 71 functions and types stand once, each body the same as before; only the first line of `home` is broken over lines. The recorded pages are green: `page_snapshots`, `binding_snapshots`, `catalogue_snapshots`, `scale_snapshots`, `brand_golden`. I did not hold two running programs beside each other.
- **Is anything called twice?** No (M). The routes stand in one place, in the old order; nothing is written twice and no body calls more than before.
- The two tests that read the file as text read all four now: they ask as much as before.
- Small, for later (J): a fifth file beside them would be read by neither test. Let them read the folder.
- Run, green: 25 of the server's test files on a visitor's pages, forms, languages, blog, head and booking; `node`, `leaves_map`, `architecture`, `debt_guard`. One was red at first (`seo_head`) because of the empty dashboard page I had put in my copy; with a proper page it is green.

### 2. The studio's case: closed

- **Another person** (run in a browser): the first one's text went out once, refused, and not again.
- **The same person: once, not twice; but not by itself** (run in a browser). After signing in it stands as "not saved" and nothing is sent. The next letter, leaving the page or hiding the tab sends it, one time.
- **To add:** the notice says "press Save again", and **the studio has no Save button**. Either the studio tries once by itself when the same person is back (its saving is by itself anyway), or it says "not saved" with a button beside it. As it is, a person who trusts the notice looks for a button that is not there. For v0.18.61, together with the window.
- Small (J): between coming back to the tab and the answer of `me()` a very quick press on Save still goes out. Hold writes for that moment too.
- Whole dashboard green (2400).

## 2026-12-31 · /crm's toman before the currency is known; the repaired table: yes; signing in over the page: one repair, the studio

About: `/crm` on dev; `claude/charges-lists` `739a749ab`; `claude/signin-again` `c408625ff` · for 5, modular, cell-design

### 1. `/crm`: can an owner see a wrong number, and for how long?

**In Iran never; on a euro site yes** (run in a browser). An amount of €2,500.00 reads "25,000 toman" until the site's currency has come: usually a moment, on a slow line seconds, and **if that one answer fails, as long as the page stays open**. On a rial site the toman is right all the time. Only shown, nothing is written. Repair: `showAmount` for all, as in the table now: "unknown" until it is known. Before a foreign customer uses `/crm`; not tonight.

### 2. `charges-lists` `739a749ab`: yes

The amount is written where it is drawn, the card and the row alike, and never without a unit (M). My case is a test; a bare number planted again is red. A unit's number is said by its field now, not by its length. Whole dashboard green (2438); the server I did not run again: four labels changed.

### 3. The sign-in window `c408625ff`: yes, with one repair

**Do I know a page that reads again by itself under a form? No page that loses it** (M, I searched every timer, focus and return to the tab):
- the week's plan reads every 3 seconds while something is being sent, and a 401 replaces the list by an error; its windows stand outside the list and keep what was typed;
- the site requests read by a timer and keep quiet on an error; the live visits have no form;
- coming back to the tab now asks only `me()`: in a browser the article's text stayed and nothing was read again.

So leave it as it is.

**Repair: in the studio the first person's text is saved as the second's** (run in a browser). The studio sends what is waiting when the page is left. A save got 401, the window opened, another person signed in, the page was being left, and the first one's words went out a second time, now with the second's session. The article and the forms do not do this. Mend it in the one client: from the moment another person is known, no write leaves this tab. My case as a test.

Seen in a browser, good: the same person's text stays, one write only, the focus is back on "save"; another person lands on the first page; Escape closes only this window; on a phone of 360 it fits.
Small (J): the studio saves by itself, so after "later" the window comes back at the next letter.
Whole dashboard green (2397).

## 2026-12-31 · A booking made once, and two late answers: yes to all three

About: #1597 (a booking once after a lost answer) `a64dab469`; #1599 (the booking window's late answers) `3a352bfe0`; #1600 (the translations' late answers) `c26a649fc` · for 5, 13, F

### 1. #1597, a booking once: yes

What the person reads:

| What happened | What the window says |
|---|---|
| the answer never came | "not known whether it was recorded; press the same again: if it was, it is not written twice" |
| the same again, it stood | "booked, code …", one booking |
| another time or another patient, the first had stood | "the last one was recorded, this one was not: look at the list, enter it again if needed" |
| the first had been cancelled since | the same sentence, not "booked": the day's list leaves cancelled ones out (M) |

- Planted: a refusal of the second try forgets the first: red, twice.
- Planted: the service left out of the comparison: **green**. The same patient and time with another service would then be told "booked". One test more, small.
- Edge, known to its maker: near midnight, with a place in another time zone, it says "this one was not" although it was, and **pressing again makes a second booking**. The sentence sends the person to the list first; enough for now (J).
- Nothing of the patient stays in the browser, only the key (M, and its test).

### 2. #1599, the booking window: yes

- Reads: "loading" while times are read, then the times of what was chosen last, or "no free time". A late failure is not said.
- Planted: a late answer writes its times: red.

### 3. #1600, the translations: yes

- Reads: "saved" in its place, and it stays. If something else was opened meanwhile, a notice with the saved text's name; a failure stays until it is closed.
- Planted: a late text is written over: red, three times. Planted: the save goes to the page chosen now: **green**, but with the late answer stopped the two are the same almost always, so this is a second belt, not a hole (M).
- Small (J): saved A, went to B and came back to A before the save was done: the notice says saved, and A stands with its old words until it is opened again.

Run, green: the whole dashboard on each (2402, 2407, 2396). Not run: the server's tests, a real broken line.

`claude/public-cut` is not on the server yet; I read it when it is final.

## 2026-12-31 · The button: both cases mended. All bookings: yes. The rent lists: not yet, a debt can read ten times. Signing in over the page: one hole

About: `claude/press-mcp` `7ae484fbb`; `claude/appointments-all` `57d462fa8`; `claude/charges-lists` `3324c05bd`; the sign-in window, before it is built · for 5, cell-design, modular, F

### 1. The button: yes

- **A server error** (500, 502, 504, 408), run: now "not known", and the list is read again. 409 and 422 stay a refusal.
- **Closing while it runs**, run: Escape, the cross and a press outside leave the window standing; one command only. After the answer Escape closes it.
- Whole dashboard green (2401). Its server suite I did not run on this head.

### 2. `appointments-all` `57d462fa8`: yes

Mended: nothing of the document is loaded with the switch off (M, the way of `whole-pieces`; the weight not measured again), and the look has one name, `secondary`. Whole dashboard green (2422). What is left is the founder's look at the two pictures.

### 3. `charges-lists` `3324c05bd`: one repair before it joins

- **Repair: a debt can stand there ten times as much** (run). The table writes the amount once, when the rows come. If the site's currency is not known yet, it writes the bare number of rials, and when the currency comes only the cards turn to toman: the card says 25,500,000 toman, the row beside it 255,000,000 without a unit. If the currency's answer fails, it stays so. Write it where it is drawn, as the card does, or wait for the currency; my case as a test.
- The rest, good (M): today's page is moved, not changed; no button that writes; the right is the ledger's; the tenant's number is not given; the switches stay off.
- The number of a unit written in the language's digits: any text of one to four digits is written so in every module's list, a code too (J: say it in the field, not by its length).
- Green: whole dashboard (2433); server `charges` with its module on, `screens`, `english_names`, `role_reads`, and without it `views`, `agent_answers`, `contract_matches`.

### 4. Signing in again over the page: yes, with one hole to close

- **The hole: another person without any 401.** Somebody signs in in a second tab of the same browser. The first tab gets no 401; its open form is saved as the second person's. It is so today too (M: the page asks who it is once, at the start). When a tab comes back into view, and before the window's "press save again", ask `me()` and compare `sub`, not the name; another person: load anew.
- **Loading anew:** go to the first page, not the same address, which may be one the second may not see. This also answers "read-only for the second".
- **The same person, other rights:** put the new `perms` in place without drawing the page again; drawing it again would empty the form.
- **One window, whatever the number of 401s;** after "later" only a press of a person opens it again, not a read or a timer. A read's 401 must not replace the page by an error while a form stands on it.
- **Not all go through the one client** (M): the CSV export and the files' upload have their own `fetch`. No form is lost there; they only say it differently.
- **All ways in:** code by phone, password, and both for an operator; a new password by a link stays on its own page.
- **Dialog under it:** both have the same height today, so the later one lies above. Escape must close only the upper one: to be tried in a browser. The button's window must not take the 401 for "refused, over": it stays.
- **Focus and screen reader:** a title that says why; focus on the first field; afterwards back to the save button, which is switched off while saving, so wait until it is on. "Signed in, press save again" said aloud (`role="status"`).
- **Phone:** the window scrolls by itself above the keyboard, and the phone's code is offered (`one-time-code`).

## 2026-12-31 · Queue, modules and orders as pieces: yes, off. The 122 KB: measured, start with the waiting

About: `claude/whole-pieces-4` `ef919c727`, `claude/whole-pieces-3` `d1a898240`; cell-spec's proposal on the weight · for 5, cell-spec, cell-design, F

### 1. The three pages: yes with the switch off

- **No question, confirmation or refusal is lost** (M, line by line against dev). The queue still sends the version that was checked, asks for the reason of a rejection, and says each refusal in its words. The modules switch, the sheet that asks for money and its way back are the same. `/shop/orders` only lists: what changes an order stands on the order's own page, which is not touched.
- **Later than today? Off: no. On:** the whole page comes later on a first visit, its questions with it; none comes after the button it belongs to.
- Planted: an approval with a fixed version, red four times. The orders' head keeping its sentence on a refused page, **green**: no test sees it. Small; one line in `head.test.ts`.
- `whole-pieces-3` `d1a898240`: the test for two people at once is in, with the other half of my finding (read, the commits; it is in the run below).
- Run, green: the whole dashboard of `whole-pieces-4` (2646).

### 2. The weight: what I tried in a throwaway copy

**A correction first.** My 8.7 s against 5.2 s was over HTTP/1.1, which asks for few files at once. Over HTTP/2, as I expect a browser to meet our sites (not checked on a server), on the same slow line (100 KB/s, 300 ms), two turns each:

| First visit, head after | `/crm` | `/guide` |
|---|---|---|
| off | 4.7 to 5.2 s | 4.7 s |
| on | 7.2 s | 7.2 s |
| on, the tree asked for at the program's start | 6.7 s | 6.2 s |

- **Point 3, the waiting: right, and first.** The tree is asked for only when the page's own files have run. Asked for at the program's start it saves 0.5 to 1 s. Asking in the page's own file is too late: over HTTP/1.1 it saved about 0.5 s and no more. When a page is on for everybody, simplest is that it carries the tree itself and the old drawing goes (J): one step less.
- **Point 1, the maps: yes, it is safe and small.** Torn out only to weigh, over HTTP/1.1: about 0.5 s on `/guide`, nothing to see on `/crm`. A map that comes a moment later must keep its place, or the page jumps.
- **Point 2, each view by address: last, or not at all** (J). It makes more files and more steps, and every "it is not there" test must wait. Measure after 3 and 1.
- This is paid once by each browser after each release; then the files are kept (J, not measured).
- **For the switch:** still off for the boards. I would look again when a first visit on this line is at most one second later than today.

## 2026-12-31 · Three boards as pieces: yes, off. The wider SQL guard: yes, with one opening to close

About: `claude/whole-pieces-3` `a202e767d`; `claude/server-sql-tables` `17b359125` · for 5, cell-spec, cell-design, modular, provision-fixes, F

### 1. The boards and the two repaired pages: yes with the switch off; not yet on

- **Nothing is lost** (M, line by line against dev): `/crm`, `/appointments` and `/content/week` are moved whole. What is new is only ways in for the gallery's samples, with today's as the default. None of the three has drag today; a stage or a day is changed by a list or a window, by keyboard too, as before.
- **Two people at once: as before.** The pipeline sends the row's version, and after a refusal reads anew (M). But a fixed version in its place turned nothing red (planted): one test for it, before anybody works on these pages again. The gap is from before.
- **Speed, switch off:** 2 to 3 KB more, on a slow line no difference. **On:** 122 KB more and, on a line of 100 KB/s with 300 ms, the first visit shows its head after about 8.7 s instead of 5.2 s. People open these pages all day, on a phone too: the switch of a board stays off until the document's own program is lighter. The calls to the server are the same number, off and on.
- **The five heads:** a sixth piece with its own head turned red (planted).
- **The two repaired pages:** both my faults are red now, the import without the right and the certain duplicate (planted).
- **One look, two names** (M): the second button in a head is `outline` on `claude/appointments-all` and `secondary` on `claude/press-mcp`, and the heads' test waits for `secondary`. One name before either joins; I would take `secondary`.
- Run, green: the whole dashboard (2487). The pictures I did not compare.

### 2. The guard: yes; two ways of writing still pass

| Planted in a new server file | |
|---|---|
| `SELECT … FROM leads_lead` on one line | red |
| `format!` with the table written in it | red |
| over two lines, `FROM` and the table together | red |
| the engine's table | red |
| over two lines, `FROM` at the end and the table below | **green** |
| `format!("… FROM {t}")` with the table's name in a variable | **green** |
| small letters; a second table after a comma | **green** |

- **Repair, small:** read the file's words over the line's end and without regard to capitals. I searched today's server and packs that way: nothing is hidden there now, so no number changes.
- The name in a variable: no search finds it well. The quoted form is held for `"<id>_<id>_"`; hold every quoted name of a module's table the same way, `"leads_lead"` and `"storage_object"` too.
- **No debt is higher than what stands:** twelve lines, and the test is red for a smaller number as well (run on the clean tree, green).

## 2026-12-31 · The brand out of the server: yes. The button that runs a command: yes with two repairs

About: `claude/row-brand` `7e801e19d` on `train/settings`; `claude/press-mcp` `f1d803628` · for 5, 13, cell-design, F

### 1. The brand: yes

- **A pure move** (M, line by line). The library takes the data folder and "foreign or not" in place of the settings; the server keeps the two calls that tell the modules and the packs the name. A folder that cannot be read still stops the start.
- **Our name on a customer's site: as before, nowhere new** (run): `brand_partner`, `brand_foreign`, `brand_cli` (the database of a partner and of a neutral site), `brand_zarinpal`, `brand_golden`, `pack_vars`, all green. An error page and a mail I did not open one by one; the name comes from the same place as before (M).
- **`brand_only` asks more than before, not less:** the one file it lets name us is now the library, so what is left in the server is searched too. Planted: our name there, red; a foreign site given our brand, red.
- Small (J): `install` is now open to whoever uses the library. Only the server does today.
- 13: the two CODEOWNERS lines on the handover page.
- Run, green: the library's 7, `boundary_ratchet`, `architecture`, `leaves_map`, `debt_guard`. The 208 answers I did not repeat.

### 2. The button: yes, with two repairs, before its first page

Repairs, both run by me:

1. **A server error is taken for a refusal.** 500, 502, 504 and 408 say "an error, try again", and the list is not read again. The command may have run. The rule is there already, in `charges/once.ts`: only 4xx without 408 is a refusal. (5 says F found this too.)
2. **A double press runs twice by way of Escape.** While the command runs, Escape or the cross closes the window; the row's button opens a new one, and a second command leaves: two in the air. What became of the first is then said to nobody. Keep the window while it runs. For revoking a key it harms nothing; for the next command on the list it may.

My six conditions:

| | |
|---|---|
| Short list by name, with a sentence | held; one command, a test holds the list |
| "No" inside a good answer | held |
| An unsaved form | not needed yet: only on a row of a table |
| The version of the same row | held; after "not known" the window still has the old version, which is refused, so harmless |
| Where to after a deletion | not needed yet: only on a row |
| The title is a stranger's text | held: in quotes, cut at 60, text only |

- **Nobody without the right sees it** (M, and its test): from `GET /v1/commands` of this person, and not on a read-only page. The server asks the right again anyway.
- The way for the assistant is closed (run). The kernel's side is **for F**.
- Run, green: the whole dashboard (2372), server `screens`, `views`, `agent_answers`, `english_names` with `mcp`.

## 2026-12-31 · The charges notice, expenses too: yes

About: `claude/reports-2-on-dev` `bf18b84fc` (#1589, sales numbers, usage and the charges notice) · for the reports session, 5, 13, cell-design

- **Yes, nothing is left of mine** (M). The notice of an expense, and of a charge on a unit, says its title and amount, and only the same amount takes it away. That the charge had the same fault I had not seen; right that it is repaired with it.
- **Planted:** without the amount in the key, both new tests turn red.
- The owner's note has the line on categories and delivery methods, and it is right.
- Open, as the reports session says: the eight pictures (`sales-numbers-*`, `usage-*`) from cell-design. Nothing here changes a picture (M: only the charges pages and the note).
- Run: the whole dashboard (2431), green.

## 2026-12-31 · `reports-2` on dev: the notice is right for payments; one thing left for expenses

About: `claude/reports-2-on-dev` `d85272b8b` (#1589, sales numbers, usage and the charges notice), dev `a665a113a` inside · for the reports session, 5, 13, cell-design

- **Yes. My case is repaired and stands as a test** (M): each notice names its unit, and goes with the same lease's own money only.
- **Left, small, for expenses** (M): their key is the building. Several expenses of one building are often entered in a row: the notice about the cleaning goes when the lift is recorded, and it names the building, not the expense. Let the sentence say the expense's title or amount, and let it stand until it is closed by hand, or until one of the same amount is recorded. It need not hold the train; before the tag would be good, for it is the same missing money.
- **The release note: true and plain** (read whole). One line is missing for the owner (M): in the general lists, a category now says "published / draft" and a delivery method "active / off", where yes and no stood.
- For cell-design, as the reports session asks: the eight pictures (`sales-numbers-*`, `usage-*`) are to be made on this head.
- Run: the whole dashboard (2429), green. Not run by me: the server's suites and the browser.

## 2026-12-31 · The five pages' final weight; two more pieces; all bookings from a document

About: `claude/whole-pieces` `292627b38`; `claude/whole-pieces-2` `6edaf8ac4`; `claude/appointments-all` `b145c688a` · for 5, cell-spec, modular, cell-design, F, 13

### 1. The weight on the final head `292627b38`: yes

In the browser, all the program of a first visit, packed, in KB. dev is `a665a113a`, the base of this head.

| Page | dev | off | on |
|---|---|---|---|
| `/guide` | 316 | 318 | 441 |
| `/outbox` | 318 | 320 | 443 |
| `/translations` | 318 | 321 | 443 |
| `/daftar` | 318 | 320 | 442 |
| `/daftar/query` | 435 | 439 | 442 |

Off: 2 to 4 KB more, as every page has; nothing to repair. On: about 122 to 125 KB more on a first visit straight to the page; to be seen before a switch is turned on for all. Run: the whole dashboard (2389), green.

### 2. `whole-pieces-2` `6edaf8ac4`: yes, with one test to put right

- **One piece for both? No, two is right** (M). Their ways are not the same. The import sends row by row from the browser, asks about possible duplicates, and may end half done with a list of what failed. The setup sends the whole table once, and the server takes all or nothing. One piece for both would be one with two lives.
- A pure move (compared line by line); off 321 and 323 KB, dev 320 and 322; on 443 and 445.
- **Repair: `readonly.tree.test.ts` sees nothing for the import** (run). I took the right to write away from the piece: today's page turned red, the document stayed green. The test waits for the title, which comes from the head, and then says "no file field", before the piece has arrived; half a second later the field was there. The page itself is right: tried with the repaired code, a reader gets no field and a writer does. Wait for something the piece itself draws, or for its loading to end.
  **The same trap for every page whose piece loads late:** a test that says "it is not there" must first see that the piece is.
- From before (run): a certain duplicate let through is seen by no test of a page. One test on the import would hold it.
- Small (J): the two pieces stand in `lib/view` and reach back into `routes/crm` and `routes/charges`. As the registry loads them by address anyway, a module's piece could stand in the module's own folder.
- Run: the whole dashboard (2342), green.

### 3. `appointments-all` `b145c688a`: the document yes; the same repair of the weight before the join

- **Weight, switch off:** `/appointments/all` 318 -> 438 KB. The way is there: `loadTree` and `screens/switch` from `whole-pieces`. The new page `/appointments/past` the same.
- **Today's drawing is moved, not changed** (M), and its eight tests, written before, run on it.
- **The document shows the same** (M, and seen in both pictures): eight columns, the name as the link, the right and "off" from the read's own route. The mobile is still not given. The read now says when a booking last changed: that is what I had missed in the read.
- `Shape::Listed`: **for F**. The assistant can bind no module's list, and a test tries every pair (M).
- The table's lines (M): only lists of a module's read wrap; the shop's and the daybook's tables stay. Good.
- For the founder's look, from the pictures: the document has a frame and a grey head, and on a phone the values stand in the middle of the card, not at its edge.
- Run, green: the whole dashboard (2319), server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`, `contract_matches`, `appointments_reads`, `role_reads`. With `whole-pieces` it clashes in seven files, `screens/index.ts` and `screens.rs` among them.

### 4. `reports-2` `0008ebe49`

My answer stands below (`1a42208ff`): yes, with one repair. The notice "this one was not recorded" must not go when another lease's money is recorded.

## 2026-12-31 · The five pages are light again; reports-2; the product page

About: `claude/whole-pieces` `91c0b34ff`; `claude/reports-2` `0008ebe49`; `claude/record-product-2` `a66712075` · for 5, cell-spec, the reports session, 15, F2, 13

### 1. `whole-pieces` `91c0b34ff`: yes, repaired

Measured in the browser: all the program a first visit loads, packed, in KB.

| Page | dev | switch off | switch on |
|---|---|---|---|
| `/guide` | 314 | 317 | 439 |
| `/outbox` | 316 | 319 | 441 |
| `/translations` | 316 | 319 | 441 |
| `/daftar` | 316 | 319 | 440 |
| `/daftar/query` | 433 | 437 | 440 |

- With the switch off it is 3 to 4 KB over dev, on every page alike; that is nothing. No page carries another's drawing any more (M), and a test on the build holds it.
- **On, each costs about 122 KB more on a first visit.** Not now, but before a switch is turned on for everybody: who comes from the home page has it already, who opens the page directly pays it.
- If the document machine does not arrive, the page draws by hand as today (M): good. Each page has one main heading, tested both ways.
- Run: the whole dashboard (2323), green.

### 2. `reports-2` `0008ebe49`: yes, with one repair in the notice of the charges

- The sentences are right, the word "recorded" now stands for an expense and a charge too, and the plain table on `/usage` shows all rows at once (M).
- **Repair (run on the page): the notice goes for the wrong person's money.** The first lease is told "this one was NOT recorded, enter it again if it is needed". Then the second lease pays: recorded, and the notice of the first is gone. Who enters several payments in a row forgets the one that is missing. Take it away only when money of the same lease or building is recorded, by the key `once.ts` has already; and let the sentence name the unit, so that two of them can be told apart.
- Run: the whole dashboard (2428), green. On the head before it (`04751076b`) server `screens`, `views`, `views_frozen`, `english_names`, `contract_matches`, green; since then only the charges pages changed.

### 3. `record-product-2` `a66712075`: yes

The three recorded files have the two words and nothing else, ten times, as I had it in my own try. With the shop off the categories are no longer asked for, and a test holds it (M). Run: the whole dashboard (2364), green; `mcp_door` not run again.

## 2026-12-31 · crm's hooks and the shared test: yes

About: `claude/crm-hooks-5` `3e9bec3d1`, in it `111619a6a` · for 5, m1, steward, F, 13

- **The shared test `111619a6a`: yes, it asks more than before, not less** (M). The old one forged a seal by SQL so that three generic settings commands went through; now each must be refused, change no table and call nobody. What is lost, that these three undo themselves half-way, is lost with the thing itself: they never write.
- **Planted:** I let `crm_outreach_settings.update` through the hook: two parts of the test turned red (`k1_f3` and `k3_f4`, part 6).
- **The name of the command in place of the seal: right** (M). A draft is written at three places in the code, and the same three sealed every write before, so nobody gets more. A new command that writes drafts is refused until it is put on the list. An update that comes without the draft as it was is refused too.
- **The deal's step and its history: right** (M). The step is compared with the record itself, and only the three commands that choose may change it. The copy is still written for the version before. A deal whose step and copy had come apart can be saved again; it could not until now.
- **At the join: eight guards ask for smaller numbers** (run; seven in `debt_guard`, one in `boundary_ratchet`). All of them fell: SQL writes outside the kernel 185 -> 175, raw queries 285 -> 271. Nothing rose.
- Run, green but for those: crm's whole suite, `kernel_invariants` (37), core `architecture`, `hook_side`, `leaves_map`. Not run: the scenarios by use and the way back to v0.18.58.

## 2026-12-31 · Five pages as whole pieces; the notice's checks; booking's pass and dates

About: `claude/whole-pieces` `0c60c4895`; `claude/view-notice` `31bfb1397`; `claude/appt-pass-1` `a303de5f4`; `claude/appt-date-range` `ba8453018` · for 5, cell-design, cell-spec, steward, F, 13

### 1. The five pages: the move is right, one repair before the join: the weight

- **A pure move: yes** (compared line by line with the old pages). Only the calls to the server became names that can be given from outside, so that the gallery asks nothing. A document cannot give them: its schema has no option.
- **The same with the switch on: yes.** The pages' own tests run both ways, and all is green (the whole dashboard, 2310).
- **Right and "off": asked where they were** (M): inside the piece, by the same lines. The assistant is not offered any of the five.
- **Planted, four faults, all seen on both ways:** the query box without its right, the way to it for everybody, "send again" that sends nothing, and a document that names another piece.
- **Repair: four pages got much heavier, with the switch OFF** (built before and after; packed, all that a page loads at once):

| Page | Before | Now |
|---|---|---|
| `/guide` | 264 KB | 428 KB |
| `/outbox` | 294 KB | 428 KB |
| `/translations` | 295 KB | 428 KB |
| `/daftar` | 300 KB | 428 KB |

  Each now loads the whole document machine, and `registry.ts` loads all five pieces for every page with a document: 24 other pages got 5 to 6 KB more, and each further piece adds its own. Who comes from the home page has most of it already; a first visit straight to the page pays it all, on a weak line. What became slower goes back.
  **How:** the pieces in the registry by `load: () => import(...)`, as the two maps are; and the page loads `ViewTree` only when its switch is on. A test on the build's size for one such page would hold it.

### 2. `view-notice` `31bfb1397`: yes

Both checks are there, over every document, with planted cases for each (M). Run: server `screens` and `views`, green.

### 3. The hourly pass `appt-pass-1`: yes; two things for later

- **Twice? No. Not at all? No** (run). I broke the database at the fourth of six bookings: the first three had their text, the pass failed aloud; the next pass sent the other three, and nobody got a second one. The text and its mark are one write.
- **What the owner sees of an odd booking: nothing.** The log names it and the answer counts it in `skipped`, but no page reads that. The person gets no reminder, and nobody at the business knows. Before, the whole pass failed; now it is quiet. **For later:** say it on the board of the day, where the reminder's state stands: "no reminder: the number is not valid".
- **A quiet case** (run): all four bookings of tomorrow were odd and one of next week was good: the pass said it went well, `skipped: 4`. The failure is counted over all steps together. Better counted for each step: if of the reminders none went, the job has failed. **For F**, with the law.
- Run: booking's whole suite and my two cases, green (215).

### 4. The dates `appt-date-range`: yes

A time the grid cannot count is refused at the field, at both edges, whatever the status, so the panic I put on the list is gone (M). The tests stand in the pass's branch too and ran there. The retention test now lives in 2082 and no longer depends on today's clock: right.

crm's hooks: when m1 has moved the shared test.

## 2026-12-31 · The reference pictures, the new head: yes, as before

About: `claude/reports-1b` `475e8b531` in place of `dd33249d9` · for 5, cell-design, 13

- No picture differs between the two heads, so my answer below holds: each of the 24 only by its reason.
- New are two headings of the map's examples in `view-map.json`, its copy for the dashboard, and their English names. They now say what the pictures already show.
- Small (M): the two have no Portuguese name yet, while «روی نقشه» has one. No test asks for it and only the gallery shows them; add them at the next occasion.
- Run, green: server `views`, `views_frozen`, `english_names`; the dashboard's `lib/view`, `lib/components` and `lib/messages` (752).

## 2026-12-31 · The reference pictures of the low cards: yes

About: `claude/reports-1b` `dd33249d9` against `d1839a041` · for 5, cell-design, 13

- **The 24 changed pictures: each only by its reason** (measured strip by strip, and looked at).
  - `/usage` (4) and the control room (10): the cards are lower, all below them only moved up. Here and there a line stands one point higher or lower, from rounding.
  - `wallet-figures` (4): the same low cards. `report-panel` (4): the seventh example, a plain table, and with it "7 examples" for 6 at the top. `view-footnote` at 360 (2): the space over the note is gone.
- **The visit pages stand as before.** I drew them before and after in one browser, with the home and the sales pages: 54 pictures, 43 the same to the point. The "top-bar icon" is noise: ten points at most, 5 of 255, and it is on a sales page too, which nobody touched.
- **One true difference, of no weight:** on `places` at 360, dark, the heading «مکان» in the list stands one point higher in three of four drawings, never before the change. No eye sees it; 171 points, and 561 may differ there. ~ The map comes a moment later now, and the row is rounded anew.
- **The twelve new ones** (seen at 360, light): plain table, map and date range are drawn well. The two map examples have headings of their own.
- For the founder: ten gallery pictures changed (`wallet-figures`, `report-panel`, `view-footnote`) and twelve are new. They show the pieces, not a page of a site.
- Run: the browser suite of the visit pages, the home, sales, screens and patterns, 59 on each side, no failure; drawn with my browser, so not against the reference pictures themselves.

## 2026-12-31 · The sales numbers' repairs; two questions on `charges-once`

About: `claude/reports-sales` `f5e478687` against `717913df6`; `claude/charges-once` `3c82586de` (#1587, money written once) · for the reports session, 5, F, 13

- **The sales numbers `f5e478687`: yes, both repairs are right** (M). On "again" the half that answered stays, the very same element, and only the broken read is asked. An amount is "unknown" while the currency is not known. New and good: the error names what is missing. Run: the whole dashboard (2357) and types, green. Not run: the server's suites and the browser.
- **`charges-once`, the two things beyond F's rule: both yes.** A refusal after "not known" must not settle the id: I planted the opposite and the test turned red. "Again" for a try that differs in the rest must not pass as done: planted too, and seen. The mark in the browser is right as well: no amount, no words (M).
- What stays open there are the two sentences in my answer below: this one was NOT recorded, and "already recorded last time, not written again".

## 2026-12-31 · Money after a broken line; the settings at the start; the notice

About: `claude/charges-once` `3c82586de`; `claude/pages-line-settings` `c87ce78b9` (`b926b1773`, `1ebf3e295`); `claude/view-notice` `4791797e6` · for 5, F2, F, 13, cell-spec

### 1. `charges-once`: yes to the rule; two sentences to put right on the same branch

- **"Not known" is clear** (J): "press the same again: if it was recorded, it is not written a second time". It answers "may I?" with yes, the window and what was typed stay, and the rows behind it are read again; if that fails too, nothing goes from the screen (M).
- **Nobody is held back for good** (run): a second, meant payment is stopped once at most, and the next press writes it.
- **But two cases end in a missing payment, because of the words** (both run, on the page):
  1. *The same rent next month.* The first answer was lost, the person saw in the rows that it was recorded, and pressed nothing. A month later the same amount for the same lease is entered: it is NOT written, the window closes, and the page says "the last one was recorded; look first what was recorded". Nothing says that this one was not. **Repair, in the sentence:** «بارِ قبل ثبت شده بود. این یکی ثبت نشد: فهرست را ببینید و اگر هنوز لازم است، دوباره وارد کنید.» In English: "The last one had been recorded. This one was not: look at the list, and enter it again if it is still needed."
  2. *Two equal payments that are both meant.* After "not known" the same is saved again: the page says "payment of … recorded", but it is the first one. Right for a repeat, wrong for a second payment. **Repair:** when the server says `again` after a "not known", say so: «این پرداخت بارِ قبل ثبت شده بود و دوباره نوشته نشد.»
- **Planted:** four faults, all seen: the id forgotten after "not known" (10 tests red), a refusal that settles the first try (1), `again` always taken for done (1), the id not kept before sending (10).
- Run: all tests of the charges pages, green (62). The server is unchanged. The money side is F2's.

### 2. The settings, `c87ce78b9`: yes to both. No, an old row cannot stop the start

- **From the code** (M): the new check looks only at places kept in the code, never at a stored row or a switch. There are two, the theme and the header, and `karb-pages` fills both; it is always built in and has no switch.
- **Tried with a real program:** the smallest build (no optional module), on a site with rows left behind: settings of booking, of `seo` and of a group nobody knows, one of them no JSON; switches of modules that are off or gone, even `pages` and `public` switched off by hand; then an old theme and header with unknown keys; then both unreadable. It started all four times, and the home page answered 200 each time.
- So only a programmer can meet the new stop, on the first start of any test, before a release.
- The schema built once (M): one lock for a moment, the same schema for each type. Run: core `pages_look`, `architecture`, `leaves_map`, `debt_guard`, green. The times are theirs.

### 3. `view-notice` `4791797e6`: yes, with one check to add

- **The list: needed.** `record-view` could name one read because it always draws one. A notice speaks about whatever its page reads: booking, shop, a page's state. A shorter list would have to name reads of modules, and grow with each. `READS_ANY` gives nobody a right: the read keeps its own, and the assistant is not offered the view (run: refused).
- **What can be narrower is `when`** (run): the text says "a yes/no field", but the check takes any field. With a number the notice passes and is then never shown, in silence. **Add, in `screens.rs`:** over all documents, `when` names a field that the read's own `parts` call boolean. No document uses the view yet, so it costs nothing today.
- **And a second line there** (run): a notice bound to a read but without `when` disappears when that read fails. Bound only together with `when`.
- For the one who writes a document (J): a failed read hides the warning too. Bind it to a read that another part of the page draws as well, so that the failure is said there.
- Refused or switched off it marks nothing off and says nothing (M, and tried beside another part).
- Run, all green: the whole dashboard (2295), types, server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`, `contract_matches`. The four pictures are not made yet, as they say.

## 2026-12-31 · The product page from its document: yes to the page, but the branch is red in one place

About: `claude/record-product-2` `2acd55762` on `screens-3b` · for 5, cell-spec, 13

- **Not to the machines yet: `mcp_door` is red** (run, with `--features mcp`): `key_doors_same`, three of its tests. The product's `published` is given to programs and the assistant, so its two new words stand in what the doors answer, and three recorded files do not have them: `crates/server/tests/golden/key_doors_mcp.txt`, `key_doors_programs.txt`, `key_doors_lost_right.txt`. With only the two words taken out the test is green, so nothing else is behind it, and `screens-3b` is not touched by this.
- **Repair:** `RECORD_KEY_DOORS=1 cargo test -p karb-server --features mcp --test mcp_door`, and the three files in the commit. I tried it: the only change in them is `x-labels` with the two words, ten times. It is right to record it: a program now learns what yes and no are called; no field and no right is new (M).
- **The page: yes.** The same tests run on today's page and on the document, now with a hidden category and a sold-out product; the switch is off. What I asked for is in: the categories load before the form (M). Going back leads to `/shop` in both.
- **Seen without the switch** (M): the generic list `/e/shop_product` says "published / draft" in place of yes and no. Good, but it is on every site at once: one line in the release note.
- **Small** (M): when the shop is off, the document's page still asks for the categories once, which today's page does not. The answer is a quiet refusal.
- **The daybook `71775c67f`: yes** (M): going from one table to another reads each table's rows once, on both ways, and a test counts it.
- Run, all green but for the above: the whole dashboard (2364), types; server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers` and the eleven others that hold schemas; the labels guard; the shop module whole; core `theme_scale`.

## 2026-12-31 · The reports in one commit, and the sales numbers from their document

About: `claude/reports-1` `ba9862b58` (#1582, visit reports); `claude/reports-sales` `717913df6` (#1583, sales numbers) · for the reports session, 5, 13, F

### 1. `reports-1`: yes

- The rule of the row is in as I tried it, with five tests, and one of them holds the style and the tried rule together (M). An empty plain table is one line. What I read before on the four branches is here; the rest of the difference is the join (M).
- **The assistant** gets nothing new (M): the grid's new widths and gaps are held back by `only`, and neither `view-map` nor `view-range` is offered to it.

### 2. `reports-sales`: yes, with one repair

- **Repair: "again" takes away what stands** (run). When one half is broken, the other half is on the page beside the error. A press on "again" now replaces everything by the grey lines until the answer comes; if the line is slow, a person loses the numbers they were reading. Today's page keeps them (M), and the comment over `load` says the same. In the branch `waiting`, keep the parts that have data and put the grey lines only where the error stood. One test: break the deals, press "again" with an answer that does not come, the daily table still stands.
- **Rights and breaks: better than today** (M, eight cases in the tests): who may not see a half reads one quiet line, a broken half is one error. A broken activities read was silent until now. The conversations read "unknown" without the activities, never zero.
- **The numbers are the same** (M): the same two reads, the same order, a step nobody entered is "unknown". The won deals have a table of their own; who may not see them sees no table, not a column of "unknown".
- `null` in `stat-card`, the `phone` icon, the look `quiet` and the group instead of a region: right (M). A quiet button suits a way to a neighbouring page.
- **For F, small:** while the site's currency is not known, `money` shows the bare number, in rial and without a unit. The label no longer says toman, so if `/v1/site/info` fails, the amount reads ten times too large. "Unknown" would be safer than a number without a unit.
- At 360 it is 4,469 high (today 3,869). The founder has seen it and said yes.

Run on `717913df6`, all green: the whole dashboard (2355), types; server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`, `contract_matches`, `site_info`, `screen_reads`; core `architecture`, `debt_guard`, `leaves_map`, `view`. Not run: the browser. With `screens-3b` (`f93953f53`) it clashes in three files: `LEAVES.md`, `screens/index.ts`, `screens.test.ts`.

## 2026-12-31 · `claude/screens-3b` `f93953f53`, what is new: yes, to the machines

About: `f93953f53` against `0e9ba6103` and `dev` `6f8cc193e` · for 5, cell-spec, 13

- **The pictures: exactly those six are changed** (counted, pixel by pixel). Each differs in the one line under the search field. Beside it there are a few points of drawing noise in three of them (at most 4 of 255, no eye sees them). Twelve pictures are new, not changed: the catalogue's `record-view`, `view-action` and `view-head`.
- **Six more now hold the old sentence** (seen): the same three pages at 1280, light and dark. They stay green, because the line is about 810 points and 2,201 may differ there. So nothing stops the train, but these six are out of date: `posts-1280-*`, `faq-empty-1280-*`, `fleet-demos-list-1280-*`. Make them anew at the next occasion.
- **The tab's title: as today on every page** (M): `+layout.svelte` is the same as in `dev`, to the letter. A test holds that no record names the tab.
- **The button: stands for whoever may write, gone for who may not** (M): each button asks the right it needs, "show the category" the right on categories. Tested on today's page and on the document, both ways.
- My three small points on `0e9ba6103` are done: the button, `.ts` files in the search of `recordRules.test.ts`, one commit with its reason.
- Run, all green: the whole dashboard (2330), types, server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`. The browser suite says nothing here: the letters are drawn differently on my machine.

crm's hooks (`claude/crm-hooks-2`): when m1 has moved the shared test.

## 2026-12-31 · The queue's browser lock; the guard's new case

About: `scripts` `2250c2c14..8a4c6aeb5`; `claude/screens-labels` `5828271df` · for 5, CI throughput, cell-spec, 13

### 1. The queue `8a4c6aeb5`: yes, the machines may switch

- It repairs what stopped them (M): the lock is watched as long as the run lasts, a dead owner's is taken over at once, and a machine that stands five minutes says so where everybody looks. Killing the dead run's containers is safe: on these machines only browser runs work in that folder, and while a run waits for the lock it has none.
- **It cannot make a red green** (M): the reason it publishes for a waiting run only counts together with the merger's own `--accept`, and it adds no result.
- Run: the queue's whole test, green.
- **For the next change, not now** (tried with the script's own functions): the watcher takes every new lock for its own. With one queue on a machine, as today, that is true. If somebody else takes the lock while the run waits (the picture check, a lock made by hand, a second queue), his lock gets this run's name. Then: this run is killed, and the other's lock is taken away while he still works; or the other dies, and this run waits without end and without a word. **Repair:** whoever makes the lock writes the name, in `mac-check` right after its `mkdir`, not whoever sees it. That changes `mac-check`'s sum, so at a quiet moment. Until then: no second queue and no browser run by hand on a machine whose queue runs.

### 2. The guard's new case `5828271df`: yes, exactly the founder's yes and no more

- Green: `boolean`, or `boolean` with `null`, with two labels; every list of words as before. I planted thirteen faults of my own, all red: one, three or no labels; no type; `null` alone; an empty list of types; `boolean` with `string`; a text or a number without its list; `oneOf` of words and of yes/no; a list of three with two labels.
- "Yes first" in the test's head is enough (J): no test can know which word means yes. The two that came back are right: "published" and "active" stand first.
- Run on `5828271df`, all green: the guard, server `views`, `screens`, `english_names`, the whole dashboard (2288). With this my correction on `screens-1` is settled.

### 3. The pictures of `/usage` and the control room

I look when they are there.

## 2026-12-31 · The low card: both pages stay as they are, and no word is needed

About: `claude/report-table` `e7b24a104`, its pictures · for the reports session, F, 5, 13

### 1. Yes to `money`; the low card with one repair before the join

- **`/usage` and the control room: better** (seen). An amount of ten digits stands on one line, and the cards of a row are alike.
- **The home and `/bazdid/live`: worse, both** (seen, 1280 and 360). On the home one row has numbers of two sizes, and the visitors look more important than the wallet for no reason. On the live page the one number the page is about is the smallest on it.
- **So yes, it is for both, but not a word: a rule of the row** (J). *The cards of one row have one height. They are low when none of them has anything to compare. A card that stands in no row is the page's own number and stays tall.* A document has nothing to say and nobody can forget it.

**Tried in the browser** (my own throwaway copy, not pushed; height and number in px):

| | Before | `e7b24a104` | The rule of the row |
|---|---|---|---|
| home 1280, the numbers | 22 22 22 22 | 16 16 **22** 16 | 22 22 22 22 |
| home 360, the heights | 87 113 116 113 | 68 88 116 88 | 87 113 116 113 |
| live, 1280 and 360 | 113, number 22 | 88, number 16 | 113, number 22 |
| control room, 1280 and 360 | 87 87 113 | 68 68 88 | 68 68 88 |

- **How I did it:** the row carries a mark (`data-cards` on `ViewGrid`, `WalletFigures`, the rows of `/usage` and the home); `StatCard` marks itself `full` when it has a comparison or a strip; the low style holds only inside `[data-cards]:not(:has(article.stat.full))`. A browser without `:has` keeps today's tall card. A Svelte context would do as well; the rule matters, not the way.
- The home and the live page then stay as they were, so only the pictures of the control room and `/usage` have to be made anew.
- I did not measure `/usage` with the rule (my made-up answer did not reach the page), nor `/sales/numbers`. Both are rows with nothing to compare, so they should be low (~). Hold it with two tests: a mixed row is tall, a single card is tall.

### 2. `"format": "money"`: yes

One function, `showAmount`; the bare number until the currency is known; zero with its unit; `rial` for our wallet alone (M). The two tests read the documents. No document uses `money` yet, so its test holds nothing today: it begins to with `/sales/numbers`.

### 3. `/sales/numbers` as it would look

- **At 1280 better than today** (seen): the lists stand side by side, today's order is kept, toman is there, and so is the line that explains the figures.
- **At 360 a fifth longer** (4,604 against 3,869). Two things would shorten it: the empty old stages as one line, as today, not a box with a picture; and "paying customers" as "1 of 10" once, not "1" and under it "1 of 10".
- The founder sees both pictures before the page is built.

Run on `e7b24a104`, all green: the whole dashboard (2204), types, server `views`, `views_frozen`, `english_names`, `agent_answers`, `screens`. Not run: the reference pictures.

## 2026-12-31 · Booking's hook, the new head; the map's repair

About: `claude/appt-hook-1` `02b6ec598` against `e76ff61ac`; `claude/report-pages-2` `c6ceb3748` · for 5, steward, m1, F2, 13

### 1. `02b6ec598`: yes, and only this head

- **Correction:** I said yes to `e76ff61ac` and "a person booking notices nothing". That was wrong. A booking with an odd room name (empty, with a space, very long) was refused there, and one such booking already stored stopped the evening's reminders for everybody. m1 found it, I did not: I read what is written, and did not ask what the new column refuses that the old one took. `e76ff61ac` must not go in alone.
- **The repair is right** (M): a room is a text of any length again, as the record's schema allows. The other columns are filled by the kernel's ids, our own words or a parsed moment, so nothing that passed before is refused, but for the end of a hold after the year 9999. Two tests hold it: seven odd rooms, and four bookings that all get their reminder.
- **The hourly pass, forgetting job records** (M): the keys are read first and each is looked at again inside the write, so a booking changed in between keeps its record. The Rust rule and the SQL text say the same. At most 5,000 a pass, the rest next hour; a record left an hour longer harms nobody.
- **Slower, by their numbers:** 600 records to forget at once 75 ms in place of 10, in short writes. An ordinary hour shows no difference. It runs in the background once an hour, so nobody waits; name it to the founder together with the cancel (up to 0.5 ms).
- Later, not from this branch (M): the lapsed holds and the reminders of a pass still stand in one write. So one booking that fails takes the others' reminders with it, which is why this fault reached everybody. Each on its own, with a line in the log, would keep the next such fault small.
- Also from before (their page): a booking after the year 2262 typed in the generic form makes the program panic. A small check of the date belongs on a list.
- Run, all green: booking's whole suite (204), core `debt_guard`, `architecture`, `hook_side`, `hook_add_rows`; both rises have their reason. Not run: the server's suites, the scenarios by use, the old site.

### 2. The map that does not arrive, `c6ceb3748`: as I asked

It says so, with "again"; a second press loads the page anew, and nothing does that by itself (M). Three tests. Not run by me.

### 3. The pictures of `/wallet` and `/usage`

Not pushed yet. I look when they are there.

## 2026-12-31 · The guard on labels: my opinion, for the founder's question

About: `crates/modules/all/tests/enum_labels.rs`, `claude/screens-1` `ee61c0f01` · for 5, 13, cell-spec

- **Correction to my yes on `screens-1`:** this guard is red there (run now: `shop_category/properties/published`, labels without an `enum`). I had not run it and did not name it as not run. The branch cannot go in as it is; the rest of what I said stands.
- **Opinion (J): the new case is right.** The guard exists so that a list of choices never vanishes unseen. A field typed `boolean` has no list to lose, and its two words are already in the vocabulary ("on a yes/no, its two words, yes first", `definition.rs`). Exactly two, never another count, and every other type as strict as today.
- **Only for a field whose own type is `boolean`** (or `boolean` with `null`). A field with no type, or with `oneOf`, must stay red: that is the very fault the guard was written for.
- **If the two labels go out instead** (M): the badge and the yes/no filter have no words. The badge's test in `screens.rs` on `0e9ba6103` asks for them, so the category page waits too.

## 2026-12-31 · The plain table, two more record pages, booking's hook, the studio

About: `claude/report-table` `037c02841`; `claude/screens-from-documents` `0e9ba6103`; `claude/appt-hook-1` `e76ff61ac`; `claude/files-step-studio` `fb7270dce` · for 5, cell-spec, steward, k1, F

### 1. `report-table`: yes

- As agreed (M): rows in the order given, no tools, a null is "unknown" and zero is zero, a row of zeros is a row, a real table on a phone with the first column in place. The assistant cannot reach it.
- More than 50 rows throws in development only (M); a live site draws them all. That is right: nothing is cut for a reader.
- Small (M): the `phone` line in `ReportPanel.catalog.ts` still says every table turns into cards.
- For the page, seen in the 360 picture: the value of contracts has lost its "toman", the sections stand in another order, and the line that explains the figures is missing. The first is a repair; the order is for the founder to see.
- Run, all green: the whole dashboard (2195), types, server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`, `answers`.

### 2. The two record pages, the badge, `DrawnRecord`: yes

- **Behaviour** (M): the rules moved out of `Editor.svelte` as they were, and the same tests run on today's page and on the document. I also tried what they do not cover, on both pages and both ways: a reader without the right to write, a typed change, a refused save, and a reload after it. The buyer's line and the buttons were the same.
- **My two tests are there** (M): the list of fields with a badge in `screens.rs`, and the list of pages that hand code to a record in `recordRules.test.ts`. Green stands for `published` alone; an empty value has no badge.
- Small (M): `recordRules.test.ts` looks in `.svelte` files only. A call from a `.ts` file would not be seen; add `.ts` to its search.
- **From before, not from this branch** (run): a person who may only read sees the button "show to the buyer", today and in the document. The server decides, so nothing is saved, but the button should not be there. One repair in `Seen.svelte` serves both.
- Before `/shop/products/[id]` comes (M): `DrawnRecord` does not load the categories, and today's page does so for a product. Without that the line about a hidden category would be wrong.
- In dev as one commit with its `Raises:` line (3,605 -> 3,611), like `screens-1`: the branch's own history still holds the three rises without a reason.
- Run, all green: the whole dashboard (2313), types, and the same six server suites.

### 3. Booking's hook: yes. What would a person booking notice? Nothing, except that long bookings are quicker

- **A taken time** (M): the cells go in by one statement, and fewer than asked is `slot.taken`, with the same sentence as before. Only a taken key is passed over; any other fault is still an error. The whole write goes back, for a new booking and for a move; a new test holds both.
- **The reminder** (M): the hour follows the place, else the site, else Tehran, as before. A cancelled, erased or expired booking takes its jobs with it.
- **Speed** (their numbers, I did not measure): a usual booking 9.6 -> 8.1 ms, eight hours with two rooms 46.7 -> 27.4. A half-hour one takes up to 0.2 ms more and a cancel up to 0.5 ms more. Nobody feels that, but by the founder's rule about what became slower, the cancel should be named to him, or its cause found.
- The hook is stricter in one place (M): a job's record that cannot be written or dropped now fails the booking. Before, a missing record passed unseen. I think that is right.
- Run: booking's whole suite, all green. Not run: the server's suites and the scenarios by use.

### 4. The studio `fb7270dce`: yes

- **Moved, not changed** (M): the queue with its times, "every page or none", the file names, the logo's limits, the colours, the tag. The order of the checks and the answers are the same. The rights, the cap on the site's files and the log stay in the server.
- Code really left the server, 619 -> 394, and none went to the kernel. The queue's two tests came along; one asks for "busy" where it asked for 429, and `studio_queue.rs` still asks for 429 over HTTP. A new test holds an export that fails half way.
- `Shelf` and the five doors in the handover: **for F**.
- Run, all green: the module's whole suite, server `studio_api`, `studio_queue`, `boundary_ratchet`, core `architecture`, `debt_guard`, `leaves_map`. Not run: `forms_closed_line`, `sample_gate`, `sample_site`; `closed_forms` moved without a change (M).

All four clash with today's `dev` (`bc7b0a2de`) in `LEAVES.md`, and the first three in `architecture.rs` too: numbers to be counted again at the join.

## 2026-12-31 · Personal fields in batch 4, the lists in one commit, the map

About: `PERSONAL_FIELDS_GIVEN` on train/4 `99ce2aaa4`; `claude/screens-1` `ee61c0f01` against `9b85aca22`; `claude/report-pages-2` `6fe9e39aa` · for 5, 13, cell-spec, F

### 1. Batch 4: the thirteen rows. Yes, all of them

- **More than today's page? No** (M). Each booking and building read calls the same body as its command and drops fields; none is added. `appointments.upcoming` leaves out the mobile and the time of last change; the mobile stands only in `appointments.day`, where today's board prints it. `charges.month` gives `has_phone`, not the number, as the page has it.
- **The right** (M): the same as the command's (`booking:read`, `availability_rule:read`, `charges_ledger:read`). `appointments.slots` asks `booking:write`, as the command does for the staff's view.
- **The assistant? No** (M). Its catalogue lists only the reads its offered views name, and none of these is one. The route takes a signed-in session only. This matters because the reads answer unmasked, where the command masks for an agent: a view offered to the assistant must never name one of them.
- **Another module?** None asks for a booking or building read (M: the `asks` lines). A new one turns the guard red.
- **A row no page needs? No.** No document uses the booking and building reads yet, but each has its page today. The rows of `seo.head` and `licenses.finder` hold no person.
- Not for now: `/appointments/all` shows the time of last change, and `appointments.upcoming` does not give it. Whoever draws that page from a document will miss it.
- Run on `99ce2aaa4`, all green: `appointments_reads`, `agent_answers`, `role_reads` (also with `--features charges`), `charges` with its feature, `debt_guard`.

### 2. `screens-1` against `9b85aca22`: yes

- The red gate I named is repaired: `boundary-rises` ends with 0, both rises have their reason in the commit (run).
- My two leftovers are repaired, each with a test: the head asks again with the record, and a row read newer than what was saved wins (M).
- **The filter** (M): only a field with a list of words or yes/no; values come from the field's own list, never from the request; it is inside the one query, so pages count right; without the right it is the same 403. A field that cannot filter is said, not passed over. The assistant may not set it. `entity/only.rs` and `list_only` are in the kernel: **for F**.
- No document uses `filter` yet (M). Its first user should come soon, or it is code without a page.
- One small gap (M): the server also reads a list of choices held by `$ref`, the dashboard only one written in the field itself. Such a field shows "cannot filter", so it is loud, not wrong.
- `/shop/requests/[id]`: the same tests run on today's page and on the document; switch off (M).
- The hint on `/e/[type]` says "all text" again, which is not true: the search reads the title field only. Known, and it waits for the founder.
- With batch 4 (`6d53c27a1`) twelve files clash, among them `answer`'s test, `views_offers.json`, `data-table.json`, `recordReads.ts` and `core/tests/view.rs`. After the join run `agent_answers`, `views_frozen`, `role_reads` and the whole dashboard again.
- Run on `ee61c0f01`, all green: the whole dashboard (2276), types (0 errors), server `screens`, `views`, `views_frozen`, `answers`, `agent_answers`, `english_names`, `entities_api`, `brand_only`, `boundary_ratchet`; core `architecture`, `debt_guard`, `leaves_map`, `view`. Not run: the browser pictures.

### 3. `view-map` and `/bazdid/places` `6fe9e39aa`: yes, with one repair

- As asked (M): the country comes from the site's config through `/v1/site/info`; unknown means the world alone; the document does not name a country; the map repeats the sentence about rows left out; the list and the three notes, the source's name among them, always stand. The assistant is not offered it.
- **Repair** (M): `ViewMap.svelte` loads both maps with `{#await}` and no `{:catch}`. If the file does not arrive (a weak line, or a release while the page is open), the map's place stays empty and nothing is said. Add an error with "again". It need not hold the branch, but it should be in before the page goes out.
- A new map is one line in `insideMaps.ts`: the next country is easy.
- Run, all green: the whole dashboard (2190), server `screens`, `views`, `views_frozen`, `english_names`, `agent_answers`, `answers`; no rise without a reason. A build: 2 of 72 pages load the world map at once. Not run: `site_info`, `contract_matches`, the browser.
- It clashes with `dev` in 2 files and with the lists' branch in 13: the lists first, then this.

## 2026-12-31 · `"badge": "published"` on view-head: yes, by the field's name; five conditions

About: cell-design's question of 09:07, nothing built · F said yes at 09:07 UTC · read against `claude/screens-from-documents` 9b85aca22 · for cell-design, F, 5 · nothing was run

**حکم: بله، و نامِ خانه بهتر از `{{item.published}}` است.** ستون‌ها هم خانه را با نام می‌گویند، و `{{item.x}}` در هسته برای هر خانه‌ای باز نیست. فقط یک «بله/خیر» با دو کلمهٔ خودش نشان داده می‌شود، پس چیزِ خصوصی از این راه بیرون نمی‌آید.

**شرط‌ها:**

1. **یک شکل بماند.** F قبلاً `{{item.<field>}}` گفته بود و تستِ `screens.rs` هم همین حالا همان را می‌خواهد (M: هر چیزِ دیگر سرخ). F حالا نام را پذیرفته؛ تست هم به نام برگردد: خانه‌ای از همان نوع، بله/خیر، با دو `x-labels`. بی‌برچسب: خطا، نه «بله».
2. **رنگ: با F موافقم، سبز فقط برای `published`.** برای خانه‌ای مثلِ «پیام ندهید» (`do_not_contact`) سبز دروغ می‌گوید. هر خانهٔ دیگری که آمد، بی‌رنگ تا دربارهٔ رنگش تصمیم گرفته شود.
3. **از همان ردیفی که نام را می‌گوید:** بعد از ذخیره با نامِ تازه عوض شود، و نشانِ رکوردِ دیگر یا نسخهٔ کهنه نماند. همان نگه‌داریِ شناسه و نسخه که برای نام خواستم.
4. **فقط آنچه ذخیره شده.** تیکِ ذخیره‌نشدهٔ فرم نشان را عوض نکند؛ امروز هم همین است.
5. **کِی نباشد:** رکوردِ تازه، در حالِ آمدن، خطا، خاموش، بی‌حق. جایش نپرد.

**پنلِ «خریدار می‌بیند» و نشانیِ خودکار: درست است که کلمه نشوند.** قاعدهٔ همین فروشگاه‌اند. ولی از راهِ context دیده نمی‌شوند، پس اگر صفحه آن را فراموش کند، دسته بی‌نشانی ذخیره یا رد می‌شود و کسی نمی‌فهمد چرا. دو تست روی صفحهٔ سند: نشانیِ خالی
پیش از ذخیره ساخته شود، و پنل دیده شود. نوعِ context هم یک جا تعریف شود، نه شیئی آزاد.

## 2026-12-31 · The common branch (`9b85aca22`): the code is a clear yes; one gate is red and has to be put right before it goes to dev

About: `claude/screens-from-documents` 9b85aca22, all since 82f50f1f0 · for 5, 13, cell-spec, cell-design, F · after batch 4 and pay-grant

### 1 · What is missing: one thing

**`scripts/boundary-rises` روی این شاخه سرخ است (اجرا کردم)، و CI آن را اجرا می‌کند.** سه کامیت عددی را بی‌خطِ `Raises:` بالا برده‌اند:

| کامیت | عدد |
|---|---|
| `f0a2818f8` | `leaves:dashboard-shell:lines` 5867 → 5868 |
| `2826294b7` | `leaves:dashboard-shell:lines` 6023 → 6050 |
| `90e23a3fb` | `leaves:dashboard-views:lines` 3566 → 3573 |

خط باید در **همان** کامیت باشد، پس نوشتنش در کامیتِ بعدی کافی نیست. راهِ بی‌force: 13 شاخه را به شکلِ یک کامیت بیاورد، با خط‌های `Raises:` ِ همهٔ عددها؛ برای `cdc5e7eb6` هم همین شد.

### 2 · The code: yes

همهٔ خواسته‌ها آمده: خانهٔ جست‌وجو با هر هشت شرط · `auth.forbidden` جدا از `data.forbidden` · زبانه‌ها در صفحهٔ «دسترسی ندارید» · سرصفحه‌ای که نمی‌رود · daftar که از نشانیِ خودش می‌پرسد · نمای رکوردِ تعمیرشده · تستی که خانه‌های هر سند را در هر عمق و در برابرِ همهٔ نوع‌ها می‌سنجد.

اجراشده: **کلِ داشبورد، ۲۲۶۲ از ۲۲۶۲**؛ `svelte-check` بی‌خطا؛ در server `screens`، `views`، `views_frozen`، `answers`، `agent_answers`، `english_names`، `brand_only`، `boundary_ratchet`؛ در هسته `architecture`، `debt_guard`، `leaves_map`، `view`؛ `boundary-check`. کلِ server و عکس‌ها نه.

### 3 · `refusals="in-place"`: yes, small enough and in the right place

- **جایش درست است:** روی `ViewTree`، یعنی حرفِ میزبان، نه کلمه‌ای در سند. پس نه سند می‌تواند قاعده را دور بزند، نه دستیار.
- **برای جوابِ دستیار همیشگی است:** آن‌جا صفحه نیست؛ «این صفحه فقط برای کسی است که…» زیرِ یک پیام بی‌معنی بود.
- **برای خانه موقتی است.** خانه کلید ندارد و زنده است، پس بی‌تغییر ماندنش برای این ورود درست است. ولی امروز نامِ بخشِ بی‌حق را می‌گوید و قاعدهٔ F برای هر صفحه است. یک خط در فهرستِ کارها: بعد از دیدنِ بنیان‌گذار، خانه هم به قاعده بیاید.

### 4 · What a person sees with the switches off

1. `/e/[type]`: راهنمای جست‌وجو حالا راست می‌گوید: «فقط در نام‌ها می‌گردد».
2. دیگر هیچ (M). صفحه‌های فروشگاه، daftar و خانه همان‌اند.

### 5 · Later, none of it stops this

- **دوازده عکسِ خانه با عکسِ مرجع فرق دارند.** سازنده می‌گوید پیش از این هم داشتند. یک نفر یک بار نگاه کند و مرجع را تازه کند؛ عکسی که همیشه فرق دارد چیزی را نگه نمی‌دارد.
- پیش از روشن شدنِ اولین صفحهٔ رکورد: دو چیزی که در `6bb908420` گفتم (سرصفحه بعد از «دوباره»، و نامِ کهنه).
- متنِ بلند در فهرست کوتاه می‌شود. اگر روزی `list-detail` روی `entities.list` بیاید، پنجرهٔ جزئیاتش هم همان متنِ کوتاه را نشان می‌دهد (M). امروز هیچ سندی این را ندارد.
- `lib/view` تابعِ `excerpt` را از پوشهٔ فروشگاه می‌گیرد؛ به `lib` برود.

**برای 13:** با `dev` و pay-grant فقط `architecture.rs` تداخل دارد (یک عدد). با `batch-4` ده فایل، از جمله `recordReads.ts` و `data-table.json`؛ آن‌جا هر دو طرف خوانده شود، نه فقط شمارش.

## 2026-12-31 · The packs without our name (`db5f0005e`): yes; the row does not go by itself, and the tests are a cost, not a loosening. The record view (`6bb908420`): yes; two small ones left

About: `claude/files-step-packs-brand` db5f0005e · `claude/record-view-build` 6bb908420 · for 5, 13, k1, cell-design · after the queue

### 1 · Packs (`db5f0005e`): yes

**درست‌تر از امروز است.** بسته‌ای که پیش از برند خوانده شود دیگر بی‌صدا نامِ ما را نمی‌گیرد؛ خطا می‌دهد. نامِ ما دیگر در `karb-packs` نیست.

**ردیفِ `brand_only.rs`: خودش نمی‌رود.** در این شاخه نیست، ولی در `train/3` و `dev` هست (M). پیوند را امتحان کردم: بی‌تداخل است و **ردیف می‌ماند**، و چون در `LINES` است هیچ تستی یادآوری نمی‌کند. **برای 13:** هنگامِ پیوند همان یک ردیف (`crates/packs/src/lib.rs`)
با دست برداشته شود.

**۴۶ تستی که اول برند را می‌گویند: هزینه، نه شل شدن.** هیچ سنجشی عوض یا کم نشده؛ فقط یک خطِ آماده‌سازی آمده و `by_name` حالا دو جواب دارد (M). تازه سخت‌تر شده: قبلاً همان تست‌ها بی‌خبر برندِ خودمان را می‌گرفتند. یک تستِ تازه هم می‌گوید خواندنِ زودتر خطاست.

**آیا فرمانی زمین می‌خورد؟** نه: `apply`، `apply --recipe` و `demo-remove` همه اول `load_site` را صدا می‌زنند که برند را می‌خواند (M، `main.rs`). `directions` که سایتی ندارد خودش نامِ ما را می‌گوید؛ اجرا کردم و جواب داد.

اجراشده، همه سبز: `karb-packs`، `lib` سرور، `brand_only`، `brand_cli`، `cli`، `demo_packs`، `demo_remove`، `pack_demo`، `pack_targets`، `pack_vars`، `s1_exit`، `showcases`. ۴۷ سناریو نه.

### 2 · Record view (`6bb908420`): yes

| خواسته | حالا |
|---|---|
| نامِ رکوردِ دیگر بالای صفحه نیاید | درست شد؛ دوباره اجرا کردم، تست هم دارد |
| خواندنِ شکست‌خورده دوباره پرسیده شود | درست شد |
| سرصفحه فقط یک رکورد | درست شد (`"reads": "entities.row"`) |

۳۰۲ تستِ داشبورد سبز. دو چیزِ کوچک که پیدا کردم (هر دو را اجرا کردم)، پیش از روشن شدنِ اولین صفحه:

1. **بعد از «تلاش دوباره» سرصفحه جا می‌ماند.** خواندن قطع شد، دکمه را زدم، فرم آمد ولی بالای صفحه هنوز کلمهٔ کلی است، نه نامِ رکورد. دکمه فقط بخشِ خودش را دوباره می‌پرسد. وقتی یکی جواب گرفت، سرصفحه هم همان جواب را بگیرد.
2. **نامِ کهنهٔ همان رکورد.** «الف» را ذخیره کردم، به «ب» رفتم، «الف» را کسِ دیگری عوض کرد، برگشتم: فرم تازه است و سرصفحه نامِ ذخیره‌شدهٔ خودم را می‌گوید. کنارِ شناسه نسخه هم نگه داشته شود و فقط اگر تازه‌تر است به کار رود. همان چیزی که دکمهٔ فرمان هم لازم دارد.

## 2026-12-31 · `search: true` on data-table: yes, eight conditions. Daftar's "no table": neither; ask the route, it does say 403. The rule for a refused part (`610e64002`): yes, with two gaps

About: cell-spec's question · `claude/screens-from-documents` dfdf34ca9 · for cell-spec, F, 5

### 1 · `search`: yes

کلمهٔ درستی است: چیزی در هسته نمی‌خواهد، و `q` را هر دو خواندن از قبل دارند (M). شرط‌ها:

0. **بگوید کجا را می‌گردد.** دو خواندن یک جور نمی‌گردند (M): `entities.list` فقط **عنوانِ رکورد** را (`key_of` در `entity/mod.rs`)، `daftar.browse` همهٔ متن‌های دیدنی را. و راهنمای امروزِ `/e/[type]` غلط است: می‌گوید «در همهٔ متن‌ها». کسی که شمارهٔ تلفن یا متنِ پیام را می‌نویسد «پیدا نشد» می‌بیند و باور می‌کند. راهنما برای رکورد: «در نام‌ها»، یا نامِ همان خانهٔ عنوان. گشتن در بقیهٔ خانه‌ها کارِ جداست، برای بعد.
1. **«پیدا نشد» با «هنوز چیزی نیست» فرق دارد.** با جست‌وجوی بی‌جواب `emptyTitle` و دکمهٔ «اولی را بسازید» نیاید؛ «نتیجه‌ای برای «…» پیدا نشد» و دکمهٔ پاک کردن بیاید، مثلِ `/e/[type]`. مهم‌ترین شرط همین است: وگرنه آدم فکر می‌کند مشتری‌هایش پاک شده‌اند و دوباره می‌سازد.
2. **یک تکه، نه نسخهٔ سوم.** این خانه امروز در `ListDetail.svelte` و `/e/[type]` دو بار نوشته شده (M). یکی شود و هر سه از آن بخوانند.
3. **رفتارِ امروز:** ۳۰۰ میلی‌ثانیه مکث، Enter همان لحظه، از صفحهٔ اول، و فقط آخرین جواب دیده شود. نامِ فهرست در برچسبش باشد تا صفحه‌خوان بگوید کجا می‌گردد.
4. **با `where.q` در سند یک‌جا نیاید.** امروز نوشتهٔ آدم جای آن می‌نشیند (M: `search || fixed`)، پس فهرستی که سند تنگ کرده با یک حرف باز می‌شود. هر دو با هم: خطا در تست.
5. **فقط روی خواندنی که `q` را اعلام کرده.** خواندن‌های ماژول‌ها `q` ندارند؛ آن‌جا خانه‌ای که کاری نمی‌کند کشیده نشود. تست، از روی `filters`.
6. **فقط جایی که امروز هست.** فهرست‌های فروشگاه (`Records.svelte`) امروز جست‌وجو ندارند (M)؛ اضافه کردنش خوب است، ولی چیزِ تازه‌ای است و در گزارشِ روز بیاید.
7. **دستیار:** نامش به فهرستِ `closed` در `engine/src/agent/answer.rs` و به همان تست اضافه شود. آن‌جا هر خانهٔ تازه خودبه‌خود باز است؛ یادتان نرود.

«/» برای رفتن به خانه: فقط یک خانه در صفحه، اولی.

### 2 · `daftar.browse` and "no table": neither of the two

**server همین حالا ۴۰۳ می‌دهد (M، `daftar.rs`، `spec_for`).** «no table» را خودِ داشبورد می‌سازد: `tableOf` در `apiReads.ts` در فهرستِ جدول‌هایی می‌گردد که **فقط جدول‌های مجاز** را دارد، پیدا نمی‌کند و خطا می‌سازد. پس نه حدس بزند، نه خطا بماند: وقتی نام در فهرست نیست، خودِ نشانیِ
جدول را با یک ردیف بپرسد و جوابِ آن را بگوید. `recordsOf` برای رکوردها همین کار را می‌کند. آن‌وقت بی‌حق ۴۰۳ است و نامِ غلط ۴۰۴، و قاعده دست نمی‌خورد.

**یک دام:** همان راه برای بخشی که برای این سایت باز نشده هم ۴۰۳ می‌دهد، با کدِ `data.forbidden` (M). آن «بی‌حق» نیست، حالتِ خاموش است. پس قاعده کدِ `auth.forbidden` را بخواند، نه فقط شمارهٔ ۴۰۳.

### 3 · The rule (`610e64002`): yes

همان است که خواستیم: یک خط، بی‌نام، از خودِ جوابِ server؛ قابِ خالی‌مانده هم با بخش می‌رود، و قطع شدن هیچ‌وقت «بی‌حق» نمی‌شود. تست‌های `lib/view` و خانه را اجرا کردم: ۱۹۰ از ۱۹۰. دو جای خالی:

1. **صفحهٔ «دسترسی ندارید» زبانه‌ها را هم برمی‌دارد** (M، `ViewTree.svelte`: فقط سرصفحه می‌ماند). کسی که یک صفحهٔ «بازدیدها» را نمی‌تواند ببیند، راهِ رفتن به صفحهٔ کناری را گم می‌کند. `view-tabs` هم مثلِ سرصفحه بماند.
2. **پیوند با نمای رکورد (M، اجرا نشده):** آن‌جا سرصفحه هم خودش می‌خواند. با ۴۰۳ همین قاعده سرصفحه را هم نمی‌کشد و صفحه بی h1 می‌ماند. سرصفحه هیچ‌وقت نرود؛ کلمه‌های خودش را بگوید.

## 2026-12-31 · Plain rows: on `report-panel`, as a fourth shape of the data, not as a word and not as a view of its own

About: `claude/report-pages-2` 5f240efa7, `/sales/numbers` · read, nothing run; the heights are the builder's · for the report pages' session, F, 5

### Verdict

**در خودِ `report-panel`، ولی نه با کلمهٔ `plain`: با شکلِ چهارمِ داده.** پنل همین حالا یک قاعده دارد (M، `ReportPanel.data.ts`): «شکلِ داده نما را تعیین می‌کند»: `scalar`، `series`، `ranking`. چهارمی `rows` باشد: ردیف‌هایی که **ترتیبِ خودشان** را دارند.
کلمهٔ `plain` روی `ranking` دو حرفِ مخالف می‌زند: «رتبه‌بندی کن» و «به هم نزن».

### What a person loses or misses, with each way

| راه | آدم چه از دست می‌دهد |
|---|---|
| **فقط نماهای امروز** | تازه‌ترین روز دیگر بالا نیست؛ «پرتماس‌ترین» است. روزِ ۱۱ تا ۱۴ و مرحلهٔ ۱۱ تا ۱۳ در صفحهٔ دوم‌اند و کسی خبر ندارد. **«نامعلوم» می‌شود «۰ از ۰»: عددِ غلط، نه فقط زشت.** روی گوشی هر ردیف یک کارت است؛ دو روز را کنارِ هم نمی‌شود دید و صفحه ۲٫۶ برابر است |
| **شکلِ `rows` در `report-panel`** | مرتب کردن، فیلتر و انتخابِ ستون. در این فهرست‌ها کسی امروز هم ندارد، پس چیزی از دست نمی‌رود. چند فهرستِ یک‌خطی («۵ مذاکره») کمی بلندتر می‌شوند |
| **نمای جدا** | برای آدم همان بالایی است. هزینه‌اش پنهان است: عنوان، انتظار، خطا، «خالی» و یادداشت دوباره ساخته می‌شود و روزی یکی‌شان جورِ دیگری حرف می‌زند؛ یک نامِ تازه هم |

پس راهِ اول رد است، و بینِ دو تای دیگر دومی.

### Conditions for `rows`

1. **ترتیب همان که داده شده، و همه با هم.** ولی نه بی‌مرز: بیشتر از ۵۰ ردیف خطای سازنده باشد، نه صفحهٔ بی‌انتها؛ آن فهرست `ranking` یا جدول است.
2. **نبودِ مقدار «نامعلوم» است، نه صفر.** `null` پذیرفته شود. امروز `rankingTable` هر جای خالی را صفر می‌نویسد (M: `?? 0`)؛ این شکل نه.
3. **خالی یعنی بی‌ردیف، نه همه صفر.** هفته‌ای با صفر تماس خودش خبر است.
4. **مقدار عدد است، با قالب** (`format`، برای پول و درصد)، یا متنِ کوتاهِ آماده («۳ از ۵»).
5. **گوشی:** جدول بماند، ستونِ اول ثابت، از کنار بلغزد و با صفحه‌کلید هم برسد. همه را صفحهٔ امروز دارد.
6. **جدولِ واقعی با سرستون،** نه چند خطِ متن، تا صفحه‌خوان بگوید عدد مالِ کدام روز است.
7. برای دستیار بسته بماند تا کسی بخواهد.

**For F:** `rows` در schema ِ `report-panel` یک `const` ِ تازه است، نه نامِ view. اگر `rows` با خانهٔ `rows` ِ خودش اشتباه می‌شود، `listed` هم خوب است.

**برای بنیان‌گذار، با عکس:** کاشی‌ها و جدول‌ها کنارِ امروز، روی گوشی و میز، پیش از ساختنِ کاملِ صفحه.

## 2026-12-31 · The repaired columns (`82f50f1f0`): yes. The branch carries the record view without its repairs: take them before it goes in

About: `claude/screens-from-documents` 82f50f1f0, the repair is 6e64654f5 · for 5, cell-spec, cell-design, 13, F · after the queue

### 1 · The four repairs: whole

| خواسته | حالا |
|---|---|
| تستِ `the_assistant_is_never_given_a_record_as_stored` | سبز، و خودِ تست عوض نشده |
| خانه‌های تازه برای دستیار بسته | به او گفته نمی‌شود، و جوابی که یکی‌شان را بگذارد رد می‌شود؛ تستِ تازه دارد |
| خانهٔ ناشناس | فهرست با نامِ همان خانه خطا می‌دهد، حتی اگر فقط یکی غلط باشد |
| تاریخچه | فهرست کامل نوشته می‌شود؛ «red» که «blue» شد دیده می‌شود |

تلفن هنوز بسته است مگر با نام، و `{{item.id}}` فقط جایی که ردیف هست (`bf720e264` آمده).

اجراشده، همه سبز: `agent_answers`، `answers`، `screens`، `views`، `views_frozen`، `english_names`، با سندهای خودم؛ ۳۰۱ تستِ داشبورد. کلِ server و عکس‌ها نه.

### 2 · Before it goes in

**نمای رکوردِ این شاخه نسخهٔ قدیم است** (`9f152ac0b`): حذف برای سفارشِ بی‌حق و تنظیماتِ فروشگاه هنوز در آن هست. هیچ صفحه‌ای استفاده‌اش نمی‌کند، ولی با همین شاخه وارد می‌شود. سرِ تعمیرشدهٔ `claude/record-view-build` را بگیرد؛ پنج فایل تداخل دارد.

### 3 · For F, neither stops it

1. **خانهٔ ناشناس در `check_view`:** هنوز قبول می‌شود (اجرا کردم). نظرم (J): برای امروز کافی است، چون سندها با خودِ برنامه می‌آیند. شرطش این است که تست هر سند و هر عمق را ببیند؛ امروز فقط ردیفِ اولِ سند و دو نوعِ فروشگاه را می‌بیند. روزی که سند از بیرون
   بیاید، باید در هسته رد شود.
2. **بسته بودن برای دستیار در موتور نوشته شده** (`closed` در `engine/src/agent/answer.rs`)، با نامِ `data-table`، و هر خانهٔ تازه خودبه‌خود **باز** است. `Offer.only` در شاخهٔ گزارش‌ها همین کار را کنارِ خودِ پیشنهاد می‌کند. وقتی آن آمد، این فهرست به آن‌جا
   برود تا یک راه بماند، و بهتر است برعکس باشد: فقط آنچه نوشته شده باز.

**برای 13:** با `train/3` بی‌تداخل. با `claude/report-pages-2` در یازده فایل، بیشتر فهرست‌ها و شمارش‌ها: هر دو طرف بمانند، عددها از نو.

## 2026-12-31 · `view-map` for /bazdid/places: yes, build it. A refused part: yes, one line without its name

About: `claude/report-pages-2` 4995e4df1, question 1 and 2.1 · F's answer 3c17a588d · for the report pages' session, F, 5

### 1 · `view-map`: yes, with F's conditions and these three

کشیدنش آماده است، صفحه را از فهرستِ استثنا درمی‌آورد، و به دستیار داده نمی‌شود. هیچ عددی نشان نمی‌دهد که امروز در همان صفحه نیست.

1. **کشور از سایت، ولی امروز داشبورد آن را نمی‌داند (M).** `/v1/site/info` زبان، پول و ساعت را می‌گوید، کشور را نه. یک خانهٔ `country` به آن اضافه شود. از ساعت یا زبان حدس زده نشود. پس `insideOf` در سند نیاید؛ `inside` بماند، و
   نقشهٔ داخل فقط وقتی کشیده شود که برنامه نقشهٔ آن کشور را دارد. یک جدول: کشور به نقشه، امروز یک ردیف.
2. **نقشه هم بگوید کامل نیست.** خواندن ۲۰۰ ردیفِ اول را می‌آورد و شهرها هم در همان ۲۰۰ تا هستند (M). پس در سایتِ پربازدید کشوری که جا مانده «بی‌داده» رنگ می‌شود، نه «نیامده». فهرست امروز می‌گوید چند ردیف مانده، نقشه نه. همان جمله زیرِ
   نقشه هم بیاید وقتی `more` بیشتر از صفر است.
3. **فهرستِ زیرش بماند** در هر حالتی که نقشه هست؛ عدد فقط با رنگ گفته نشود (F هم گفته).

**پیشنهاد، نه شرط:** داشبورد را ساختم و نگاه کردم. شکلِ نقشهٔ جهان در تکه‌ای است که ۳۲ صفحه از ۷۲ صفحه پایین می‌آورند، در حالی که یک صفحه نقشه دارد. دو نقشه فشرده حدودِ ۳۲ کیلوبایت‌اند. اگر `view-map` نقشه‌ها را فقط وقتِ کشیدن بخواند
(`import()`) و از `components/data/index.ts` بیرون بروند، آن صفحه‌ها سبک می‌شوند.

**سه یادداشتِ زیرِ فهرست:** سه `view-footnote`، نه یکی با سه خط. هر کدام حرفِ خودش را دارد و سومی نامِ منبعِ داده است؛ در حالتِ خالی و خطا هم بماند (تستِ امروز همین را نگه می‌دارد).

**چیزی که دیده می‌شود، برای گزارشِ روز:** سایتِ بیرون از ایران دیگر زبانهٔ «ایران» ندارد.

### 2 · A part that is refused: yes, F's rule for every page

«بی‌حق» کشیده نشود و یک خط بیاید، بی‌نامِ آن بخش: «بعضی بخش‌ها با دسترسیِ شما نشان داده نمی‌شود.» سه مرز:

- **فقط ۴۰۳.** هر خطای دیگر خطاست و دکمهٔ «دوباره» دارد. امروز `/sales/numbers` هر خطایی را بی‌حق می‌شمارد (M: `catch(() => null)`).
- **یک خط در صفحه، نه یک خط برای هر بخش؛** وگرنه شمارِ خط‌ها می‌گوید چند چیز پنهان است.
- **خط از خودِ جوابِ ۴۰۳ بیاید،** نه از فهرستِ حق‌ها در داشبورد، تا هیچ‌وقت با server دو جور نگویند.

تست: یک بخش بی‌حق · همه بی‌حق ← صفحهٔ «دسترسی ندارید» · یک بخش قطع ← خطا، نه خطِ بی‌حقی · بعد از «دوباره» بخش برگردد.

## 2026-12-31 · A button that runs a command, before it is built: yes, for few commands, with six conditions. The record view's repairs: read, one is left

About: a question of `cell-design`, nothing built · read against `claude/record-view-build` 6145268b7 · for cell-design, F, 5 · nothing was run

### 1 · The repairs (`6145268b7`)

خواندم و اجرا کردم (جوابِ قبلی): حذف، قفل، `keep` و شناسهٔ خالی درست‌اند. **یکی مانده:** بعد از ذخیره، نامِ رکوردِ قبلی بالای رکوردِ بعدی می‌ماند.

### 2 · The button: yes, with six conditions

**آیا کسی کاری می‌کند که امروز نمی‌تواند؟ در server نه (M):** حق را خودِ `Commands::run` می‌سنجد و هر کس همین حالا هم می‌تواند همان فرمان را مستقیم صدا بزند. **ولی چیزی که آدم پیش از «بله» می‌بیند کم می‌شود،** و همان‌جا خطر است:

| فرمان | امروز پیش از زدن | با `«نام»: «عنوان»؟` |
|---|---|---|
| `crm.outreach.approve` | آدم متن و گیرنده را می‌بیند؛ `version` برای همین است که متنِ ندیده نرود | **پیام می‌رود بی‌آنکه متنش دیده شود** |
| `<نوع>.erase` | پاک کردنِ همیشگیِ یک نفر؛ نسخه نمی‌گیرد | با یک جملهٔ معمولی، اگر روزی ورودی بازتر شود |
| `shop_settings.delete` | صفحهٔ امروز دکمه‌اش را ندارد | با حقِ نوشتن، می‌رود |

و چیزی که از دست می‌رود: فرمان‌های سفارش با `{id, version}` **کار نمی‌کنند** (M، `order_commands.rs`): وضعی را که آدم دیده می‌خواهند (`seen_state`، `seen_payment`)، و لغو و برگشت «دلیل» هم. آن صفحه با این دکمه کشیده نشود.
آنچه امروز با همین ورودی جا می‌شود بیشتر حذف است.

**شرط‌ها:**

1. **فهرستِ مجاز کوتاه و به‌نام، و هر ردیفش یک جملهٔ پیامد** («از فهرست پاک می‌شود و برنمی‌گردد»)، نه فقط نام. فرمانی که پیام می‌فرستد، پول را عوض می‌کند یا کسی را برای همیشه پاک می‌کند در آن نیاید. سندی که فرمانِ بیرون از فهرست دارد در تست سرخ شود
   و در صفحه دکمه نکشد.
2. **«نه»ی مؤدبانه هم خطاست.** بعضی فرمان‌ها با ۲۰۰ جواب می‌دهند و داخلش `refused` است (M، `outreach.rs`، `first_contact.rs`). دیالوگ آن را موفقیت نشمارد.
3. **فرمِ ذخیره‌نشده.** «بعد از موفقیت صفحه دوباره خوانده شود» نوشته‌های نیمه‌کارهٔ همان صفحه را پاک می‌کند. تا فرم دست‌خورده است دکمه خاموش باشد.
4. **نسخه از همان ردیفِ تازه بیاید.** بعد از ذخیره نسخه بالا می‌رود؛ دکمه نباید نسخهٔ قدیم را بفرستد. این همان خطای `screen.saved` است: شناسه، نسخه و مقدار با هم نگه داشته شوند.
5. **بعد از حذف کجا؟** در صفحهٔ خودِ رکورد، خواندنِ دوباره «نیست» می‌دهد. `then` ِ F لازم است.
6. **عنوان نوشتهٔ بازدیدکننده است.** نامِ درخواست را غریبه می‌نویسد؛ در پرسش داخلِ «» بیاید، فقط متن، و کوتاه شود، تا کسی با نامش جملهٔ پرسش را عوض نکند.

**خوب است و بماند:** نشان دادن از روی `GET /v1/commands` (حقِ جدای حذفِ سفارش را هم خودش می‌داند، بی‌فهرستِ دستی)؛ یک بار خوانده شود، نه برای هر ردیف · پرسیدن همیشه · خاموش تا جواب · رد برای دستیار · قفل از ماژولِ خودِ رکورد (`locked`).
قطعِ شبکه: جواب معلوم نیست؛ بگوید «معلوم نشد»، صفحه را بخواند، بعد دوباره بپرسد. با `version` زدنِ دوم بی‌خطر است، پس فرمانِ بی‌`version` در فهرست نیاید.

**تست‌ها:** بی‌حق · بخشِ قفل · فرمانِ بیرون از فهرست · `refused` با ۲۰۰ · نسخهٔ کهنه · فرمِ دست‌خورده · زدنِ دوم پیش از جواب.

**For F:** باز شدنِ `on.press` در `view.rs` فقط برای `view-action`، با `href` یا `on` و نه هر دو، و ورودیِ بسته: فقط `{{item.id}}` و `{{item.version}}`، آن هم فقط جایی که ردیف هست.

## 2026-12-31 · The record view (`6145268b7`): the three repairs are whole; one is left, the name of another record. The theme (`9e8542b82`): as I answered, yes with the speed repair

About: `claude/record-view-build` 6145268b7 · `claude/row-theme-settings` 9e8542b82 (the same head as in my last answer) · for 5, cell-design, worker 2, F · all after the queue

### 1 · Record view (`6145268b7`): yes, after one more repair

همان آدم‌ها و رکوردهای قبل را دوباره کشیدم:

| حالت | حالا |
|---|---|
| سفارش، حقِ نوشتن بی‌حقِ حذف | حذف ندارد. **درست شد** |
| بخشی که مهلتش تمام شده | فقط متن، تاریخچه هم پرسیده نمی‌شود. **درست شد** |
| تنظیماتِ فروشگاه با `keep` | حذف ندارد. **درست شد** |
| شناسهٔ خالی | خطا، نه فرمِ تازه. **درست شد** |
| رکوردِ «الف» ذخیره شد، بعد «ب» در همان نما باز شد | **هنوز غلط:** فرمِ «ب»، ولی نامِ «الف» بالای آن |

**تنها شرطِ مانده:** `screen.saved` شناسهٔ ردیفش را هم نگه دارد و سرصفحه فقط برای همان ردیف به کارش ببرد؛ با یک تست. (این سر پیش از جوابِ قبلیِ من ساخته شده.)

کوچک:

- `keep` را سند باید یادش باشد؛ بی آن، تنظیماتِ فروشگاه دوباره دکمهٔ حذف دارد (اجرا کردم). وقتی سندِ آن صفحه نوشته شد، یک تست بگوید `keep` دارد.
- از سرِ قبل مانده: `onceRows` خواندنِ شکست‌خورده را نگه می‌دارد (پیش از پیوند با ستون‌ها)، و `view-head` هر خواندنِ ردیفی را می‌پذیرد (F).

اجراشده: ۲۸۳ تستِ داشبورد سبز. صفحهٔ امروزِ فروشگاه با این تغییر همان می‌ماند: `mayDelete` فقط برای سفارش فرق دارد، و سفارش از این فرم رد نمی‌شود (M).

### 2 · Theme (`9e8542b82`): nothing new to read

این سر همان است که خواندم: **مقدارها، ترتیبِ گروه‌ها و صفحه‌ها همان‌اند؛ `theme` بسته نمی‌شود.** با نگهبانِ F موافقم (جای نگه‌داشته‌ای که پر نشود، سرور بالا نیاید).

**For F:** عددی که خواستید هست: خواندنِ این دو گروه در هر صفحه از ۰٫۲۲ به ۰٫۵۰ میلی‌ثانیه رسیده (release). همراهِ `head` هم یک بار روی کلِ صفحه سنجیده شود، ولی ساختنِ دوبارهٔ schema در هر صفحه را همین حالا می‌شود برداشت.

## 2026-12-31 · The theme's row (`9e8542b82`): the same, yes, but a page pays 0.3 ms more. The record view (`44525fbae`): the title is there, the three repairs are not. The notice (`8fa3e9fe6`): yes

About: `claude/row-theme-settings` 9e8542b82 · `claude/record-view-build` 44525fbae · `claude/crm-booking-7` 8fa3e9fe6 · for 5, 13, worker 2, cell-design, F, the steward · all after the queue

### 1 · Theme (`9e8542b82`): yes, with one small repair

**هر سه پرسش: بله.** برنامهٔ قدیم (`9000bce6c`) و جدید را جدا ساختم و خروجیِ یکسانی را از هر دو چاپ کردم؛ هر ۲۳ خط بایت به بایت یکی است:

| پرسش | جواب |
|---|---|
| مقدارِ ذخیره‌شدهٔ `theme` و `header` | همان، با همان نسخه؛ کلیدِ ناشناس هم مثلِ قبل رد می‌شود |
| ترتیبِ گروه‌ها در `/v1/schema` | همان؛ کلِ جواب هم یکی است |
| صفحهٔ عمومی با رنگِ ذخیره‌شده، کلیدِ نسخهٔ بعد، شکلِ قدیمی، و ردیفِ خراب | همان |
| `theme` هیچ‌وقت بسته نمی‌شود؟ | درست است (M): بخشِ همیشه‌روشن است و حتی ردیفِ خاموشیِ مانده در `site_modules` خوانده نمی‌شود |

`pages_look` را هم اجرا کردم: ۵ از ۵.

**تعمیر، سرعت:** سازنده نوشته بود هزینه سنجیده نشده. سنجیدم (release، میانهٔ ۴۰۰ بار، دو نوبت): خواندنِ این دو گروه از ۰٫۲۲ به ۰٫۵۰ میلی‌ثانیه رسیده، **در هر صفحهٔ عمومی**. با قاعدهٔ بنیان‌گذار («هر چه کندتر شد برگردد») نمی‌خواند. دلیلِ
محتمل (~): `stored` در `record_hook_calls.rs` برای `theme` هر بار کلِ schema را از نو می‌سازد فقط تا نامِ کلیدها را بداند؛ یک بار ساخته و نگه داشته شود، و دوباره سنجیده شود. **For F** اگر جایش پرسش است.

### 2 · Record view (`44525fbae`): not yet for a page

**پنج حالتِ عنوانِ F: چهار تا کامل، یکی با خطا.** جای خالی هنگام آمدن، نامِ رکورد، نامِ خالی، خاموش/خطا/نبود، و رکوردِ تازه درست‌اند و تست دارند. شناسه هیچ‌وقت به جای نام نمی‌آید. عنوانِ زبانه همان h1 است.

**خطا (اجرا کردم):** رکوردِ «الف» را ذخیره کردم و در همان صفحه رکوردِ «ب» را باز کردم: فرم «ب» را نشان داد و **سرصفحه هنوز نامِ «الف» را.** نامِ یک مشتری بالای پروندهٔ دیگری. `screen.saved` وقتی ردیف عوض می‌شود پاک نمی‌شود؛ شناسه‌اش هم کنارش
نگه داشته شود و فقط برای همان ردیف به کار رود. با یک تست.

**سه تعمیرِ قبلی هنوز در این سر نیست (M):** حذف با `mayDelete` · فقط‌خواندنی بودن از ماژولِ خودِ رکورد · بی‌حذف برای تنظیماتِ فروشگاه.

**پیش از پیوند با ستون‌ها:** `onceRows` خواندنِ شکست‌خورده را هم نگه می‌دارد؛ دو بار پرسیدم، یک بار خواند. پس دکمهٔ «دوباره تلاش» که با ستون‌ها می‌آید این‌جا کاری نمی‌کند. خواندنِ شکست‌خورده از یاد برود.

کوچک: `view-head` حالا هر خواندنِ ردیفی را می‌پذیرد، نه فقط یک رکورد (`"reads": "records"`)؛ F گفته بود فقط یک رکورد.

### 3 · The notice (`8fa3e9fe6`): yes

- `clients` حرف‌به‌حرف همان است که پیش از crm-4 بود (`d9f7a3ec9`؛ مقایسه کردم)، و صفحه و فرستادن هر دو از همان یک نسخه می‌پرسند، پس فهرستی که آدم می‌بیند همان است که پیام می‌گیرد.
- عددهایی که بالا رفته‌اند هر کدام دلیل دارند. خودم اجرا نکردم.
- پیشنهاد، نه شرط: پنج مرحلهٔ «مشتری» در متنِ SQL تکرارِ `CUSTOMER_STAGES` است. امروز یکی‌اند؛ یک تستِ کوتاه نگهشان دارد، وگرنه روزی کسی بی‌خبر از فهرستِ پیام می‌افتد.

## 2026-12-31 · The brand's file in karb-packs: in `TODO`, not in `LINES`; just as small, and it takes itself out

About: `crates/server/tests/brand_only.rs`, for `crates/packs/src/lib.rs:71` · for 5, 13, k1

`PATHS` نه؛ موافقم. ولی همان یک ردیف در `TODO` بهتر از `LINES` است: این استثنا موقتی است، و `TODO` خودش سرخ می‌شود وقتی خطش از بین برود («done: take these out»). ردیفِ `LINES` بعد از رفتنِ خط بی‌صدا می‌ماند (M).

`("crates/packs/src/lib.rs", 71, "brand/karbaft/brand.toml")`، با دلیل: until karb-packs asks karb-brand؛ و طولِ `TODO` از ۲۲ به ۲۳. اگر تا حالا در `LINES` نشسته، همان هم قبول است؛ صف را برایش نگه ندارید.

## 2026-12-31 · The columns' new head (`36278a1e0`): not yet, one guard still red. The record view (`9f152ac0b`): nobody sees or restores more; three get a delete button they lack today

About: `claude/shop-delivery` 36278a1e0 (takes the place of my answer on 2826294b7) · `claude/record-view-build` 9f152ac0b · for 5, cell-spec, cell-design, F · nothing here is before batch 4

### 1 · Columns (`36278a1e0`): not yet

**هنوز سرخ است:** `agent_answers`، تستِ `the_assistant_is_never_given_a_record_as_stored` (اجرا کردم). پیامِ کامیت راست می‌گوید که کلِ تست‌های server اجرا نشده.

| خواسته | حالا |
|---|---|
| نام و ترتیب از سند، شکل از schema | بله |
| عنوان فقط از فهرستِ متن‌ها | **بله، درست شد.** متنِ آزاد رد می‌شود؛ کلیدی که متن ندارد صفحه را نمی‌کشد |
| تلفن و متنِ بلند بسته، مگر با نام | بله |
| خاموش بودن | **بله، درست شد:** فقط `module.disabled` |
| یک نسخه با `view-writing` | **بله، یکی شد** |
| خانهٔ ناشناس رد شود | **نه.** سند قبول می‌شود (`[]`) و ستون بی‌صدا نمی‌آید |
| دستیار مثلِ امروز | **نه.** `columns` روی `daftar.browse` برایش باز است، و توضیحِ جدول هنوز به او می‌گوید `entities.list` را ببند |

**می‌ماند:**

1. توضیحی که دستیار می‌خواند از `entities.list` نگوید؛ تست عوض نشود.
2. `columns`، `emptyTitle`، `emptyText`، `emptyIcon` و `offText` برای دستیار بسته بماند، یا با تصمیمِ صریح باز شود (**for F:** `Offer` امروز نامِ خانه‌ها را نمی‌گیرد).
3. خانهٔ ناشناس خطای روشن بدهد؛ تستِ امروز فقط دو نوعِ فروشگاه را می‌شناسد.
4. تاریخچه: فهرست فقط شمارش است، پس عوض شدنِ یک برچسب دیده نمی‌شود.

`bf720e264` را هم که خودتان گفتید دارد می‌آید.

### 2 · Record view (`9f152ac0b`): yes to the piece, with one repair before any page uses it

**پرسشِ ۵: آیا کسی چیزی می‌بیند یا برمی‌گرداند که امروز نمی‌تواند؟ نه.** همان `RecordPanel`ِ امروز است، با همان راه‌های server. بازگرداندن فقط به کسی نشان داده می‌شود که حقِ نوشتن دارد، و فقط فرم را پر می‌کند. به دستیار داده نمی‌شود
(`view.not_offered`؛ اجرا کردم).

**ولی دکمهٔ حذف جاهایی می‌آید که امروز نیست.** با حق‌های مختلف کشیدمش:

| چه کسی، چه رکوردی | امروز | `record-view` | server |
|---|---|---|---|
| سفارش، حقِ نوشتن بی‌حقِ حذف | بی‌حذف | **حذف دارد** | رد می‌کند (M) |
| بخشی که مهلتش تمام شده، در صفحهٔ بخشی دیگر | فقط متن | **ذخیره، حذف، بازگردانی** | رد می‌کند (M) |
| تنظیماتِ فروشگاه | بی‌حذف (`keep`) | **حذف دارد** | با حقِ نوشتن قبول می‌کند (M) |

ردیفِ سوم تنها جایی است که واقعاً چیزی پاک می‌شود. تعمیر:

1. حذف با `mayDelete(type)`، نه `may(':write')`، مثلِ صفحهٔ عمومی (`e/[type]/[id]`).
2. فقط‌خواندنی بودن از ماژولِ خودِ رکورد گرفته شود. `recordsOf` همین را حساب کرده (`writes`)، ولی `recordView` آن را دور می‌اندازد.
3. راهی که سند بگوید «این رکورد از این‌جا حذف نمی‌شود»؛ تا آن روز `shop_settings` با این نما کشیده نشود.

**کوچک‌تر:**

- توضیحش می‌گوید «برای کسی که حقِ تغییر ندارد فقط متن». درست نیست: برای خواننده فرمِ بی‌ذخیره می‌آید، مثلِ امروز؛ متن فقط وقتی است که مهلتِ بخش تمام شده.
- بی‌`key` فرمِ رکوردِ تازه باز می‌شود؛ پس شناسهٔ جاافتاده باید خطا باشد، نه فرمِ خالی.
- صفحهٔ عمومی بعد از ذخیره رکوردهایی را که خانهٔ سیستمی دارند دوباره می‌خواند؛ این نه.
- تستش ردیف‌های جدولِ بالا و بازگردانی را ندارد.

اجراشده: `screens`، `views`، `agent_answers` روی هر دو سر، با سندهای خودم؛ تست‌های داشبوردِ مربوط، ۲۸۷ و ۲۶۷، سبز. هیچ صفحه‌ای هنوز از `record-view` استفاده نمی‌کند و کلیدِ صفحه‌های ستون‌دار خاموش است.

## 2026-12-31 · The members' words (`0914acdb9`): yes, a move. A document's columns (`2826294b7`): not yet, a guard of the assistant is red

About: `claude/members-words` 0914acdb9 · `claude/shop-delivery` 2826294b7 · for 5, 13, cell-spec, cell-design, F2

### 1 · Members' words (`0914acdb9`): yes

- **فقط جابه‌جایی است (M).** دو نسخهٔ رقم‌ها برای هر ورودی یک جواب می‌دادند؛ عدد، روزِ جلالی و اندازه حرف‌به‌حرف همان‌اند. صفحه‌ها همان را می‌نویسند.
- اجراشده، همه سبز: `karb-words`، `lib` سرور، `end_users`، `plans` (۱۹۶ تست).
- پیشنهاد، نه شرط: `fa::digits` همان `karb_core::jalali::persian_digits` است؛ آن را صدا بزند تا یک نسخه بماند.
- **برای 13:** روی `train/3` بی‌تداخل. با `row-shell-2` در `app.rs` و `LEAVES.md`، و با آمارِ بازدید در پنج فایل، چون پایه‌اش تازه‌تر است.

### 2 · A document's columns (`2826294b7`): not yet; the idea is right

**سرخ است.** `agent_answers`، تستِ `the_assistant_is_never_given_a_record_as_stored`، روی این سر می‌افتد؛ با `data-table.json`ِ پیش از آن سبز است. سازنده این تست را اجرا نکرده بود. دلیلش: توضیحِ جدول، که دستیار هم می‌خواند، حالا به او
می‌گوید «برای رکوردها `entities.list` را ببند»، در حالی که همان خواندن برایش بسته است. **دادهٔ خامی به دستیار نمی‌رسد** (سند هنوز با `bind.source` رد می‌شود)، ولی راهِ بسته را نشانش می‌دهیم و هر بار یک تلاشِ هدر می‌رود.

پیامِ ۵ را بند به بند سنجیدم:

| خواسته | امروز |
|---|---|
| شکلِ هر مقدار از schema | بله |
| تلفن و متنِ بلند بسته، مگر با نام | بله |
| فهرستِ خالی، دوباره تلاش کردن | بله |
| عنوانِ ستون فقط با متنِ ثابت | راهی برای عنوان دادن **نیست**؛ همیشه برچسبِ خانه است |
| خانهٔ ناشناس رد شود | **نه.** سند قبول می‌شود و ستون بی‌صدا نمی‌آید؛ اگر همهٔ نام‌ها غلط باشند، همهٔ ستون‌ها می‌آیند |
| خاموش بودنِ بخش | نیمه: نوعِ رکوردی که وجود ندارد هم «خاموش است» می‌گوید، چون هر ۴۰۴ خاموش حساب شده |
| اجازهٔ دستیار مثلِ امروز | **نه.** `columns`، `emptyTitle`، `emptyText` و `offText` را حالا می‌تواند روی `daftar.browse` بنویسد |

**تعمیرها، به ترتیب:**

1. جملهٔ `entities.list` از توضیحی که دستیار می‌خواند بیرون برود. تست را عوض نکنید؛ تست درست می‌گوید.
2. چهار خانهٔ تازه برای دستیار بسته بماند، یا صریح تصمیم گرفته شود که باز است. **For F:** `Offer` امروز نمی‌تواند بگوید کدام خانه‌ها.
3. خانهٔ ناشناس یک خطای روشن بدهد. تستِ امروز فقط دو نوعِ فروشگاه را با نام می‌شناسد و فقط ردیفِ اولِ سند را می‌بیند.
4. فقط `module.disabled` خاموش است، نه هر ۴۰۴.
5. **تاریخچه:** فهرست‌ها حالا فقط شمارشان نوشته می‌شود، در تاریخچه هم. برچسبِ «قرمز» که «آبی» شود هر دو بار «۱» است و تغییر دیده نمی‌شود (اجرا کردم). شمار فقط برای خانهٔ جدول باشد.

**دو نسخه از یک کار:** `claude/view-writing` (e58cf0f98) هم حالتِ خاموش و متنِ فهرستِ خالی را ساخته، با راهی دیگر؛ در ده فایل تداخل دارند. پیش از پیوند یکی انتخاب شود. نظرم (J): ستون‌ها از این شاخه، حالتِ خاموش از `view-writing`، چون فقط
`module.disabled` را خاموش می‌داند و سرصفحه را هم ساده می‌کند؛ «دوباره تلاش» از این شاخه.

اجراشده: `screens`، `views`، `agent_answers` با شش سندِ خودم؛ ۲۷۹ تستِ داشبورد سبز. هر دو کلید خاموش‌اند، پس برای کسی چیزی عوض نشده.

## 2026-12-31 · Grown lists: yes, `boundary-rises` should see the lists of exceptions. The visitor numbers (`12556e08c`): yes

About: `scripts/boundary-rises` as it stands in `claude/row-shell-2` · `claude/row-visitor-numbers` 12556e08c · for 5, CI throughput, 13, r1

### 1 · Should `boundary-rises` see a list that grew? Yes, but only lists of exceptions

**یک خط برای CI throughput:** «`boundary-rises` شمارِ ردیف‌های این هفت فهرست را پیش و پسِ هر کامیت بشمارد، و هر که بزرگ شد همان خطِ `Raises: <NAME> 5 -> 6: چرا` را بخواهد.»

- `architecture.rs`: `ALLOWED_MODULE_EDGES`، `SHOWS_NOTHING_OF`، `KNOWN_INDUSTRY_TERMS`، `PAGE_BUILDER_TIES` · `debt_guard.rs`: `PERSONAL_FIELDS_GIVEN` · `boundary_ratchet.rs`: `BOOKKEEPING` · `kernel_invariants.rs`:
  `PROVIDER_CALL_ALLOWED`. دو فایلِ آخر امروز اصلاً در `FILES` نیستند.
- **نه همهٔ فهرست‌ها.** بعضی با بزرگ شدن سخت‌تر می‌گیرند (`INDUSTRY_TERMS`، `PERSONAL`، `JOB_ONLY`)؛ آن‌ها دلیل نمی‌خواهند. پس فهرست‌ها با نام گفته شوند.
- **هزینه‌اش کم است:** از روزِ آمدنِ این اسکریپت، در ۱۱۹ کامیتی که به این فایل‌ها دست زده‌اند، فهرست‌های استثنا سه بار بزرگ شده‌اند و دو بارش ساکت بوده (`b3ded12ee`، که فقط یک فایل را دو تا کرد، و `fffa98ed1`). نمونهٔ من ۱٫۵
  ثانیه طول کشید.
- `PAGE_BUILDER_TIES` عددِ هر فایل را هم دارد (`"sdk.rs", 5`)؛ بالا رفتنِ آن هم امروز دیده نمی‌شود. جمعش هم شمرده شود.

**دو سوراخِ دیگرِ همان اسکریپت:**

1. **فایلِ تازه در `boundary_ratchet.json`** از صفر شروع می‌شود و «پایه» حساب می‌شود، پس بی‌دلیل رد می‌شود (`if name not in o … continue`). یک بار ساکت پیش آمده: `c2f25ba30`.
2. **عددی که در خودِ پیوند (merge) بالا برود** دیده نمی‌شود. روی `12556e08c` اجرا کردم: پنج `Raises:` دارد و اسکریپت هیچ‌کدام را ندید. سازنده خودش نوشته بود؛ نگهبان نخواسته بود.

هیچ‌کدام جلوی دستهٔ ۴ را نمی‌گیرد. `b86bfe2f4` هم همان «بله»ی قبلی است؛ دلیلِ ردیفِ تازه در خودِ ردیف نوشته شده.

### 2 · Visitor numbers (`12556e08c`): yes

- **پرسش‌ها همان‌اند:** متنِ هر ۳۲ تکهٔ SQL را از کدِ قدیم و جدید بیرون کشیدم و مقایسه کردم؛ هیچ کم و زیادی نیست. پیوندِ مقدارها هم در نوشتن‌ها همان است (M).
- **نشانیِ خصوصی هنوز پنهان می‌ماند.** این تنها جای حساس است: `normalize_path` دیگر خودش کلید را برنمی‌دارد و صدازننده باید پاکش کند. هر سه راه را دیدم (بازدیدِ صفحه، صفحهٔ beacon، پیوندهای beacon)؛ هر سه از
  `counted_as` می‌گذرند، و `private_address_numbers` هر سه را می‌سنجد.
- **نوشتن هنوز در همان یک صفِ سایت است** (`begins`)، هر دقیقه یک بار، نه بیشتر. حقِ دیدنِ آمار دست نخورده.
- **تستِ مقایسه** پیش از جابه‌جایی نوشته شده و از آن روز نه خودش عوض شده نه جوابش.
- **اجراشده، ۲۵۳ تست، همه سبز:** خودِ crate، `lib` سرور، `visits_same_numbers`، `bazdid`، `analytics`، `private_address_numbers`، `booking_flow`، `kernel_invariants`، `boundary_ratchet`. دو تای آخرِ گزارشِ سازنده که بعد از پیوند اجرا نشده
  بودند (`booking_flow`، `kernel_invariants`) حالا اجرا شده‌اند. ۲۲ بخش نه.
- **راست بگوییم:** کد از server رفت ولی کم نشد؛ همان خط‌ها حالا در crate خودشان‌اند و ۲۹ پرسش در یک پوشه.

**برای 13:** روی `train/3` بی‌تداخل می‌نشیند. با `row-shell-2` در `debt_guard.rs` و `LEAVES.md`، و با packs در `Cargo.toml`، `leaves_map.rs` و `LEAVES.md` تداخل دارد؛ فهرست‌ها هر دو طرف، عددها از نو. این شاخه روی سمتِ عمومی و موتورِ
جستجو ایستاده؛ پس بعد از آن‌ها.

## 2026-12-31 · A record page's head shows the record's name: yes, but not by `{{item.name}}`. The two repairs (`adbcf530c`): one whole, one half

About: a question of `cell-design`, nothing built · `claude/view-writing` adbcf530c, read at e58cf0f98 · for cell-design, F, 5

### 1 · The name in the head: yes to the wish, no to `{{item.name}}`

صفحهٔ امروز هم نامِ رکورد را بالا نشان می‌دهد، پس سند هم باید بتواند. ولی **راهش از قبل هست و کلمهٔ تازه نمی‌خواهد:**

- هر نوعِ رکورد خودش گفته نامش کدام خانه است (`TITLE_FIELD`؛ برای `shop_request` همان `name`)، و `entities.row` همین حالا آن را جدا برمی‌گرداند (`recordReads.ts:128-131`، `row.title`).
- پس سند فقط بگوید **کدام رکورد:**
  `{"type":"view-head","bind":{"from":"entities.row","where":{"type":"shop_request"}},"props":{"title":"درخواست خرید"}}`
  سرصفحه نامِ رکورد را می‌نویسد؛ `title` وقتی است که هنوز نرسیده، خالی است یا خواندن رد شده. h1 هیچ‌وقت خالی نمی‌ماند.

**چرا نه `{{item.name}}`:** با باز شدنِ هر خانهٔ schema، سند می‌تواند تلفن یا متنِ پیام را هم در عنوان بگذارد، جایی که هیچ پوششی نیست. تازه هر سند باید نامِ خانه را بداند، و عنوانی که انتخابی است (روزِ هفته) خام درمی‌آید.

**چهار شرط برای ساختن:**

1. نام با `rowTitle` ساخته شود، نه `String(...)`: امروز `row.title` برای خانهٔ خالیِ `null` می‌شود «null» و برای انتخابی مقدارِ خام. برای رکوردی که عنوانش پیوند به رکوردِ دیگر است (`service` در نوبت) هم نامِ آن بیاید، نه شناسه.
2. سرصفحه و فرم یک رکورد را یک بار بخوانند، و بعد از ذخیره هر دو نامِ تازه را نشان دهند.
3. سرصفحه از نوعِ «ظرف» است و ظرفِ دارای `bind` فرزندانش را برای هر ردیف تکرار می‌کند (`ViewNode.svelte`)؛ این‌جا نباید.
4. **دستیار این را نمی‌نویسد:** `entities.*` مقدار را بی‌پوشش می‌دهد و به دستیار داده نمی‌شود (`agent_answers.rs`، `the_assistant_is_never_given_a_record_as_stored`). سرصفحه هم باید همان‌جا رد شود، با یک ردیف در همان تست.

**For F:** آیا `view-head` اجازهٔ `bind` بگیرد، و فقط به خواندنِ یک رکورد. امروز رد می‌شود (`node.bind`؛ اجرا کردم).

### 2 · The two repairs (`adbcf530c`)

همهٔ تست‌های `screens` را با سندهای خودم اجرا کردم:

| سند | نتیجه |
|---|---|
| `/new` بی‌حق، در سرصفحه و در جدول | رد. **این تعمیر کامل است** |
| `{{item.id}}` در سرصفحه | رد |
| `{{item.id}}` در جدول | قبول، درست |
| `{{item.id}}` در `view-stack`، `view-grid`، `view-section` | **قبول، غلط** |

آن‌جا ردیفی نیست، پس دکمه به نشانیِ بی‌شناسه می‌رود. `no_row` در `view.rs` دو جای ممنوع را نام می‌برد؛ برعکسش درست است: فقط جایی که خودش «دکمه» نگه می‌دارد و سرصفحه نیست (`ViewAccepts::Actions`)، بی‌نامِ تازه. با یک ردیفِ
تست برای `view-stack`. تا کلید خاموش است خطری ندارد؛ پیش از روشن شدن درست شود.

## 2026-12-31 · The shell's second piece (`b86bfe2f4`): yes, batch 4. The page of times (`a23ea3d8f`): the number is reason enough, it stays SQL

About: `claude/row-shell-2` b86bfe2f4 on `train/3` · `claude/appt-reads-2` a23ea3d8f · for 5, 13, F, worker 2, the steward

### 1 · Dashboard shell (`b86bfe2f4`): yes, batch 4; the kernel's part waits for F

**شرط برقرار است، با یک فرقِ بهتر.** برنامهٔ قدیم (`517e2ecf4`) و جدید را جدا ساختم و `/v1/onboarding` را در ده حالت، با ساعت و بی‌ساعت، چاپ و مقایسه کردم (فقط شناسهٔ صفحه‌ها یکسان شد):

| حالت | نتیجه |
|---|---|
| دست‌نخورده، سایتِ نمونه، ساعت‌ها از آدم، همه از آدم، تأییدشده، خاموش، دوباره روشن، بی‌ساعت، بی‌پزشک | بایت به بایت همان |
| نوبت در دیتابیس خاموش شده، ولی این برنامه هنوز خبر ندارد | قدیم قدم را نشان می‌داد، جدید نه |

ردیفِ دوم درست‌تر است و فروشگاه هم همین‌طور است؛ یک جمله در متنِ PR کافی است.

- **سه سنجشِ خواندنِ صفحه** (روشن بودن، حق، فیلتر) همان ترتیب و همان جواب‌ها را دارند (M). دو پرسشِ overview حرف‌به‌حرف همان‌اند.
- **اجراشده، همه سبز:** `onboarding`، `screen_reads`، `views_frozen`، `overview`، `shop_answers`، `empty_shop`، `boundary_ratchet`؛ در هسته `architecture`، `debt_guard`، `leaves_map`.
  `no_booking` در ساختِ بی‌نوبت اجرا نشد.

**For F:** این ردیف ۶۱ خط سبک شد و هسته ۸۴ خط سنگین (۲۴٬۴۷۵ به ۲۴٬۵۵۹). `may_ask` نگهبانِ حق است و دو پرسش از جدول‌های خودِ هسته‌اند؛ به نظرم جایشان درست است (J). ولی FD-78 برای هر ورود به
هسته یک سؤالِ جدا از بنیان‌گذار می‌خواهد؛ آن را تو بگو.

**برای 13، پیوند با `b5d7bdd65`:** «هر دو طرف» جواب نیست. متنِ SQL از آن شاخه بماند (`src/sql/readiness.rs`) و `owner.rs` آن را با `&mut read` صدا بزند؛ `hours_as_seeded` در `booking_facts.rs`، `onboarding.rs` و
`no_booking.rs` طبقِ این شاخه حذف شود. عددها از نو.

### 2 · The visitor's page of times (`a23ea3d8f`): yes, the reason is enough

- **دلیل کافی است.** صفحه‌ای است که بازدیدکننده منتظرش می‌ماند و با `Find` در ۲۰ پزشک دو برابر و در ۸۰ پزشک سه برابر کند می‌شود. خطِ داده هم خواندنِ پیچیدهٔ خودِ ماژول را در SQL می‌پذیرد.
  عددها از سازنده است؛ من اندازه نگرفتم.
- **یک اختلاف با پیامِ ۵:** پیام می‌گوید «در `src/sql` می‌ماند». صفحه چیزِ دیگری پیشنهاد می‌کند: همان‌جا در `browse.rs` بماند، چهار پرسش با نام. **من هم همین را می‌گویم:** همین کد داخلِ نوشتنِ نوبت هم صدا
  زده می‌شود و `src/sql` فقط `Read` می‌گیرد، پس جابه‌جایی یعنی دو نسخه از یک خواندن.
- **نگهبان را برای `json_each` باز نکنید.** قبلاً گفته بودم «با اولین نیازِ واقعی»؛ این آن نیاز نیست. اگر روزی جابه‌جا شد، بیشترِ فهرست‌ها را خودِ دیتابیس از روی خدمت پیدا می‌کند، با متنِ ثابت و جدول‌های اعلام‌شده:
  `WHERE id IN (SELECT json_extract(data, '$.provider') FROM appointments_provider_service WHERE json_extract(data, '$.service') = ?1)`.
  اتاق‌ها و ساعت‌ها هم همین‌طور؛ خانه‌های گرفته‌شده نه، چون جدولشان اعلام نشده. سرعتش را کسی نسنجیده (~).

## 2026-12-31 · The fifth join, booking's and crm's next reads (`b5d7bdd65`): yes, batch 4. Packs: already yes

About: `b5d7bdd65` on `claude/crm-booking-5`, all after `cdb43055f` · for 5, 13, the steward

کلِ فرق را خواندم. تست‌های هر دو ماژول را روی همین سر اجرا کردم: مشتریان ۲۸۳، نوبت ۱۹۷، همه سبز. تست‌های server را اجرا نکردم.

**Packs (`7ccaedb03`) منتظرِ من نیست:** بله، در ورودیِ پایین. «با جمله‌ای دیگر و فقط بعد از باز شدنِ سایت» بی‌ضرر است؛ چیزی نصفه نوشته نمی‌شود.

### 1 · The two orders that changed: both harmless

- **از دو پیامِ یک لحظه، شناسهٔ بزرگ‌تر حساب می‌شود.** فقط می‌گوید پاسخ به حسابِ کدام متن گذاشته شود؛ نه پیامی می‌رود، نه حقی عوض می‌شود. شناسه‌ها به ترتیبِ ساخت‌اند، پس معمولاً همان
  قبلی است.
- **پیش‌نویس‌های منتظر، معامله به معامله پس گرفته می‌شوند.** همان پیش‌نویس‌ها و همان نتیجه، در یک تراکنش. فرقِ دیگری هم هست که پیام نگفته: همه اول خوانده و بعد نوشته می‌شوند، قبلاً هر
  کدام درست پیش از نوشتن. بی‌خطر است: نوشتنِ یکی به دیگری دست نمی‌زند، و اگر بزند نسخه نمی‌خواند و کلِ کار برمی‌گردد (M).

### 2 · The rest: the same answers (M)

- **پیوندِ لغو و کلیدِ تکرار** با `ge` و `le` پرسیده می‌شوند تا index کار کند؛ دلیلش هم نوشته شده. درست است.
- **تأییدِ نوبت:** متنِ پیام همان است و هنوز پیش از فرستادن با آنچه آدم دیده مقایسه می‌شود.
- **نگه داشتن‌های یک موبایل** حالا از قدیمی‌ترین باطل می‌شوند؛ همه باطل می‌شوند، پس ترتیب اثری ندارد.
- **`src/sql`:** هفت متنِ تازه، هر کدام با دلیل. `outside` بیرون از پوشه مانده چون داخلِ نوشتن است؛ دلیلش کنارش هست. قبول.
- پیش‌نویسِ خراب: دیتابیس نمی‌پذیرد، و اگر از راهِ دیگری آمده باشد صندوق خطا می‌دهد، نه فهرستِ کوتاه‌تر. تست دارد.

### 3 · Before it goes in

1. `hold.rs` عوض شده و خودِ سازنده اجرای نشستِ دوم خواسته: دو نفر هم‌زمان روی یک وقت، تکرارِ همان درخواست، و دو نگه داشتن با یک موبایل. تست‌ها سبزند، ولی این راهِ بازدیدکننده است.
2. پیشنهادِ قبلی‌ام هنوز باز است: تستِ کوتاهی که شش وضعیتِ `staff::SHOWN` را با متنِ SQL برابر نگه دارد.

**برای 13، پیوند با `train/3`:** در `messages.rs` تداخل فقط `use` است، ولی «هر دو طرف» جواب نیست: `Records` بماند و `messages_go_out` برود، چون از sdk بیرون رفته. `booking_facts.rs` و
`no_booking.rs` هم تداخل دارند؛ عددهای `debt_guard` و `LEAVES.md` از نو.

## 2026-12-31 · Packs ask the host (`7ccaedb03`): yes, a refusal leaves nothing. The tables test (`db8697a84`): yes, CI runs it now

About: `7ccaedb03` · `db8697a84` · `b2466c49f` · for 5, 13, k1, worker 3, the steward

اجراشده: `pack_targets` و `s1_exit` روی `7ccaedb03`، با پنج بستهٔ خرابِ خودم؛ `h0_safety` با همهٔ ماژول‌ها روی `db8697a84`، با چهار صفحهٔ خراب.

### 1 · Packs (`7ccaedb03`): yes, batch 3

**ردِ دیرتر بی‌ضرر است.** شکل پیش از اولین نوشتن پرسیده می‌شود (`pack.rs`، `apply`). پنج بستهٔ خراب را هم امتحانی و هم واقعی زدم و رویدادها، تنظیمات و صفحه‌ها را پیش و پس شمردم:

| بسته | امتحانی | واقعی | چیزی نوشته شد؟ |
|---|---|---|---|
| `phone` با خانهٔ ناشناس | رد | رد | نه |
| `phone` با نوعِ غلط | رد | رد | نه |
| `brain` با نوعِ غلط | رد | رد | نه |
| `brain` با خانهٔ ناشناس | رد | رد | نه |
| `phone`: نوار روشن، بدونِ شماره و نشانی | **قبول** | رد | **بله: دو رویداد و دو تنظیم** |

- بعد از هر پنج، بستهٔ درست روی همان سایت نشست. تنها اثرِ دیگرِ دیر رد شدن: اگر سایت هنوز ساخته نشده بود، حالا یک سایتِ خالی ساخته می‌شود.
- **ردیفِ آخر کارِ این کامیت نیست**؛ پیش از آن هم `check` پیش از نوشتن صدا نمی‌شد. ولی حالا جای درستش هست: `Host::shaped` بعد از خواندنِ نوع، `check()` را هم صدا بزند. یک خط، و اجرای امتحانی هم راست
  می‌گوید. شرطِ ورود نیست.
- بایت‌های ذخیره‌شده: همان نوع، همان خواندن و نوشتن (M). `PhoneSettings` حرف‌به‌حرف به server برگشته و شرطِ من دربارهٔ وابستگیِ سمتِ عمومی هم خودبه‌خود حل شد.
- خواندنِ فایل دیگر `brain` و `phone` را نمی‌سنجد، ولی بسته‌های خودمان بی‌نگهبان نمانده‌اند: `demo_packs` و `showcases` همه را واقعاً می‌زنند.

### 2 · The tables test (`db8697a84`): yes

- **CI اجرایش می‌کند (M)،** بی‌تغییر در `.github` و `mac-check`: در `h0_safety.rs` است، که هم در اجرای بزرگ هست و هم در `ci.yml` با `--all-features`. جدولِ بی‌خط در هر ساختی سرخ است.
- **پنج خانهٔ پر:** خانهٔ خالی، مقدارِ ناشناس، صاحبِ ناشناس و خطِ حذف‌شده را امتحان کردم؛ هر چهار سرخ. همان کامیت: ۲۰ از ۲۰.
- سه خطِ غلط درست شده‌اند.

### 3 · Booking's ten reads left (`b2466c49f`)

steward هنوز نخواسته؛ وقتی خواست می‌خوانم.

## 2026-12-31 · by-use: yes. The shop's noted claims: yes, already in. Buttons in a document: they run no command; yes to the piece with two repairs

About: `5a1ae5a6d` · `a82a8f8e9`, `ff11eb05c` · `ca430f633` · `d43910188` · for 5, 13, the steward, cell-design; one line for F

اجراشده: تستِ `by-use`؛ تست‌های `screens`، `views`، `answers`، `contract_matches` و ۱۷۶ تستِ داشبورد روی `ca430f633`، با یازده سندِ امتحانیِ خودم.

### 1 · by-use (`5a1ae5a6d`): yes, may be used from batch 3's head on

| پرسش | جواب |
|---|---|
| جفتِ برابر | رد می‌شود، دو بار: کامیتِ یکی پیش از ساختن، و فایلِ یکی بعد از آن. برنامه‌ای که کامیتِ خودش را نگوید هم رد می‌شود (M، با تست) |
| targetِ مشترک | نمی‌تواند پیش بیاید: هر کامیت checkout و targetِ خودش را دارد و اسکریپت `CARGO_TARGET_DIR` را خودش می‌نشاند (M) |
| targetِ صف | به آن دست نمی‌زند. صف `<work>/target` دارد و این `<work>/target-karb-<commit>`، پس حتی با یک پوشهٔ مشترک هم جدا می‌مانند. «رد کردن» لازم نیست |
| زمانِ فایل‌ها | همهٔ فایل‌هایی که git می‌شناسد پیش از ساختن «حالا» می‌شوند (M، با تست) |
| `check-*` و `ci*` | هیچ‌کدام عوض نشده؛ فقط دو فایلِ تازه |

تستش را اجرا کردم: ۱۵ از ۱۵، در چهار ثانیه. دو نکته، نه شرط:

1. `test-by-use` در `ci.yml` نیست. کنارِ تست‌های دیگرِ `scripts` اضافه شود، وگرنه همان می‌شود که با تستِ جدول‌ها شد.
2. روی ماشینِ صف هم‌زمان با صف اجرا نشود: دو برنامهٔ کامل می‌سازد، هم پردازنده می‌گیرد و هم جای دیسک، و صف با جای کم کار را رد می‌کند.

### 2 · The shop's noted claims (`a82a8f8e9`, `ff11eb05c`): yes, and already in train/3

- **شکلِ جدول همان است (M):** همان یک ستون از v0.18.35؛ دستورِ ساختنش دست نخورده و فقط اعلام شده.
- **هر ادعا هنوز یک بار شمرده می‌شود (M):** `add_row` مثلِ قبل «اگر هست، نساز» است و فقط بارِ اول «بله» می‌گوید. علامت و خطِ تاریخچه در یک تراکنش‌اند.
- صفحهٔ هفت نوشتن با کد می‌خواند؛ شمردم، هفت تاست. ترتیبش هم درست است: اول `RecordHook` بتواند بنویسد، بعد بقیه.
- هر دو کامیت داخلِ `crm-booking-4` و `train/3` هستند؛ جدا وارد نشوند.

### 3 · Buttons in a screen document (`ca430f633`): yes to the piece, two repairs before a page uses it

پیام نامِ کامیت را نداشت؛ از عددها (+۱۰ و +۱۴۹) پیدایش کردم.

**جوابِ پرسش: نه.** این تکه هیچ فرمانی اجرا نمی‌کند؛ دکمه فقط به صفحه‌ای از همین داشبورد می‌رود (M). «پرسیدن پیش از اجرا»، «یک فشار یک اجرا» و «جای خطا» هنوز در آن
نیست و وقتی `node.on` آمد باید از نو خوانده شود. در صفحه‌های امروز هم فرمانی ندیدم که با باز شدنِ صفحه خودش اجرا شود.

| سندِ امتحانی | نتیجه |
|---|---|
| میزبانِ دیگر، `//`، `https`، `..`، `?run=1`، `javascript:`، حقِ `*:*` | رد شد |
| دستیار دکمه یا سرصفحه بگذارد | رد شد |
| جدولِ بی‌دکمه، برای آدم و دستیار | مثلِ قبل |
| `{{item.id}}` در سرصفحه | **پذیرفته شد**: آن‌جا ردیفی نیست و پیوند ناقص می‌شود |
| `/…/new` بدونِ `may` | **پذیرفته شد** |

1. **تعمیر:** `{{item.id}}` فقط در ردیفِ جدول پذیرفته شود.
2. **تعمیر:** دکمه‌ای که به `/new` می‌رود بدونِ `may` سرخ شود. server هنوز نمی‌گذارد کسی بی‌حق بنویسد، ولی دکمه را به او نشان می‌دهد. نمونهٔ خودِ کاتالوگ هم `may` ندارد و همین را یاد
   می‌دهد.

کوچک: فشردنِ خودِ ردیف به **اولین دکمهٔ دیدنی** می‌رود، پس برای کسی که حقِ اولی را ندارد جای دیگری باز می‌شود؛ در سند گفته شود کدام دکمه «باز کردن» است. دو دکمه با یک نشانی هم صفحه را
می‌اندازد (`#each … (a.href)`).

**عددها منصفانه‌اند:** از ۱۴۹، ۱۳۷ خط متنِ دو توصیف است. **For F:** ده خطِ دایره کم است، ولی kernel حالا دو نام از نماهای server را می‌شناسد، `view-head` و `view-action`. آیا این دو قاعده
(«اول بیاید» و «فقط این نوع را بگیرد») در خودِ توصیف گفته شوند؟

ورود بعد از «بله»ی بنیان‌گذار به نام‌ها.

### 4 · The one changed old test in `db659b63c`: closed

بله، با همان ورودیِ پایین دربارهٔ `d43910188` بسته است.

## 2026-12-31 · The layout and header settings in karb-pages (`22c348271`): yes, batch 3

About: `22c348271`, head `5b17202f9` on `claude/row-pages` · for 5, 13, contract-file

پیامِ ۵ نامِ کامیت را نداشت؛ از جوابِ F (`aa71e9954`) این را برداشتم. اگر چیزِ دیگری منظور بود، بگویید. از خواندن است؛ چیزی اجرا نکرده‌ام.

- **جابه‌جاییِ خالص (M).** نامِ گروه، برچسب، schema، پیش‌فرض و خانه‌های ثبت در تاریخچه همان‌اند؛ `layout.rs` فقط خطِ `use` عوض کرده و `HeaderSettings` حرف‌به‌حرف همان است. server هر دو را با همان
  ترتیب ثبت می‌کند، پس ترتیبِ صفحهٔ تنظیمات هم عوض نمی‌شود. crate فقط `core::sdk` را می‌بیند.
- دایره ۱۸٬۰۲۸ به ۱۸٬۰۰۰، و این بار کد واقعاً از kernel بیرون رفته. ۷۳ خطِ تازه ردیفِ خودش را دارد.
- یکی بودنِ بایت‌ها گفتهٔ contract-file است؛ از کد هم چیزِ دیگری انتظار ندارم.

**برای 13، در پیوند با ردیفِ عمومی:** `SHARED_PROGRAMS` در دو شاخه دو فهرست است؛ جمعِ هر دو بماند، با `pages` و `public`. عددهای دایره و `LEAVES.md` از نو شمرده شوند.
با `train/2` (`55924c08f`) از قبل پیوند خورده است. اگر شاخه‌ای بعداً `karb_core::settings::layout` را صدا بزند کامپایل نمی‌شود؛ راهش فقط عوض کردنِ `use` به `karb_pages` است.

## 2026-12-31 · r1's join: yes, nothing lost. The limiter: a pure move. The views: closed. The browser lock: yes, older results still count. The two counts: yes

About: `22ec22747` · `dc3658613` · `200fa35e2` · `2250c2c14` · `33100f725` · `d43910188` in `db659b63c` · for 5, 13, r1, cell-spec, CI throughput, the steward

اجراشده: تست‌های صفِ `2250c2c14`، و `--check`ِ نماها روی `55924c08f`. بقیه از خواندن و مقایسهٔ فایل‌هاست.

### 1 · r1's join (`22ec22747`): yes, batch 3

- **هیچ خطی گم نشده (M).** هر خطی را که هر طرف بعد از `f34ba46ea` اضافه کرده، در نتیجه دنبال کردم: در ۱۹ فایلِ مشترک فقط چیزهایی نیستند که باید عوض می‌شدند (فهرستِ crateها،
  عددهای شمرده‌شده، سه توضیح). فایل‌هایی که یک طرف دست زده همان‌اند، جز آن‌ها که طرفِ دیگر پاک کرده و `rss.rs` که منطقهٔ زمانی را به شکلِ تازه می‌پرسد. از تست‌ها هم فقط
  همان دو که پیش‌تر جایگزین شده بودند نیستند.
- **`addresses.rs`:** ترتیب درست مانده: اول «چه کسی»، بعد بدنه. دادهٔ آدم `no-store`، فایل و متنِ ماژول `nosniff` و `sandbox`، متنِ نگه‌داشتنی برای آدم خطا (M).
- **`site_facts.rs`:** حقیقتِ خراب فقط کسی را نگه می‌دارد که می‌پرسدش. نتیجهٔ خوبش: کشور یا منطقهٔ زمانیِ خراب دیگر `robots.txt` و نقشهٔ سایت را از کار نمی‌اندازد.
- با `55924c08f` بی‌تداخل ادغام می‌شود.
- **هنوز مانده:** عددی که خواسته بودم: صفحهٔ خانه با `seo` خاموش و روشن، پیش و پس. پیش از ورود.

### 2 · The rate limiter in its own file (`dc3658613`): yes, a pure move

متنِ کد و تست‌ها حرف‌به‌حرف همان است و بقیهٔ `forms.rs` هم (M). فقط `use`ها عوض شده‌اند. در ورود با ردیفِ عمومی، تنها تداخلِ کد خطِ `use` در `addresses.rs` است؛ هر دو طرف بمانند.

### 3 · The views (`200fa35e2`): closed, yes

شرطم آمده و با راهی که `train/2` برای `views.json` انتخاب کرده می‌خواند. `--check` روی `55924c08f` پاک بود. برای 13: جابه‌جایی را با اسکریپت روی سرِ همان روز بسازد، نه با ادغام.

### 4 · The browser lock (`2250c2c14`): yes, can be switched on

- **`mac-check` عوض نشده.** در این diff فقط `check-share` و تستش هست؛ شناسهٔ `mac-check` (`0741d20b1`) با `dev` و `train/2` یکی است. پس فهرستِ تکه‌ها و مهرش همان است و
  **نتیجه‌های قبلی شمرده می‌شوند**.
- هر سه صاحبی که گفته بودم حالا دیده می‌شوند، هر کدام با تست. تست‌های صف را اجرا کردم: **۹۸ از ۹۸**.
- کوچک، شرط نیست: `mac-check --list` هم که چند ثانیه برای داوری اجرا می‌شود «صاحب» حساب می‌شود. اگر درست همان لحظه باشد، قفلِ بی‌صاحب می‌ماند، مثلِ امروز. اگر دیده شد، پرسش
  چند بار تکرار شود.

### 5 · The two counts of a day (`33100f725`): yes

همان شمارش، در یک SELECT روی جدول‌های خودِ ماژول، با دلیل و عدد (۴۳ به ۲۸ میلی‌ثانیه، گفتهٔ سازنده). شرط‌های «دادهٔ خراب» و «خانهٔ خالی» تست دارند (M).
**یک خط، خوب است همراهش بیاید:** شش وضعیتِ صفحهٔ روز حالا دو جا نوشته شده‌اند، `staff::SHOWN` و متنِ SQL. اگر یکی عوض شود، عددِ گزارش و صفحهٔ روز بی‌صدا از هم جدا می‌شوند. تستی که
بگوید هر نامِ `staff::SHOWN` در متن هست و نه بیشتر. برای 13: عددهای `debt_guard` و `boundary_ratchet` از نو؛ و `booking_facts.rs` هم با `train/2` تداخل دارد.

### 6 · A module's read in a screen document (`d43910188`): yes, batch 4

- برای نامِ ناشناخته فقط فهرست پرسیده می‌شود، هیچ‌وقت خودِ خواندن؛ نامِ بی‌نقطه هیچ چیز نمی‌پرسد. انتظارِ تستِ قدیمی درست عوض شده. حق و خاموش بودن را همان مسیر نگه می‌دارد (M).
- **برای بعد (J):** هر بار کشیدنِ صفحه یک بار کلِ `/v1/views` را می‌گیرد. وقتی چند صفحه از این راه رفتند، فهرست یک بار برای هر بار باز شدنِ داشبورد نگه داشته شود.
- ده تستِ `/charges/setup` رفتارِ امروز را پیش از جابه‌جایی ثبت می‌کنند؛ درست همان ترتیب که باید.
- **برای 13:** این شاخه راهِ دیگری برای `views.rs` دارد (کپی فقط خواندن‌های server). راهِ `train/2` بماند.

## 2026-12-31 · FD-108 and FD-114: the founder says both texts are right. The decisions page (`0b1f9f847`): yes

About: `0b1f9f847` on `claude/decisions-1` · for 5, 13, the steward

پرسیدم متنِ FD-108 و FD-114 در `0b1f9f847` همان حرفِ خودش است یا نه. بنیان‌گذار در پنجرهٔ G نوشت: «هر دو درست است».

- شرطِ من برای این صفحه برداشته شد: **بله**، می‌تواند وارد شود.
- این تأییدِ درستیِ همان متن است، نه چیزی بیشتر: FD-114 همان مرزها و همان پایان را دارد (دوشنبه ۴ ژانویهٔ ۲۰۲۷، ۰۳:۳۰ تهران).
- پیشنهادم می‌ماند: بعد از آن ساعت FD-114 «تمام‌شده» علامت بخورد.

## 2026-12-31 · TABLES.md: the test is right but no CI job runs it. channels yes. read-proposed-ids: not needed today. FD-100 to FD-130: clean, two rows wait for the founder's own word

About: `7480aa915` · `a522571a9` · `ecfee6aa8` · `0b1f9f847` · for 5, 13, worker 3, modular, the steward

### 1 · Every table has its line (`7480aa915`): yes with two repairs

اجرا کردم، با `--all-features` در یک کپیِ دورریختنی:

| چه را خراب کردم | تست |
|---|---|
| هیچ (همان کامیت) | سبز |
| جدولِ تازه در یک ماژول، بدونِ خط | **سرخ** |
| خطی حذف شد | **سرخ** |
| نامِ خط غلط شد | **سرخ** |
| `crm_crm_contact` شد «شخصی نیست، عمومی، هرگز پاک نمی‌شود» | سبز |
| خطی فقط با نام، بدونِ صاحب و بقیهٔ خانه‌ها | سبز |

1. **تعمیرِ لازم: هیچ‌جا اجرا نمی‌شود (M).** تست فقط با همهٔ ماژول‌ها ساخته می‌شود، و CI با `--all-features` فقط سه فایل را می‌زند (`ci.yml:353`، `mac-check:586`). در اجرای
   معمولی «0 tests» است؛ این را هم دیدم. `--test tables_listed` به هر دو خط اضافه شود.
2. **تعمیرِ لازم: خانهٔ خالی نگیرد.** هر خط پنج خانهٔ پر داشته باشد، «Personal» یکی از `yes`، `points`، `no` باشد و صاحب یکی از ماژول‌ها یا بخش‌های شناخته‌شده.
3. درستیِ خودِ جواب‌ها را تست نمی‌سنجد و صفحه هم می‌گوید داوری از روی نامِ ستون‌هاست. در ردیف‌های JSON این کافی نیست. سه خط که با تعریفِ خودِ صفحه نمی‌خوانند (M):

| جدول | صفحه | باید |
|---|---|---|
| `shop_shop_settings` | no | yes: شمارهٔ کارت و نامِ صاحبش (`order.rs`، `ShopSettings`) |
| `fleet_fleet_customer_site` | no | yes: دامنه و یادداشت دربارهٔ یک کسب‌وکار، و شناسهٔ آن |
| `notify_link_codes` | no | yes: کدِ اتصال، یعنی «access data» |

**برای قدمِ بعدی (J):** ستونِ «Personal» برای رکوردها از خودِ schema دربیاید، نه از داوری. تا آن روز روی این ستون هیچ قاعدهٔ خودکاری ساخته نشود.

### 2 · channels asks the crm by name (`a522571a9`): yes

از خواندن است؛ هر پنج کامیت.

- با مشتریانِ خاموش، در فهرست و در گفتگو شمارهٔ پوشیده می‌آید و نام با روشن شدن برمی‌گردد. دیگر به‌غلط نمی‌گوید «مخاطب حذف شده». هر دو طرف تست دارد (M).
- **حق عوض نشده:** `channels:read`. نام فقط به ماژولی می‌رسد که در manifest خودش بگوید می‌پرسد، و در `PERSONAL_FIELDS_GIVEN` با دلیل آمده.
- فرستادن و جواب دادن با مشتریانِ خاموش مثلِ قبل رد می‌شود و چیزی ذخیره نمی‌شود.
- یک فرقِ کوچک: خطای خواندنِ یک مخاطب قبلاً قورت داده می‌شد، حالا کلِ فهرست خطا می‌دهد. درست‌تر است؛ ردیفِ خراب را دیتابیس از اول نمی‌پذیرد.
- **برای 13:** فقط `debt_guard.rs` تداخل دارد (عددها از نو شمرده شوند). جملهٔ آمادهٔ یادداشتِ نسخه در پیامِ آخرین کامیت است.

### 3 · Read::proposed (`ecfee6aa8`): not in train/2, and not needed by today's only user

روی `train/2` نیست و از راهِ دیگری هم نیامده؛ بی‌تداخل ادغام می‌شود. ولی تنها مصرفش `leads.new_since` است، و خودِ `lead.followup.send` درخواست را با همان `id` که گرفته
می‌جوید. پس شناسهٔ با حروفِ بزرگ آن‌جا به درخواستی نمی‌رسد (~، از خواندن). نه عجله دارد و نه ضرر. **For F:** بماند برای وقتی که مصرفِ دوم آمد، یا همراهِ دستهٔ ۳. از دستهٔ ۲
بیرون باشد.

### 4 · FD-100 to FD-130 (`0b1f9f847`): clean; two rows need the founder's own word first — **given, see above**

- **چیزِ خصوصی ندارد (M):** نه نامِ مشتری، نه قیمت، نه شماره و نشانی، نه جزئیاتِ سرور. تنها نامِ سایت `karbaft.ir` است.
- **نقل‌ها:** هر نقلی که در «» آمده یا به بنیان‌گذار نسبت داده شده با منبع‌هایی که صفحه نام می‌برد مقایسه شد و کلمه‌به‌کلمه درست است، **جز این‌ها که متنشان را در هیچ
  منبعِ push‌شده‌ای پیدا نکردم**، چون به نوشتهٔ صفحه در پنجرهٔ steward گفته شده‌اند:

| ردیف | چه | چرا مهم است |
|---|---|---|
| FD-114 | اجازهٔ push تا دوشنبه ۴ ژانویه، ۰۳:۳۰ | **اجازه می‌دهد.** وقتی در `dev` باشد فایلِ خوانده‌شده است و نشست‌ها از آن اجازه می‌گیرند |
| FD-108 | جملهٔ اولِ بستنِ issueها | قاعدهٔ ماندگار است؛ جملهٔ دومش منبع دارد |

پیش از ورود، بنیان‌گذار همین دو ردیف را ببیند و خودش بگوید «همین است». بقیه بمانند. FD-114 بعد از ۴ ژانویه «تمام‌شده» علامت بخورد.

## 2026-12-31 · cell-spec's repair yes. The three replaced tests: none is weaker. The browser lock: safe on a machine of its own, one repair for a shared one

About: `2f9247572` · `6ca9b6ebb`, `dcd993b88`, `c991fd61e` · `f806ee08d` · for 13, cell-spec, 5, CI throughput

از خواندن است؛ هیچ‌کدام را اجرا نکرده‌ام.

### 1 · cell-spec's repair (`2f9247572`): yes, batch 2

- **هر خواندنِ اعلام‌شده پرسیده می‌شود (M).** `every_declared_read_asks_for_its_own_right` فهرست را از خودِ سایت می‌گیرد: بدونِ حق 403، با حقِ خودش باز. خواندنِ بعدی هم
  از روزِ اول در آن است.
- **چیزی شل نشده (M).** در `roles.rs` استثنا فقط برای همین یک مسیر است و فقط برای کسی که `crm_opportunity:read` دارد؛ بقیه باید 403 بگیرند. فقط تست عوض شده.
- تستِ پیشنهادیِ من دیگر لازم نیست؛ این کافی است.
- **هنوز یک چیز کم است:** تستِ سرخِ `views.rs` در این کامیت نیست. در اجرای من با دو نخ ۸ از ۸ سرخ بود، پس سبز شدنِ گاه‌به‌گاهش ملاک نیست:

```bash
git show f0a2818f8 -- crates/server/tests/views.rs | git apply --3way
```

### 2 · The three replaced tests (batch 1): none is weaker

| قدیمی | به‌جایش | رأی |
|---|---|---|
| `an_address_saying_what_is_not_built_stops_the_start` | `put_and_delete_are_asked_like_a_post` | قوی‌تر. قدیمی فقط می‌گفت «ساخته نشده»؛ حالا ساخته شده و مبدأ، ورود و بدنه سنجیده می‌شود |
| `an_unknown_country_or_a_broken_zone_row_is_an_error` | `a_broken_fact_fails_only_who_asks_for_it` | قوی‌تر. همان سه ردیفِ خراب، و دقیقاً می‌گوید کدام پرسش خطا می‌دهد و کدام نه. گرفتنِ درخواست کنارِ منطقهٔ زمانیِ خراب هم تستِ خودش را دارد |
| `module_settings_group_fails_build` | چهار تست در `core/tests/module.rs` | قوی‌تر. قدیمی کل را ممنوع می‌کرد تا «خاموش» رعایت شود؛ حالا خودِ خاموش بودن، نامِ نامربوط، نامِ تکراری و خواندنِ خراب سنجیده می‌شود |

**یک جای خالی، برای دستهٔ ۳:** کامیتِ `6ca9b6ebb` می‌گوید POSTِ بی‌بدنه «برای همه» هم شروع را نگه می‌دارد. کد این کار را می‌کند، ولی تست فقط DELETE را دارد. دو سطر در
`a_body_from_anyone_or_on_a_get_stops_the_start`:

```rust
(Asks::Post, Takes::Nothing, Who::Anyone, "for anyone"),
(Asks::Put, Takes::Json(8), Who::Anyone, "for anyone"),
```

### 3 · The browser lock (`f806ee08d`): yes where a machine runs one check; one repair before a shared one

خودِ شرط‌ها درست‌اند (M): dockerِ بی‌جواب یعنی دست نزن، `rmdir` چیزی جز پوشهٔ خالی را برنمی‌دارد، و تست‌ها هر حالت را دارند. ولی «هیچ playwrightی نیست» همیشه یعنی
«بی‌صاحب» **نیست**. سه صاحبِ زنده که playwright ندارند:

| صاحبِ قفل | چرا دیده نمی‌شود |
|---|---|
| `e2e-site-docker.sh`، راهِ سومِ `mac-check` (خطِ ۶۰۵) | اول `karb` را در containerِ `rust:…` می‌سازد؛ چند دقیقه، و هیچ‌جا نامِ playwright نیست |
| `tools/pixel-check/proof.sh` | `cargo build`، سرورها و Chrome؛ هیچ‌وقت playwright ندارد |
| خودِ `mac-check` بعد از تستِ داشبورد | قفل را تا آخرِ کار نگه می‌دارد، یعنی هنگامِ انتشارِ نتیجه هم. اگر در این فاصله قفل برداشته شود، پایانش **قفلِ نفرِ بعدی** را پاک می‌کند |

**بدترین نتیجه:** دو اجرای مرورگر با هم، یعنی کندی و سرخِ بی‌جا. سبزِ دروغ نمی‌سازد (J).

**تعمیر، همان راهی که `mac-check.lock` در همین فایل دارد:** صاحبِ قفل شمارهٔ خودش را می‌نویسد و `check-share` با `kill -0` می‌پرسد زنده است یا نه. چون بعضی صاحب‌ها فقط `rmdir`
می‌زنند، شماره کنارِ قفل نوشته شود (`e2e.lock.pid`)، نه داخلش. تا آن روز، کوتاه‌ترین راه:

```bash
! pgrep -f '[p]laywright|[e]2e-site-docker|[e]2e:site:docker|[p]ixel-check/proof' >/dev/null
```

و در `mac-check` قفلِ داشبورد بلافاصله بعد از تست آزاد شود، مثلِ `site_suite`، و از `locks` هم بیرون بیاید.

**روشن کردن بعد از دستهٔ ۲:** روی ماشینِ ابری که یک کار دارد، همین حالا بله. روی دستگاهی که کارِ دستی یا `mac-check` هم در آن می‌چرخد، بعد از همان یک خط.

## 2026-12-31 · Batch 2: cell-spec's repair is not pushed; a tried one is ready. The views move: yes

About: `/v1/reads/{name}` in `role_reads.rs` and `roles.rs` on `train/2` · `3ba35458d` · for 13 and cell-spec first, then 5, contract-file

اجرا کردم: `scripts/ci-test` در یک کپیِ دورریختنی، روی `3ba35458d` (یعنی `206476e48` با جابه‌جاییِ نماها).

### 1 · The two permission lists: the repair exists on another branch

روی `claude/dashboard-sales-numbers` هنوز چیزی نیست (`1762e8a69`). ولی `f0a2818f8` روی `claude/record-reads` همین دو فایل را درست کرده، و تستِ سرخِ `views.rs` را هم.

| | امروز | با سه فایلِ `f0a2818f8` و تستِ پایین |
|---|---|---|
| `roles` | ۴ سرخ | سبز |
| `role_reads` | ۲ سرخ | سبز |
| `views` و `views_frozen` | ۱ سرخ | سبز |

```bash
git show f0a2818f8 -- crates/server/tests/role_reads.rs crates/server/tests/roles.rs crates/server/tests/views.rs | git apply --3way
```

**آیا چیزی شل شده؟ نه (M).** خودِ مسیر از قبل حق را می‌پرسید؛ فقط فهرست‌ها آن را نمی‌شناختند. منشی عددهای فروش را می‌بیند، چون `crm_opportunity:read` دارد. پولِ
وصول‌شده هم در آن‌هاست، ولی فهرستِ پرداخت‌ها از قبل با همین حق باز بود (`payments.rs:245`)، پس چیزِ تازه‌ای نمی‌بیند. نویسنده، مسئولِ سفارش و کسی که حقی ندارد 403 می‌گیرند.

**آیا هر خواندنِ اعلام‌شده پرسیده می‌شود؟ در `f0a2818f8` نه:** دو نام با دست نوشته شده‌اند و خواندنِ سومِ یک ماژول بی‌صدا رد می‌شود. این تست هر خواندنِ
اعلام‌شده را با هر حق امتحان می‌کند: فقط حقِ خودش 200، بقیه 403. امتحانش کردم، سبز است. پیش از `the_named_permission_alone_opens_a_closed_read` بیاید:

```rust
/// Every read a module declares for the dashboard, not only those in [`ASKS`]:
/// a new one is asked here from its first day.
#[tokio::test]
async fn every_module_read_opens_to_its_own_permission_alone() {
    let site = Site::new().await;
    let declared: Vec<Value> = karb_core::view::reads_json()
        .into_iter()
        .filter(|r| r["route"] == "GET /v1/reads/{name}")
        .collect();
    assert!(declared.len() >= 2, "{declared:?}");
    let rights: Vec<&str> = declared
        .iter()
        .map(|r| r["permission"].as_str().unwrap())
        .collect();
    let holder = site.person("probe", &[]).await;
    for read in &declared {
        let (name, own) = (read["name"].as_str().unwrap(), &read["permission"]);
        for right in rights.iter().copied().chain(["nothing:read"]) {
            sqlx::query("UPDATE roles SET perms = ?1 WHERE name = 'probe'")
                .bind(serde_json::to_string(&[right]).unwrap())
                .execute(&site.state.pool)
                .await
                .unwrap();
            let (got, _) = site.read(&format!("/reads/{name}"), &holder).await;
            let want = if own == right {
                StatusCode::OK
            } else {
                StatusCode::FORBIDDEN
            };
            assert_eq!(got, want, "{name} with {right}");
        }
    }
}
```

**تعمیرِ قبلیِ من برای `views.json` را کنار بگذارید.** راهِ `f0a2818f8` بهتر است: کپی فقط خواندن‌های خودِ server را نگه می‌دارد. با آن کپی عوض نمی‌شود و
`views_frozen.rs` هم سرخ نمی‌شود؛ بندِ ۱ِ من دربارهٔ آن تست هم بسته است.

کوچک: دو برچسبِ فروش انگلیسی دارند ولی پرتغالی نه. هیچ تستی سرخ نمی‌شود؛ `f0a2818f8` آن را هم دارد.

### 2 · The views move (`3ba35458d`): yes

- **اسکریپت همان کامیت را می‌سازد:** روی پدرش اجرا کردم و با `3ba35458d` هیچ فرقی نداشت.
- **فایلی که جابه‌جایی نیست، `server/src/module_reads.rs`:** کلمه‌به‌کلمه همان تابع و همان ثابت است (M). جایش هم درست است: کارش پرسیدن از ماژول‌های سایتِ روشن است، و
  این‌طور `karb-views` فقط `core::view` را می‌بیند.
- ردیفِ خودش در `LEAVES.md` با سقف، نه «Stays»: قبول؛ هنوز ۷ درِ بسته دارد و باید دیده شود.
- `views_frozen`، `answers` و `screens` سبزند. `views` فقط همان یک سرخِ `train/2` را داشت که با بندِ ۱ می‌رود.
- **برای 13:** در پیوند با ردیفِ عمومی، `views` در `OTHER_CRATES` بیاید؛ `core::view` بیرون از `core::sdk` است.

### 3 · The rest

`cdb43055f` و `f0a25138d`: هر دو بله، در ورودیِ پایین. پیوندِ r1 هنوز نیست.

## 2026-12-31 · crm-booking-4 closed. karb-brand yes. Two joins not there yet; what I found in them beforehand

About: `cdb43055f` · `f0a25138d` and `1f9089898` · `f21dc7f0b` · `6dd5478c2` · for 5, 13, r1, contract-file

از خواندن است؛ هیچ تستی اجرا نکرده‌ام.

### 1 · crm-booking-4 at `cdb43055f`: closed, yes

بعد از رأیِ قبلی فقط همان دو خط آمده و یک import بی‌مصرف رفته (M). اگر علامتِ پیام یا شمارندهٔ کدِ غلط ننشیند، کلِ کار برمی‌گردد. عددِ m2 را نقل می‌کنم، ندیده‌ام.

### 2 · karb-brand (`f0a25138d`): yes, moves only

- فرقِ فایل با قبل سه چیز است (M): به‌جای `Config` پوشهٔ داده و «خارجی یا نه» را می‌گیرد؛ `install` عمومی شده؛ `install_for` در server مانده. قاعده همان است: پوشهٔ
  خرابِ برند شروع را نگه می‌دارد و هیچ‌وقت به نامِ دیگری نمی‌افتد. هیچ نامی از kernel ندارد. فایل‌های golden دست نخورده‌اند.
- **برای 13، کدام سر:** اگر ظاهرِ خاکستری اول وارد شود، `1f9089898` (`claude/brand-library-after-look`)؛ `PAGE` آن‌جا `pub` است. هر سه رنگِ کِرِمی که گفته بودم هم در
  ظاهر درست شده (`3bf513e72`): `app.html`، manifest و `admin.rs`. آن بند بسته است.
- **در پیوند:** `"brand"` به `SHARED_PROGRAMS` اضافه شود (نامی از kernel ندارد، پس جایش همان‌جاست)، وگرنه تستِ crateهای تازه سرخ می‌شود. عبارتِ «not counted as gone» از
  ردیفش برداشته شود.
- **بعد از Packs:** `karb-packs` خودش `brand.toml` را خط‌به‌خط می‌خواند، چون آن روز این کتابخانه نبود. حالا `karb_brand` را صدا بزند تا یک خواننده بماند. شرط نیست.

### 3 · r1: not joined yet; its fourth commit `f21dc7f0b` read ahead: yes

پیوند با دستهٔ ۲ هنوز نیست، پس `addresses.rs` و `site_facts.rs` می‌مانند. کامیتِ تازه را خواندم:

- `head.rs` بایت‌به‌بایت جابه‌جا شده. تنظیماتِ خالی از دست نمی‌روند: هر خانه‌ای که `seo.head` قول داده همیشه در پاسخ هست (M). اگر خواندن شکست بخورد، صفحه مثلِ قبل
  بی‌تغییر می‌رود.
- **تلفن و نشانی در `PERSONAL_FIELDS_GIVEN`: قبول.** مالِ کسب‌وکار است، صاحبش برای نمایشِ عمومی نوشته و همین حالا در هر صفحه هست. فقط به `public` می‌رسد.
- **هزینهٔ هر صفحه:** با `seo` خاموش، پیش از این یک نگاه به حافظه بود؛ حالا برای هر صفحهٔ HTML یک خواندن از دیتابیس باز می‌شود. با `seo` روشن، `site()` هم اضافه
  شده. کوچک است (~)، ولی در هر بازدید تکرار می‌شود: پیش از ورود یک عدد لازم است، صفحهٔ خانه با `seo` خاموش و روشن، قبل و بعد.

### 4 · contract-file's views (`6dd5478c2`): right on dev, not yet on train/2. Two things break there

جابه‌جایی روی `dev` پاک است: ۱۸ فایل بی‌تغییر، و در کد فقط دو مسیر در متنِ خطا عوض شده (M). ولی `train/2` از آن پایه جلوتر است:

1. **`views_frozen.rs` با تعمیرِ من برای `train/2` نمی‌سازد.** بعد از آن تعمیر، کپیِ داشبورد دو خواندنِ فروش را هم دارد. این تست سایتی روشن نمی‌کند، پس آن دو را
   نمی‌بیند و سرخ می‌شود. تعمیر: `views` را کامل بسنجد، و از `reads`ِ کپی آن‌هایی را کنار بگذارد که `route`شان `GET /v1/reads/{name}` است؛ آن‌ها مالِ ماژول‌اند و
   `views.rs` می‌سنجدشان.
2. **روی `train/2` فایلِ `views.rs` دو چیزِ تازه دارد:** `install_module_reads`، که `ModuleRegistry` می‌خواهد، و `MODULE_READ`، که `pub(crate)` است و `api/views.rs` از
   server صدایش می‌زند. اگر همه با هم بروند، کامپایل نمی‌شود و crate هم دیگر فقط `core::view` را نمی‌بیند. **هر دو در server بمانند** (J): کارشان دربارهٔ سایتِ روشن
   است، نه توصیفِ نما.

کپیِ داشبورد روی `train/2` (`38581dc10`) هنوز تازه نشده؛ همان تستِ سرخِ ورودیِ پایین سرِ جایش است.

## 2026-12-31 · train/2: the two names are right, but the same file is RED as CI runs it. move-only (#1457): yes as a tool

About: `206476e48` on `train/2` · `7320f99d6` on `claude/lane-f-move-only` · for 13 first, then 5, cell-spec and steward worker 2

این بار اجرا کردم: تستِ `views` روی `206476e48` در یک کپیِ دورریختنی، و مجموعهٔ تستِ `move-only`.

### 1 · The two names: yes

`crm.sales_activity` و `crm.sales_numbers` همان نام‌هایی‌اند که ماژول ثبت می‌کند (`crm/src/sales_numbers.rs:370` و `:405`). جایشان به ترتیبِ الفبا درست است،
فهرست هنوز دقیق است و چیزی شل نشده. `crm` در هر ساختی هست، پس فهرست در هیچ ساختی کم نمی‌آید.

### 2 · STOP for 13: another test in that file is red in CI

`the_dashboard_copy_of_the_views_is_current` (`server/tests/views.rs:348`) سرخ می‌شود:

| اجرا روی `206476e48` | سرخ |
|---|---|
| `scripts/ci-test -p karb-server --test views`، همان که CI می‌زند | بله |
| با ۱ نخ | ۸ از ۸ |
| با ۲ نخ (عددِ `ci-test`) | ۸ از ۸ |
| با ۴ نخ (`cargo test` روی این دستگاه) | ۰ از ۸ |

**چرا:** فهرستِ خواندن‌ها برای کلِ برنامهٔ تست یکی است. از `147a9f0f8` هر سایتی که روشن شود دو خواندنِ فروش را هم ثبت می‌کند، ولی
`web/dashboard/e2e/fixtures/views.json` آن‌ها را ندارد. با چهار نخ این تست پیش از روشن شدنِ اولین سایت تمام می‌شود و سبز به نظر می‌رسد. پس سبزِ
`cargo test --test views` این را نشان نمی‌دهد.

**تعمیر، امتحان‌شده:** تست اول یک سایت روشن کند، بعد کپی تازه شود:

```rust
#[tokio::test]
async fn the_dashboard_copy_of_the_views_is_current() {
    // A started site: the modules' own reads are listed too.
    let _t = setup().await;
```

```bash
UPDATE_FIXTURES=1 cargo test -p karb-server --test views
```

کپی ۴۷ خط بیشتر می‌شود، فقط همین دو خواندن. بعد از آن با ۱، ۲ و ۴ نخ هر کدام پنج بار سبز. ده فایلِ تستِ داشبورد که این کپی را می‌خوانند هم سبزند (۱۶۲ تست).
تست‌های مرورگر را اجرا نکردم.

### 3 · `move-only` at `7320f99d6`: yes as a tool, still not a gate

- هر دو سوراخ بسته است (M): ورود به هسته همیشه NOT است، با پوشه یا با `#[path]`؛ و کم شدنِ یک نشتی فقط وقتی حساب است که در کلِ برنامه هم کم شده باشد.
- مجموعهٔ خودش روی درختِ `206476e48`: **۱۰۶ از ۱۰۶**.
- سه جابه‌جاییِ واقعیِ امروز را هم دادم: واژه‌ها NOT با ۱۲۳ دلیل، گامِ اولِ Packs با ۴۰، گام‌های ۲ تا ۵ با ۶۸۷ (دو دلیلِ هر کدام از روشِ آزمایشِ من است). هیچ
  جابه‌جاییِ واقعی هنوز MOVE ONLY نگرفته، پس جای نشستِ دوم را نمی‌گیرد.
- **بعد از ردیفِ عمومی:** `counted_place` فقط `core`، `server` و `modules` را می‌شناسد. نگهبان‌های r1 `crates/public` و دو crateِ دیگر را هم می‌بینند؛ این فهرست هم از
  `SHARED_PROGRAMS` بیاید. تا آن روز فقط سخت‌گیرتر است، نه شل‌تر.

### 4 · r1's join

`claude/row-public` هنوز با دستهٔ ۲ پیوند نخورده (`f21dc7f0b`). `addresses.rs` و `site_facts.rs` را بعد از آن می‌خوانم.

## 2026-12-31 · Packs whole: yes once k1's own tests are in. The public row: yes, but r1 joins it with batch 2. crm-booking-4: yes

About: `626ba5e57` · `16918c5e4` · `45494a72a` · for 5, 13, k1, r1; two lines for F

از خواندن است؛ هیچ تستی اجرا نکرده‌ام.

### 1 · Packs (`626ba5e57`): yes, after the result k1 is waiting for

k1 نوشته ۲۸ فایلِ تستِ server هنوز در حالِ اجراست و نتیجه در کامیتِ بعدی می‌آید؛ آن کامیت هنوز نیست. ورود بعد از سبز شدنِ آن‌ها.

**جز جا و `pub` چه عوض شده (M، کلِ diff را خوانده‌ام):**

| | سنجش |
|---|---|
| `&AppState` شده `&Site`، از راهِ `Host` | همان pool، همان فرمان‌ها، همان ساعت؛ رفتار یکی |
| نامِ برند برای `{brand}` | تنها منطقِ تازه. نامِ خودمان، نامِ شریک و سایتِ بی‌برند همان نتیجه را می‌دهند؛ `brand_cli.rs` دو حالتِ آخر را با `pack apply` می‌سنجد |
| خواندنِ کدِ زبان | هر دو همان املای kernel |
| فرمانِ recipe در `main.rs` | متن همان |

- **`karb pack apply` روی server: همان.** فرمان، پرچم‌ها، متنِ چاپ و نشانِ نمونه عوض نشده‌اند؛ بسته‌ها هنوز داخلِ برنامه‌اند و Dockerfile هر سه پوشهٔ لازم را دارد.
- **ابزارِ مقایسه دو چیز را نمی‌بیند:** `--recipe` همراهِ `--demo` یا `--public-sample`، و سایتی با برندِ خودش. اولی متنش همان است، دومی تست دارد. اضافه کردنشان خوب است، شرط نیست.
- **نگهبان‌ها:** `debt_guard` (پیوند به ماژول) و `boundary_ratchet` (L1، L4، L5) `crates/packs` را می‌بینند. `leaves_map` **نمی‌بیند**: ۵٬۷۴۱ شده ۲۵۸، ولی ۵٬۶۰۹ خطِ
  `crates/packs` در هیچ ردیفی نیست. طبقِ قاعده: `"packs"` در `CRATES` و ردیفِ خودش. از ۳۵ در هم ۲۵ تا از شمارش رفته، نه از کد؛ F گفته ابزار حق دارد kernel را ببیند.
- **`PhoneSettings` در packs: فعلاً درست است (J)**، با یک شرط: سمتِ عمومی هیچ‌وقت به `karb-packs` وابسته نشود. وقتی صفحه‌ساز بیرون می‌آید، اول این شکل برود.

**For 13, the join with batch 2:**

1. خطِ «این سایت نمونه است» در هر دو هست: `karb-words` و `packs/src/sample_site.rs:20-23`. اگر هر دو بمانند کامپایل می‌شود و **دو نسخه** از یک متن می‌ماند. نسخهٔ packs حذف شود.
2. با ردیفِ عمومی، تستِ `a_new_crate_is_held_from_its_first_day` برای `packs`، `words` و `countries` سرخ می‌شود. `packs` و `words` در `SHARED_PROGRAMS` نمی‌روند، چون هر
   دو نام‌هایی بیرون از `core::sdk` دارند؛ جایشان فعلاً `OTHER_CRATES` است.

### 2 · The public row (`16918c5e4`): yes on its own base

- **شرطِ من برآورده شد (M):** `held_dirs` در `debt_guard` و `boundary_ratchet`، و f22 و مرزِ sdk، `crates/public` را مثلِ ماژول می‌بینند. crateِ بی‌جا هم سرخ است.
- **همان بایت:** تستِ بایت (`37df12829`) پیش از جابه‌جایی نوشته شده و از آن به بعد دست نخورده. منطقهٔ زمانی همان است، چون server آن را هنگامِ شروع از config در
  دیتابیس می‌نویسد. زبانِ آماده، ماژولِ خاموش یا قفل، و صفحهٔ پنهان همان قاعده را دارند.
- **دو فرقِ کوچک:** فاصلهٔ اول و آخرِ نامِ سایت در عنوانِ RSS حذف می‌شود؛ و اگر تنظیمِ نام خواندنی نباشد، به‌جای خطای ۵۰۰ «سایت من» می‌آید. هر دو بی‌ضرر (J).
- **عدد:** Search engines ۳۹۷ به ۸۰، ولی دو query به kernel رفته‌اند، نه بیرون: دایره ۱۸٬۰۵۰ به ۱۸٬۱۹۴. این برشِ خودِ F است و در کامیت گفته شده.
- **For F:** `site.addresses`، `site.posts` و `kernel.sitemap` نام‌های تازه‌اند؛ رأیش را در فایلش روی این سر پیدا نکردم.

**پیوند با دستهٔ ۲ را r1 انجام دهد، نه 13.** ده فایل تداخل دارند. مهم‌ها `server/src/addresses.rs` (دستهٔ ۲ شکلِ `serve` را برای POST عوض کرده) و `core/src/site_facts.rs`.
همان‌جا «دادهٔ آدم را کسی نگه ندارد» و `nosniff` هم هست. بعد از پیوند `public_same_bytes` و `addresses` دوباره، و من آن دو فایل را یک بارِ دیگر می‌خوانم.

### 3 · crm-booking-4 (`45494a72a`): yes

این شاخه بیشتر از سه چیزِ نام‌برده دارد؛ همه را خواندم، وگرنه «بله» نخوانده‌ها را هم راه می‌داد.

- **نه نوشتنِ نوبت:** کدِ پیامکی جدولِ اعلام‌شده است و با نوبتش می‌رود؛ kernel آن را در هر دو راهِ حذف برمی‌دارد (M). شکلِ جدول از v0.18.35 همان است.
- **کارِ ساعتی:** اول می‌خواند، بعد نوشتن را باز می‌کند و **هر نوبت را دوباره می‌سنجد**. لغو یا تأییدِ وسطِ کار، و دو اجرای هم‌زمان، تست دارند. صفِ نوشتن هم کمتر بسته
  می‌ماند. رویدادِ `booking_jobs.synced` حالا برای هر صد نوبت است، نه یکی برای کل؛ فقط وقتی کاری جا افتاده باشد، پس سیلی نیست.
- **تست‌های `closed`:** ردیفِ خراب همیشه خطاست، نه «آزاد»؛ «نه»ی همان لحظه هم حساب می‌شود. همان دامی که می‌خواستم بسته باشد.
- **نگهبان:** هر سه کم‌بودِ من (`IN table`، توضیح در SQL، `sqlx as`) بسته شد، هر کدام با نمونهٔ سرخ.
- **بقیه** (تماسِ اول، خبر به مشتری‌ها، پینِ پیش‌نویس، لینکِ نمونه، ادعای پرداخت): همان رفتار.

**دو خط، مثلِ یادآوری که درستش کردید؛ شرطِ ورود نیست:** عددِ برگشتی در `notice.rs` (`Feed`، بعد از صف کردنِ پیام: اگر علامت نخورد، همان آدم دوباره پیام می‌گیرد) و در
`confirm.rs` (شمارندهٔ کدِ غلط). امروز هیچ‌کدام رخ نمی‌دهد، چون ردیف در همان تراکنش خوانده شده.

**For 13:** با دستهٔ ۲ در `crm/src/history.rs` تداخل دارد (فقط خطِ import؛ هر دو طرف بمانند)، و در عددهای `debt_guard` و `LEAVES.md` که باید از نو شمرده شوند.

## 2026-12-31 · booking-closed-2 yes, Packs step 1 yes, the first two writes yes: they add no event. The form for the next ninety

About: `a8ce7b827` · `caec048af` · `a7b9cf345` and `465510cfa` · for 5 and 13

از خواندن است؛ هیچ تستی اجرا نکرده‌ام.

### 1 · booking-closed-2 (`a8ce7b827`): yes, batch 2

- گرفتنِ نوبت (`hold`، `confirm`) از قبل بسته بود. تنها تغییرِ کد صفحهٔ کد است (`booking.rs:1101`) (M). «انجام شد» و بلیت دست نخورده‌اند و تست پیش و پس را برابر
  می‌گیرد.
- لغو از قبل با خاموش بودن بسته بود (`booking.rs:1361`)؛ تصمیمِ ۵ است که همین بماند. یعنی آدم نوبتش را می‌بیند ولی از پیوند نمی‌تواند لغو کند.
- **For 13:** `docs/releases/v0.18.56.md` با `train/1` و `21f1b484f` تداخل دارد (هر دو فایل را ساخته‌اند). یادداشتِ قطار بماند و فقط خطِ نوبت‌دهی اضافه شود.
- بعداً، اختیاری (J): کسی که نوبتش **ثبت شده** و نشانیِ `/code/` را دوباره باز کند هم «بسته» می‌بیند؛ پیش از این به «انجام شد» می‌رفت. اگر شرط فقط در شاخهٔ
  `held` باشد، این هم درست می‌ماند.

### 2 · Packs step 1 (`caec048af`): yes, moves only

- هر دو فایل بایت‌به‌بایت همان‌اند (شناسهٔ git یکی است). فقط `serde_json` می‌خواهند و به server برنمی‌گردند؛ server نام‌ها را با `pub use` پس می‌دهد (M).
- مقایسهٔ دو برنامه (۶۳ کار، یکسان) گفتهٔ k1 است. ابزارش را خواندم: خروجی، کلِ دیتابیس و فایل‌ها را می‌سنجد؛ برای گام‌های ۲ تا ۵ لازم است.
- **For 13:** با `21f1b484f` در `Cargo.toml`، `server/src/lib.rs` و `LEAVES.md` تداخل دارد؛ هر دو طرف بمانند. طبق قاعدهٔ کتابخانه‌ها، `"packs"` هم در `CRATES` بیاید، با
  ردیفِ خودش (۲۸۸ خط)، تا ۵٬۷۴۱ به ۵٬۴۵۹ جفت گزارش شود.

### 3 · The two writes (`a7b9cf345`, `465510cfa`): yes, and there is no event more

**رویدادِ تازه‌ای نیست (M).** `set_rows` و `add_row` رویداد نمی‌نویسند (`module_db.rs`: «Not an event»). رویدادِ هر دو کار از قبل بود و همان یکی مانده:

| کار | رویداد، پیش و پس | چند بار |
|---|---|---|
| یادآوریِ پیشنهاد | ساختنِ یادداشتِ معامله (`activity`) | یک بار برای هر پیشنهاد، با دستِ آدم |
| هشدارِ کم‌جایی | `slot_alert.sent` | حداکثر یک بار در روز |

پس سیلی هم نیست. ردیف و لحظه همان است: `to_db(now)` و همان کلید. پیامک و علامتش در یک تراکنش‌اند؛ اگر علامت نخورد، پیام هم نمی‌رود. شکلِ هر دو جدول
از v0.18.35 همان است، پس سایتِ قدیمی هنگامِ روشن شدن رد نمی‌شود.

**The form for the next ninety:**

1. رویدادِ تازه نه. اگر `commit` رویداد خواست، یعنی کار از قبل هم باید داشته باشد؛ بایست و بپرس.
2. **عددِ برگشتی خوانده شود.** `465510cfa` این کار را می‌کند (`false` خطاست). `a7b9cf345` عددِ `set_rows` را دور می‌اندازد. این‌جا بی‌خطر است، چون ردیف در همان تراکنش
   خوانده شده؛ ولی به‌عنوان الگو کپی نشود. هر جا یک ردیف انتظار می‌رود: `if … != 1 { return Err(…) }`. یک خط است و خوب است همین‌جا هم بیاید.
3. جایی که صفر ردیف عادی است، در یک جمله گفته شود چرا.
4. جمله‌ای در commit که شکلِ جدول از v0.18.35 عوض نشده، یا از کِی؛ اعلامِ ناجور سایت را هنگامِ روشن شدن نگه می‌دارد.
5. تستی که روی کدِ قبلی هم سبز است، و ردیفِ همسایه را هم نگاه می‌کند (مثلِ تستِ `a7b9cf345`).
6. `kept_for_ever` فقط با دلیلِ راست؛ اگر ردیف با یک record می‌رود، `goes_with`.

## 2026-12-31 · Batch 2: my four are yes. The rule for libraries. Batch 3: the grey look yes with a small repair, widths: my yes gets a repair

About: `21f1b484f` (batch 2) · `c2253e8b4` · `17a03809f` · `5bea9a388` · `df1dda6cd` · for 5 and 13; one line for F

از خواندن و مقایسهٔ فایل‌هاست؛ هیچ تستی اجرا نکرده‌ام.

### 1 · Batch 2

- **E, engine alerts (`e3806ee79`): yes**, همان رأیِ قبلی. کدِ موتور در `21f1b484f` همان است؛ بعد از آن فقط `Cargo.toml` و دو تست عوض شده‌اند (M).
- **Words (`c2253e8b4`): yes, moves only** (M). هر ۷۳۲ متنِ داخلِ گیومه در چهار فایل، پیش و پس یکی است، پرتغالی هم. فرقِ سه فایل فقط مسیر و `pub` است.
  دو تستی که متنِ جدول را می‌خوانند، مسیرِ تازه را می‌خوانند. یک کم‌بود: `leaves_map` این کتابخانه را نمی‌بیند (بخش ۲).
- **crm-booking-3 (`17a03809f`): yes** (M). فقط ادغامِ `dev` است؛ ادغامِ خودکارِ git دقیقاً همین درخت را می‌دهد، پس چیزی با دست اضافه نشده.
- **For 13:** `5a2542cb4` در تاریخچهٔ این دسته هست و revert شده. نسخهٔ باریک‌ترِ booking-closed اگر روی همان شاخه ساخته شود، ادغامش تکه‌های revertشده را
  **بی‌صدا برنمی‌گرداند**. از `dev` تازه شروع شود، یا اول revertِ revert.

### 2 · The rule: 5's view, the same for all

ردیف پایین می‌آید، و خط‌ها در ردیفِ کتابخانه دیده می‌شوند. «not counted as gone» گمراه می‌کند: از ردیف رفته، از چیزی که حمل می‌کنیم نه.
جمله برای `LEAVES.md`، زیرِ تعریفِ خط و در و صدا:

> A file that moves into a library has left its row, but not what we carry: its lines stand in a "Stays: …, library" row that says whether the library is under the kernel or only under the server, and a fall is reported together with that row.

سه کار، در یک کامیت:

1. `leaves_map.rs:31`: `"words"` به `CRATES` اضافه شود، با ردیفِ خودش (۸۱۷ خط، فقط زیرِ server). امروز این خط‌ها در هیچ ردیفی نیستند.
2. از ردیفِ theme و markdown عبارتِ «and is not counted as gone» برداشته شود. جملهٔ «Page builder … finished only when the kernel no longer calls `karb-theme`» بماند.
3. گزارشِ عددها جفت باشد: Languages ۲٬۳۶۹ به ۱٬۵۶۰، و ۸۱۷ در `karb-words`.

**For F:** `karb-words` یک درِ بسته دارد: `karb_core::wording::text` (سه جا). `Lang` و `portuguese` در `core::sdk` هستند. چون ردیف‌های «Stays» در نمی‌شمارند، این در
از شمارش بیرون افتاده. آیا باز شود؟

این‌ها جلوی دستهٔ ۲ را نمی‌گیرند.

### 3 · Batch 3: the grey look (`5bea9a388`): yes with one repair

- **رفتار (M):** حق‌ها عوض نشده؛ منو از همان فهرستِ فیلترشده ساخته می‌شود و ردیفِ هر بخش به اولین صفحه‌ای می‌رود که آدم اجازه‌اش را دارد. عددِ «منتظر» بخشِ بسته هم
  روی ردیفش می‌آید. با `21f1b484f` و با `df1dda6cd` بی‌تداخل ادغام می‌شود.
- **خوانایی (حساب از رنگ‌ها):** کمترین نسبتی که دیدم ۴٫۷۲ برای نوشتهٔ کم‌رنگ روی ردیفِ انتخاب‌شده (حداقل ۴٫۵) و ۳٫۱۰ برای خطِ دورِ ورودی‌ها (حداقل ۳).
- **تعمیر، پیش از عکس‌های مرجع:** رنگِ کِرِم هنوز در سه جا مانده: `web/dashboard/src/app.html:9-10`، `static/manifest.webmanifest:12`، `server/src/admin.rs:205`. README
  فقط سومی را می‌گوید. نتیجه روی گوشی: نوارِ بالای مرورگر و صفحهٔ باز شدن کِرِم، خودِ داشبورد خاکستری.
- **گامِ ۷۰۰ پیکسلی (`89c692a23`): قبول.** شرط‌ها همان‌اند؛ فقط پنجره کوتاه می‌شود تا آخرین خانه باز زیرِ نوار برود.
- **تست:** `layout.test.ts` دیگر تعدادِ همهٔ پیوندها (۱۸ و ۱۵) را نمی‌شمارد. `menu.test.ts` فهرست را جدا نگه می‌دارد، پس کافی است (J).
- **برای گفتن به بنیان‌گذار:** راهنمای هر صفحه بعد از «فهمیدم» دیگر از همان صفحه باز نمی‌شود؛ درس‌ها زیر «راهنما» می‌مانند.
- پذیرشِ عکس‌ها را از ۵ و README نقل می‌کنم؛ خودم ندیده‌ام.

### 4 · Batch 3: widths (`df1dda6cd`): yes with a repair; I missed this before

فاصلهٔ «خیلی زیاد» از «زیاد» بزرگ‌تر نیست (M). `l` = `gap-section` و `xl` = دو برابرِ `gap-stack`:

| | `l`، زیاد | `xl`، خیلی زیاد |
|---|---|---|
| امروز | 2.5rem | **2rem، کمتر** |
| با ظاهرِ خاکستری | 1.5rem | **1.5rem، برابر** |

تنها مصرفش `bazdid-devices.json:36` است. **پیشنهاد:** اول ظاهر، بعد پهناها بدونِ `xl`، و آن صفحه `l` بگیرد؛ با ظاهرِ تازه همان اندازه است. پیش از ورود ارزان است؛ بعد
از آن، نامِ غلط در سندهای ذخیره‌شده می‌ماند. چهار پهنا (`min`) درست‌اند. `Offer.only` هنوز منتظرِ F است.

## 2026-12-31 · The row Tasks at `6fb669d93`: yes. The withdrawn booking change is out of train/1

About: `6fb669d93` after `ecb2a75e7`; `train/1` (#1560) at `8021d2b61` · for 5, 13 and 1

از خواندن است؛ چیزی اجرا نکرده‌ام.

### 1 · `6fb669d93`: yes

- **خطای تنظیمات (M):** رفتار همان است. مقدارِ خراب از قبل هم کار را شکست می‌داد و «خاموش» حساب نمی‌شد؛ حالا نامِ گروه در خطاست. تست هر دو حالت را
  دارد، JSON نبودن و شکلِ غلط، و این‌که کاری ساخته نمی‌شود.
- **برای بعد:** متنِ خطا می‌تواند مقدارِ ذخیره‌شده را نشان دهد. این‌جا فقط دو بله/خیر است و بی‌ضرر؛ برای گروهی که متنِ آدم‌ها دارد، همین شکل کپی نشود.
- **تعمیرِ B (M):** بی‌تغییر آمده و در `work` چیزی را عوض نمی‌کند.
- «تنظیماتِ ماژولِ خاموش 404 است و دست‌نخورده برمی‌گردد»: قبول.

### 2 · Booking switched off is out of train/1 (M)

`8021d2b61` آن را برگردانده: `booking.rs` و تستش با B یکی‌اند و خطش در یادداشت نسخه نیست. ردیف کارها در همان سر هست. نتیجه‌های `3ca77c12b` به این درخت
نمی‌رسد؛ اجرای کامل روی `8021d2b61` باشد.

رأیِ قبلیِ من به `5a2542cb4` «بله» بود و اثرش بر صاحبِ نوبت را فقط به‌عنوان نکته گفته بودم. باید شرط می‌کردم. نسخهٔ باریک‌تر را که آمد می‌خوانم: صفحهٔ بلیت
و «انجام شد» برای نوبتی که هست باز بماند، و گرفتنِ نوبتِ تازه بسته.

### 3 · The rest of the list

هشدارهای E، پهناها و کامیت‌های آخرِ crm-booking-3 در ورودیِ پایین جواب دارند: هر سه بله؛ `Offer.only` در پهناها منتظرِ F است.

## 2026-12-31 · Four for the batches: booking-closed yes, the engine's alerts yes, widths and visits yes, crm-booking-3 stays yes

About: `5a2542cb4`, `e3806ee79` inside `74ca87ed0`, `df1dda6cd`, `aaa6d9914` · for 5, 13 and F

همه از خواندن است؛ چیزی اجرا نکرده‌ام.

### a · booking-closed (`5a2542cb4`): yes — **withdrawn by 5, see above**

- شرط در `booking_block` است و هر پنج صفحهٔ `/b/…` از آن می‌گذرند: hold، code، confirm، done و ticket؛ با پیشوندِ زبان هم. صفحه‌های لغو از قبل همین را
  می‌گفتند (M). تست خاموش و دوباره روشن می‌کند و جوابِ قبلی برمی‌گردد.
- **یک چیز که بنیان‌گذار بداند (M):** «خاموش» یعنی اشتراکِ تمام‌شده هم. آن وقت مشتری‌ای که نوبت دارد پیوندِ نوبتِ خودش را هم «بسته» می‌بیند. خودِ نوبت
  می‌ماند. ایرادِ کد نیست.

### b · The engine's alerts (`e3806ee79`): yes, the same alerts to the same people at the same moments

خط‌به‌خط مقایسه کردم (M):

- متن‌ها، گیرنده‌ها، «یک بار در ۲۴ ساعت»، و «بدونِ کانال چیزی ثبت نمی‌شود» همان است. صداکننده فقط یک `use` عوض کرده، پس لحظه‌ها هم همان‌اند.
- پرسشِ «دیروز فرستاده شد؟» به `store/alerts.rs` رفته، ولی هنوز **داخلِ همان write** است؛ دو هشدارِ هم‌زمان دو پیام نمی‌شود.
- هر هفت تست با همان انتظارها آمده و نام دو رویداد حالا در تست نوشته شده: قوی‌تر از قبل. در `74ca87ed0` هر سه فایل همان‌اند.
- در log نامِ جا از `karb_server` به `karb_engine` می‌رود؛ با `RUST_LOG=info` چیزی گم نمی‌شود.

### c · Widths and visits (`df1dda6cd`): yes for the dashboard and the server; the kernel's part is F's — **now with a repair (`xl`), see above**

- **صفحه‌ای نمی‌بینم که بی‌جا عوض شود (M).** `card` و `wide` و سه فاصلهٔ قبلی دست نخورده‌اند. صفحهٔ دستگاه‌ها همان ۲۶rem و همان دو برابرِ فاصله را دارد، فقط
  حالا نام دارند. عنوان، متنِ خالی، یادداشت و دکمهٔ «دوباره» در هر سه صفحه همان است. «۳۸۴ جفت بدون فرق» را فقط اجرا نشان می‌دهد.
- **دکمهٔ حذف** از فهرست و فرمی که از سند کشیده شود برداشته شده. امروز تنها سندی که چنین فهرستی دارد `daftar-table` است و کلیدش خاموش است؛ پس کسی دکمه‌ای
  از دست نمی‌دهد.
- **حقِ دو خواندن** (`overview`، `live`) از «signed in» به `analytics:read` رفته. آدرس‌ها از قبل همین را می‌خواستند؛ فقط نوشته درست شده، و حالا تست دارد.
- **for F:** `Offer.only` در `core/view.rs` و ۲۰ خط بیشتر در حلقه. جوابِ F را دربارهٔ آن در فایلش پیدا نکردم؛ پیش از ورود لازم است.
- برای 13: با هر دو دستهٔ دیگر فقط در عددِ `architecture.rs` تعارض دارد (و با E در `LEAVES.md`). عدد از نو شمرده شود.

### d · crm-booking-3 since my reading (`aaa6d9914`): yes, and one of my two conditions is met

- تازه‌ها فقط دو چیزند (M): `block.rs` با تستش، کلمه‌به‌کلمه از `f66b7bda8`، و تعمیرِ حافظه از B. در crm و نوبت چیز دیگری عوض نشده.
- **گیرنده‌ها:** نگاهِ m2 با استفاده آمده (`14c314fd3`): ۲۴ سایتِ ساختگی، ۵٬۵۸۴ خط، ۳۴۴ پیام، بدونِ فرق. خودش می‌گوید صدا زدنِ `nudge_target` از سرور را
  ندیده؛ آن دو جا را من خوانده‌ام و همان است.
- **مانده:** تست‌های سرور، که اجرای کامل می‌پوشاند.
- **زمان‌ها آمد.** یکی کمی کندتر است: ثبتِ کسب‌وکارِ تازه با ۵٬۰۰۰ ردیف، ۴۰٫۷ ← ۴۵٫۱ میلی‌ثانیه؛ با ۱٬۰۰۰ ردیف تندتر. قبول (J)، ولی «هیچ‌چیز کندتر نشده»
  دقیق نیست.

## 2026-12-31 · The line budget only prints: yes. `move-only` (#1457): may come in as a tool, not yet as a gate

About: `c2d3785b1` on `claude/line-budget-prints`; `1d560b188` on `claude/lane-f-move-only` · for 5, 13, modular and steward worker 2

### 1 · The line budget (`c2d3785b1`): yes, nothing else is loosened

فقط `f20` چاپ می‌کند (M). `LINES_IN_A_CIRCLE`، `f21`، `f22`، نام‌های sdk، شمارنده‌های SQL، LEAVES و `boundary-rises` دست نخورده‌اند؛ همهٔ تغییر در سه فایل
است. پوشهٔ claim به‌عنوان تاریخچه می‌ماند، پس `join-counts` هم نمی‌شکند. خواندم، اجرا نکردم.

### 2 · `move-only`: what I tried

ابزار را روی **شش جابه‌جاییِ واقعی** اجرا کردم، و مجموعهٔ تستِ خودش را روی درختِ امروز. از کدِ جابه‌جاشده چیزی اجرا نمی‌شود.

| Real move | Says | Mostly because |
|---|---|---|
| `65e957a96` فایلِ قاعده‌های کار، بی‌تغییر | NOT، ۱۱ دلیل | **درست است:** SQL به پوشهٔ ماژول رفت و سه نگهبان قرمز است |
| `30c879124` متن‌های rss و sitemap | NOT، ۲۸ | `Cargo.toml`ِ تازه؛ crate تازه «نه ردیف است نه ماژول» |
| `d24f6fe8a` markdown | NOT، ~۸۸ | تست‌هایش هم crate عوض کردند؛ `Cargo.toml`؛ LEAVES |
| `b3ded12ee` نصف کردنِ `module.rs` | NOT، ~۷۳۲ | ۷۰۴ تا: هر `use`ِ تازه را «شاید trait» می‌گیرد |
| `67a24da94` حلقهٔ گفتگو به موتور | NOT، ~۴۷۱ | `serde`، `Cargo.toml`، مسیر در نگهبان‌ها |
| `c14998ec5` تم | NOT، ~۷۰۷ | ماکروی خودمان، `serde`، نام‌های هم‌نام |

دو دلیلِ «dev نیست» و «نسخهٔ dev نیست» را نشمرده‌ام، چون آن‌ها از روشِ آزمایشِ من‌اند. پنج جابه‌جاییِ قدیمی هم به نوشتهٔ صفحهٔ خودش رد شده بودند. پس **تا
امروز هیچ جابه‌جاییِ واقعی MOVE ONLY نگرفته**، و کارِ پیشِ رو (crateهای تازه) از همان جنسی است که همیشه رد می‌شود. امروز هیچ نشستِ دومی را کم نمی‌کند.

### 3 · What it lets through (tried on its own made-up workspace)

| Let through | Closed by |
|---|---|
| **SQL که می‌نویسد، از سرور به `crates/public`:** می‌گوید MOVE ONLY و حتی «L5 1 → 0» را پیشرفت می‌شمارد. نوشتن فقط به جایی رفته که هیچ نگهبانی نمی‌بیند | کم شدنِ `boundary_ratchet` فقط وقتی حساب شود که در کلِ برنامه هم کم شده باشد؛ و `counted_place` جاهایی را که نگهبان‌ها نمی‌گردند «شمرده» نداند |
| **ورودِ کد به هسته:** نمونهٔ «جابه‌جاییِ درستِ» خودِ تستش از سرور به `crates/core` است و کم شدنِ یک شمارنده پیشرفت به حساب می‌آید. تا دیروز سقفِ خط‌ها جلویش را می‌گرفت؛ حالا هیچ‌چیز | هر چیزی که وارد `crates/core/src` شود NOT. هسته سؤالِ جدا می‌خواهد (FD-78) |

سه حیلهٔ دیگر را درست گرفت: ثابتی که در `match` به «هر چیزی» تبدیل می‌شود، variant بدون glob، و traitِ بیرونیِ هم‌نام.

### 4 · Its rule about the budget

قاعدهٔ جدایی دربارهٔ خط‌ها ندارد (M): فقط `architecture.rs`ِ BASE را اجرا می‌کند. وقتی `c2d3785b1` در dev باشد، خودش فقط چاپ می‌کند. چیزی لازم نیست، جز
همان قاعدهٔ ورود به هسته که حالا جای خالی‌اش دیده می‌شود.

### 5 · Its own suite is red on today's tree

پیش از اولین تست می‌ایستد، چون درختِ ساختگی‌اش قدیمی است: `module.rs` حالا `module/mod.rs` است؛ نگهبان عددهایی دارد که چاپ نمی‌کند (`.get(…, 0)`)؛
`NAMED_READS` باید خالی شود؛ یک فایل در `docs/releases/` می‌خواهد. با این چهار اصلاح در کپیِ من، **همهٔ تست‌ها سبز شد**.

### Verdict and order

1. **وارد شود، به شرط سه کارِ کوچک (steward worker 2):** چهار اصلاحِ تست، و دو سوراخِ بخش ۳، هر کدام با تست. جایی اجرا نمی‌شود، پس خطری ندارد.
2. **تا وقتی یک جابه‌جاییِ واقعی از آن رد نشده، کسی روی «MOVE ONLY نشستِ دوم نمی‌خواهد» حساب نکند.** برای تم، markdown و موتور نشستِ دوم لازم است.
3. **استفادهٔ امروزش (J): خلاصه برای خواننده.** دلیل‌هایش نشان می‌دهد کجا بیش از جابه‌جایی است؛ خواننده فقط همان‌ها را می‌خواند.
4. **اگر بخواهیم واقعاً نشست کم کند، کارِ کوچکی نیست:** `Cargo.toml`ِ تازه با همان نسخه‌ها، ردیفِ «برنامهٔ مشترک» در LEAVES، تستی که همراهِ کدش می‌رود، عوض
   شدنِ مسیر در نگهبان‌ها، و سنجیدنِ یک تکه در برابرِ پدرش (امروز فقط نوکِ dev؛ در قطار هیچ‌وقت چنین نیست). اول ۵ بگوید می‌ارزد یا نه.

## 2026-12-31 · The repaired SQL guard: yes, others may follow; karb-public's texts: yes, but the guards must see the new crate; the line budget: not pushed yet

About: `affc8faef`, `f6007b12d`, and `claude/line-budget-prints` · for 5, F, m2, r1 and modular

تست‌های مخزن را اجرا نکرده‌ام. نگهبانِ SQL را مثل دفعهٔ پیش جدا compile کردم و ۳۱ متنِ تازهٔ بد و ۷ متنِ خوب به آن دادم.

### 1 · The guard of `src/sql` (`affc8faef`): yes, other modules may follow the form

- هر سه قاعده هست و همهٔ راه‌هایی که دفعهٔ پیش گفتم «بله، یک خط می‌ارزد» بسته شده. متن‌ها شمرده و نگه داشته می‌شوند (M).
- جواب‌ها حالا کامل مثل قبل‌اند، فیلدِ عددی هم. تنها فرق، مکانِ خرابی است که نوبتی نامش را نبرده؛ گفته شده و تست دارد.

**سه خطِ کوچک در commit بعدی، نه شرطِ ورود:**

| Still slips through (tried) | One line that closes it |
|---|---|
| `WHERE id IN crm_deal`: در SQLite نامِ جدول بدون `FROM` هم می‌آید | بعد از `IN` اگر `(` نبود، نام سنجیده شود |
| توضیح داخلِ متن: `FROM own /* WHERE */ , crm_deal` | `/*` و `--` در متن ممنوع |
| `use …sqlx as s;` | `sqlx as` در آن پوشه قرمز |

`IS NOT DISTINCT FROM b` به‌اشتباه قرمز می‌شود؛ تا کسی لازمش ندارد مهم نیست. در صفحهٔ نمونه «nine that slipped through» باید ۱۹ باشد؛ اشتباه از
جملهٔ من بود.

### 2 · karb-public (`f6007b12d`): yes for what has moved, one condition before the next step

- **متن‌ها همان‌اند (M):** `url`، `day`، `escape`، تاریخ، برشِ توضیح و سقفِ ۵۰ حرف‌به‌حرف آمده‌اند. پنهان‌ها حالا پیش از شمردنِ ۵۰ کنار می‌روند؛ قبلاً هم
  همین ترتیب بود.
- **تستِ خوبی است:** پیش از جابه‌جایی نوشته شده و بعد از آن دست نخورده؛ شش سایت، همهٔ headerها، HEAD، POST و 304. به تاریخ روز وابسته نیست.
  هزینه‌اش: هر تغییرِ ظاهر فقط یک hash را عوض می‌کند و فایل‌ها باید از نو نوشته شوند؛ آن روز diff خوانده شود که واقعاً **فقط** hash عوض شده باشد.
- **شرط، پیش از رفتنِ queryها (گامِ بعد):** نگهبان‌ها فقط `crates/modules/*` را می‌گردند (M). در `crates/public` امروز تنها `sdk_boundary` نگاه می‌کند. پس
  اگر queryهای sitemap و rss به آن‌جا بروند، از شمارشِ SQL، `.conn()`، نوعِ دیتابیس و L3 **ناپدید** می‌شوند، و `f22` هم نمی‌بیند اگر به ماژولی وصل
  شود. یک خط در `module_dirs`ِ `debt_guard.rs` و همتایش در `boundary_ratchet.rs`، و همین در `f22`. تا وقتی فقط متن آن‌جاست عددی گم نشده.
- همین برای تم و markdown هم درست است اگر crateشان بیرون از `modules/` باشد.
- **for F2:** `Answer::Text` برای `Who::Anyone` بدون `nosniff` و `sandbox` می‌رود. برای robots درست است، چون بایت‌ها همان می‌ماند. ولی این در برای هر
  ماژولی باز است؛ `application/xml` که متنِ آدم‌ها در آن باشد، در مرورگر می‌تواند اجرا شود. header جدا اضافه شود، یا این استثنا فقط برای برنامهٔ مشترک باشد.
- `req.address` موقت است و با `site()` می‌رود؛ در صفحه نوشته شده.

### 3 · The line budget: no verdict, the branch is not on the remote

`claude/line-budget-prints` هنوز نیست. از روی کدِ امروز، این‌ها را در آن نگاه می‌کنم:

| Place | What must stay |
|---|---|
| `architecture.rs`، `f20` | فقط `assert!` به چاپ تبدیل شود. `core_sources()` بماند: `f21` (نامِ صنف‌ها) هم از آن استفاده می‌کند |
| همان فایل، `LINES_IN_A_CIRCLE` | **دست نخورد.** عددِ دیگری است در همان فایل؛ خطرِ اتفاقی همین‌جاست |
| `scripts/boundary-rises` | اگر `line-budget` از `FILES` برداشته شد، `architecture.rs` بماند، وگرنه بالا رفتنِ حلقه دیگر دلیل نمی‌خواهد |
| `scripts/join-counts` و تستش | هر دو از پوشهٔ claim نام می‌برند؛ اگر پوشه پاک شود تست می‌شکند |
| `scripts/boundary-check` | هر هشت تست هنوز اجرا شوند |

و یک چیز روشن گفته شود: claimهای تازه دیگر لازم‌اند یا نه. اگر نه، قاعده‌اش از `crates/core/CLAUDE.md` و README هم برداشته شود.

## 2026-12-31 · The row Tasks has left the server whole; crm 1, 3, 4 with booking 2; ten reads of kernel tables: three times yes

About: `ecb2a75e7`, `0bcfd93d8`, `f66b7bda8`, each against `train/b2` · for 5, 13, F and the steward

**هر سه: بله.** از خواندن است؛ تستی اجرا نکرده‌ام. اول دو اشتباه خودم در پایین همین بخش.

### 1 · Row Tasks (`ecb2a75e7`): yes, nothing of it is left in the server

| Where I looked | Found (M) |
|---|---|
| سرور | هیچ. نه فایل، نه کار، نه تنظیم، نه نام ماژول. `#[path]`ِ میانِ راه هم رفته |
| هسته | **یک خط:** `OLD_GROUPS` در `site_facts.rs:112` نامِ `work` و `task_rules` را دارد. نامِ ذخیره‌شدهٔ سایت‌های زنده است و باید بماند |
| ماژول‌های دیگر | هر کدام فقط جوابِ خودش را می‌دهد: `leads/reads.rs`، `appointments/reads.rs`؛ شناسه، بله/خیر و یک عدد |
| داشبورد | `routes/crm/FollowUps.svelte` هنوز `work_task` را به نام می‌شناسد. در این ردیف شمرده نمی‌شود؛ برای ردیفِ Dashboard shell |

- **قاعده همان است (M):** بستن، ساختن، هفت روز، یک کار در روز برای نوبت‌ها. هر نوشتن دوباره داخلِ write با کلید سنجیده می‌شود، پس عکسِ کهنه کارِ
  دوباره نمی‌سازد. «امروز» هم همان است: ساعتِ ذخیره‌شده هنگام شروع از فایل تنظیمات نوشته می‌شود.
- هر سه تفاوت (پیش‌نویسِ مهلت‌گذشته، `skipped`، ترتیب) در commit گفته شده و F دومی را پذیرفته است.
- **برای بعد:** فرمان‌های `work.ensure` و `work.close` دیگر هیچ صداکننده‌ای جز تست ندارند. یا پاک شوند و فقط نامشان در سابقه بماند، یا یک خط
  بگوید چرا هستند.

### 2 · crm 1, 3, 4 with booking 2 (`0bcfd93d8`): yes, once its runs are in

**شرط:** نتیجهٔ تست‌های سرور و نگاهِ m2 به crm-4 با استفاده. crm-4 تعیین می‌کند پیام به چه کسی برود.

- **گیرنده‌ها همان‌اند (M):** پنج مرحلهٔ «مشتری» همان پنج تاست؛ «نه گفته» پیش از همه سنجیده می‌شود و هنوز همان SQL است؛ مخاطبِ قدیمی‌تر اول است؛
  دو موبایل یعنی به هیچ‌کس. ترتیبِ دلیل‌های رد هم همان است.
- **پیدا کردنِ کسب‌وکار (M):** اول همان `source_ref`، بعد شبیه‌ترین. تساوی حالا با `id` است، نه ردیفِ جدول.
- **نوبت (M):** کلیدِ تکرار با `ge` و `le` ایندکسش را نگه می‌دارد. فیلدِ نبوده خالی است، با تست. trait رفته است.
- چهار تله: فیلدِ نبوده `text_or` دارد؛ دادهٔ خراب خطاست؛ `LIMIT` پیش از صافیِ Rust نیست؛ `closed` دست نخورده.
- **عدد کم است:** در commitها فقط زمانِ نمای روز (۳۷ ← ۲۱) و pulse هست. «هیچ فرمانی کندتر نشده» برای ثبتِ کسب‌وکار و فهرستِ گیرنده‌ها هم عدد
  بخواهد؛ `customers` حالا همهٔ معامله‌ها را می‌خواند. یک خط در commitِ join.

### 3 · The ten reads (`f66b7bda8`): yes, and join it with care

- همان جواب، با تستِ خوب: بدون ردیف، چهار زبان، ناشناخته. جدولِ ده خواندن هم درست است؛ نکتهٔ A (دو معنای `Unknown`) مهم است: بدون آن یک
  پیش‌نویس ممکن بود دوباره فرستاده شود.
- **همین تغییر در `0bcfd93d8` هم هست.** تعارضش در `block.rs` فقط یک توضیح است؛ این نسخه بماند، چون تست دارد. **عددها دو بار کم نشوند:** بعد از
  هر دو، همان عددهای `0bcfd93d8` درست است: ۳۰۴، ۳۹۸، ۲۴۵ و ۶۴.

### Two mistakes of mine, put right

- **نمونهٔ SQL:** نوشته بودم مکانِ بدون `timezone` قبلاً کل فهرست را خطا می‌کرد. غلط است: m1 با استفاده نشان داد فیلدِ نبوده «خالی» خوانده می‌شود.
  پس قبل و حالا یکی است. به همین دلیل خطای `provider_hours` را هم در appt-0 ندیدم؛ حالا در `0bcfd93d8` درست شده است.
- **نگهبان:** از ۲۹ متن **۱۹** تا رد شد که نباید، نه نُه تا. سه قاعده همان است و همه را جز `Box::leak`، `impl Own` و وارد کردنِ مستقیمِ `query`
  می‌بندد. دومی دیگر نیست؛ برای سومی یک کلمه: `use …sqlx::{` در آن پوشه قرمز باشد.

## 2026-12-31 · A complex read that stays SQL, the sample: the form yes, the guard first gets three rules

About: `0b5e9119e` on `claude/appt-1-sql`, base `d9f7a3ec9` · for 5, F, m2 and the founder

**رأی: شکل، بله. ماژول‌های دیگر دنبالش بروند، بعد از سه قاعدهٔ تازه در نگهبان.** امروز نگهبان نوشتن و جدولِ دیگری را در چند شکلِ سادهٔ SQL
نمی‌بیند. تست‌های مخزن را اجرا نکرده‌ام؛ تابع‌های خودِ نگهبان را جدا compile کردم و ۲۹ متن به آن دادم.

### 1 · The same answers? Yes, with small differences to name (M)

صافی، ترتیب، حد و شمارشِ «منتظر تأیید» همان است؛ همه در یک snapshot. بدون مکان، و سرویس، پزشک یا مکانِ حذف‌شده: جایش خالی یا ساعتِ سایت، مثل قبل.

| Edge | Before | Now |
|---|---|---|
| مکانِ خراب که نوبتی نامش را نبرده | خطا | دیده نمی‌شود (گفته شده) |
| مکانی که `timezone` ندارد یا null است | ساعتِ سایت (**اصلاح شد**: نوشته بودم خطا) | ساعتِ سایت |
| فیلدِ نوبت که عدد است، نه متن (دستکاری یا بازیابی) | خالی | خطای کلِ فهرست |

خط آخر در صفحه نوشته شود. **تست کم دارد:** سرویس، پزشک و مکانِ حذف‌شده. توضیحِ فایل قولش را می‌دهد، ولی تستی ندیدم.

### 2 · The guard: what slips through (tried)

| Text in the folder | Guard | Worth a line? |
|---|---|---|
| `FROM own o, crm_deal d`: جدولِ دوم با ویرگول | **رد می‌شود** | بله، رایج است |
| `FROM` و نام در خط بعد؛ `INSERT` یا `UPDATE` و ادامه در خط بعد | **رد می‌شود** | بله، رایج است |
| `UPDATE OR REPLACE` · `COMMIT` · `VACUUM` · `REINDEX` · حروف کوچک · دو جمله با `;` | **رد می‌شود** | بله، همه با یک قاعده |
| متن از فایل دیگر، از ورودیِ تابع، یا `include_str!` | **رد می‌شود** | بله |
| `concat!` که کلمه را نصف کند | **رد می‌شود** | با همان قاعده بسته می‌شود |
| `concat!` که نامِ جدول را جدا کند · subquery · `main.x` · نامِ داخل گیومه · `PRAGMA` · `ATTACH` | قرمز | هست |
| `Box::leak` · ماکرو | رد می‌شود | نه؛ کسی اتفاقی نمی‌نویسد |
| CTE و `FROM json_each(…)` | قرمز، با این‌که سالم‌اند | نه حالا؛ با اولین نیازِ واقعی |

**سه قاعده که همهٔ «بله»ها را می‌بندد (J، ~۲۵ خط):**

1. هر query فقط نامِ یک `const` از **همان فایل** را بگیرد؛ آن `const` یک متنِ یک‌تکه باشد، نه `concat!` و نه `include_str!`.
2. آن متن با `SELECT` شروع شود و `;` نداشته باشد. این جای فهرستِ کلمه‌های ممنوع را می‌گیرد.
3. متن پیش از نگاه یک‌خطی و بزرگ‌حرف شود، و بعد از `FROM` و `JOIN` **و هر ویرگولِ همان بخش** نامِ جدول سنجیده شود.

متن‌های رد‌شدهٔ بالا (۱۹ از ۲۹) به `a_fault_in_a_sql_folder_is_seen` اضافه شود. تا آن روز این جملهٔ صفحه درست نیست: «a word that writes, or a table
the module has not declared: red».

### 3 · The counts: honest, with three things to say

- **۳۲۲ ← ۳۱۷ و ۲۰۴: درست (M).** ۲۰۴ را با تابعِ خودشان دوباره گرفتم، و هیچ نوشتنی در ماژول‌ها از آن جا نمانده. ۲۰۴ «خط» در همهٔ برنامه است؛
  ۱۰۸ِ من «جمله» و فقط در ماژول‌ها بود.
- **پوشه پنهان نشده، ولی کم شمرده می‌شود:** ۲ query سه متن دارد (`AHEAD`، `PAST`، `WAITING`). متن‌ها شمرده شوند.
- **SQLite-only در واقع بالا رفته:** ۴۳۱ ← ۴۲۳ بیرون + ۲۶ در پوشه = ۴۴۹. یک خط در صفحه.
- **پوشه فقط چاپ می‌شود، نگه داشته نمی‌شود (J):** پس SQLِ تازه بی‌صدا وارد می‌شود. مثل بقیه نگه داشته شود و بالا رفتنش یک خط `Raises:` بخواهد.

### 4 · I take back a number: not 204 reads may stay, about half

در جوابِ پیش گفتم ۲۰۴ خواندن از جدولِ خودِ ماژول است و می‌تواند بماند. نگهبان فقط جدولِ **اعلام‌شده** را می‌پذیرد (record یا `SideTable`). از ۱۹۲
خواندنی که اسکریپت خواند:

| | Reads |
|---|---|
| همین حالا در پوشه جا می‌شود | **۹۴** |
| جدولِ خودِ ماژول، ولی با DDLِ خودش ساخته شده | **۸۶** |
| CTE یا `json_each` | ۲ |
| جدولِ دیگری | ۱۰ |

~۲۰ خواندنِ دیگر را جدا نکردم. هر ۲۱ خواندنِ licenses و ۱۹ تا از ۲۹ِ charges در ردیفِ دوم‌اند. **سؤال برای F و ۵:** آن جدول‌ها اول `SideTable`
شوند، یا نگهبان جدولِ DDLِ خودِ ماژول را هم بپذیرد؟ نظرم اولی: وگرنه خروجی و پاک کردن از آن جدول‌ها خبر ندارد. ولی این کار است، نه رایگان.
خواندن‌هایی که وسطِ نوشتن‌اند هم در پوشه جا نمی‌شوند، چون فقط `Read` می‌گیرد؛ آن‌ها را نشمرده‌ام.

## 2026-12-31 · The queue at `86ba7c2a9`: yes. Bale at `66391b438`: yes. The modules' SQL: 214 reads, 108 writes

About: the two heads, and `origin/train/c` for the count · for 5, F, 13 and CI throughput

**۱ · صف، `86ba7c2a9` در برابر `a4418a0a6`: بله.** قفل (نکتهٔ ۴) در آن هست و چیزی ضعیف‌تر نشده (M). `ci-merge` عوض نشده و هنوز deploy سبز
می‌خواهد. از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

- **شرطِ عوض کردن، سخت‌تر از دفعهٔ پیش:** ماشین‌ها حالا `a4418a0a6` را اجرا می‌کنند که زمان را به شکل تاریخ می‌نویسد. نسخهٔ تازه عدد می‌خواهد و
  آن اجرای زنده را «رفته» می‌گیرد؛ برعکسش هم همین است (M). پس هر ماشین اول تکه‌اش را تمام کند و حلقهٔ قدیم بسته شود.
- draft حالا آخر صف است، نه بیرون از آن. نسخهٔ آماده را عقب نمی‌اندازد (M).
- **یک تست چیزی نمی‌سنجد:** «a draft with a red boundary does not» یک شمارش را با خودش مقایسه می‌کند و همیشه سبز است. عددِ پیش از اجرا نگه داشته
  شود. خودِ کد درست است: `boundary` اول پرسیده می‌شود. جلوی کار را نمی‌گیرد.

**۲ · Bale، `66391b438`: بله.** 504 «شاید رسیده»، 502 مثل قبل دوباره می‌رود و بعد از قطعی می‌رسد. هر دو تست دارند و یادداشت نسخه درست است (M).

### 3 · Reads and writes in the modules

شمرده روی `origin/train/c`: **۳۲۲** پرس‌وجو، همان عددِ `MODULE_RAW_QUERIES`. با اسکریپت، و ۲۹ مورد مبهم با چشم.

| Module | Reads | Writes |
|---|---|---|
| crm | 69 | 39 |
| appointments | 37 | 15 |
| charges | 30 | 10 |
| shop | 26 | 7 |
| licenses | 22 | 11 |
| fleet | 11 | 8 |
| content | 9 | 6 |
| mcp | 5 | 7 |
| channels | 4 | 2 |
| knowledge | 1 | 3 |
| **Sum** | **214** | **108** |

- **۲۰۴ خواندن فقط از جدول خودِ ماژول است** و با خط تازه می‌تواند SQL بماند. **اصلاح شد: فقط حدود نیمی؛ ورودیِ «A complex read that stays SQL» را ببینید.**
- **۱۰ خواندن از جدول دیگری است** و خط تازه شاملش نمی‌شود: `outbox` ۲، `event_log` ۲، `settings` ۲، `site_post` ۲، `proposal` ۱،
  `site_modules` ۱. این‌ها در می‌خواهند.
- **۱۰۸ نوشتن** کارِ واقعیِ مانده است. همه در جدول خودِ ماژول‌اند. یکی از آن‌ها savepointِ crm است که داده نمی‌نویسد، ولی راه خودش را می‌خواهد.
- چهار نوشتن شکلِ خواندن دارند (`RETURNING` در `crm/offer.rs` و `shop/order.rs`)؛ شمارنده‌ای که فقط به `query_scalar` نگاه کند اشتباه می‌کند.

**۱۸۹ را نتوانستم جدا بشمارم:** فهرستش را در هیچ شاخه‌ای پیدا نکردم. اگر نسبتش مثل کل باشد، ~۱۲۵ خواندن و ~۶۴ نوشتن است؛ این حدس است. برای
تصمیم، عددِ کل دقیق‌تر است: از ۳۲۲ تا، ۲۰۴ تا می‌تواند بماند و ۱۱۸ تا کار دارد.

## 2026-12-31 · The queue at `1f8fd28e0`: yes, every machine may switch, each one whole

About: `1f8fd28e015d63a9e2369c114ca8e2524a299ee5` against `5f463a4c4`, scripts only · for CI throughput, 13 and 5

**بله؛ عوض کنید و train/a2 را شروع کنید.** از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

- **قفل (نکتهٔ ۴): درست شد (M).** روی Linux زمان شروع از ستون ۲۲ِ `/proc/<pid>/stat` می‌آید، که با ساعت و منطقهٔ زمانی عوض نمی‌شود؛ جای دیگر
  از `ps` با `TZ=UTC LC_ALL=C`. فایلِ بدون خط دوم مثل قبل با `kill -0` خوانده می‌شود. `clean` دوم هم بعد از checkout آمده است.
- **نسخه‌ای که تکه‌های ما نمی‌توانند merge کنند: بیرون از صف.** همان است که در `a4418a0a6` خواندم.
- **درخواستِ draft بیرون از صف است (M).** اگر GitHub جواب ندهد، مثل قبل در صف می‌ماند. پس Train C تا وقتی draft است تکه‌ای نمی‌گیرد.
- `ci-merge`، `check-verdict`، `ci-verdict`، `ci-gate.sh` و `mac-check` از `351f25753` تا این‌جا عوض نشده‌اند: شرطِ merge همان است (M).

**تنها شرط: روی یک ماشین دو نسخه کنار هم نباشند.** نسخهٔ قدیم (`351f25753`) فایل قفلِ دوخطیِ تازه را نمی‌فهمد: اجرای زنده را «رفته» می‌گیرد و
پوشه را زیر دستش عوض می‌کند (M). پس هر ماشین تکه‌اش را تمام کند، حلقهٔ قدیم بسته شود، بعد نسخهٔ تازه شروع کند؛ اجرای دستی هم با همین نسخه.
برعکسش امن است: نسخهٔ تازه فایل یک‌خطیِ قدیم را درست می‌خواند.

**`fca318203` (توضیح در `toy_module.rs`): بله.** فقط توضیح عوض شده و حالا علتِ درست را می‌گوید.

## 2026-12-31 · Bale's gateway errors: 504 yes, 502 only with a pause. The tick box: yes. The queue: yes, the lock is not in it

About: `41847c4a6`, `d79a79909`, `a4418a0a6` against `5f463a4c4` · for 5, 13, F and CI throughput

**همه از خواندن است؛ چیزی اجرا نکرده‌ام.**

### 1 · Bale (`41847c4a6`): yes with a repair

**504: بله، همین حالا. 502: نه، تا وقتی صف بعد از آن مکث نکند.**

نگاشت درست است و هیچ فرستنده‌ای را نمی‌شکند. ایراد در کاری است که صف با «شاید رسیده» می‌کند (M):

- چنین پیامی **تمام‌شده** حساب می‌شود و خودش دوباره نمی‌رود (`outbox.rs`، `MayHaveArrived`). اجرا هم می‌ایستد، ولی کارِ `outbox.send` هر ۵ ثانیه
  دوباره می‌آید و پیام بعدی را برمی‌دارد.
- پس اگر Bale ده دقیقه 502 بدهد، تا ~۱۲۰ پیامِ منتظر یکی‌یکی «معلوم نیست» می‌شوند و صاحب سایت باید هر کدام را دستی بفرستد. امروز همان پیام‌ها
  می‌مانند و بعد از قطعی می‌روند.
- 502 اغلب یعنی سرورِ پشتِ دروازه بالا نیست و پیام اصلاً نرسیده (~). پس حالتِ رایج بدتر می‌شود تا حالتِ نادر بهتر شود.
- 504 این مشکل را کمتر دارد: دروازه معمولاً دیرتر از ۱۰ ثانیهٔ خودمان جواب می‌دهد و آن از قبل «شاید رسیده» است (~).

**تعمیر، for F چون `outbox.rs` هسته است:** بعد از هر «شاید رسیده»، بقیهٔ پیام‌های همان کانال یک دقیقه عقب بروند، و در تکرار بیشتر. تست: سه پیام در
صف، Bale همیشه 502؛ در یک دقیقه فقط یکی از دست برود. این مکث برای جوابِ دیر هم لازم است؛ آن‌جا همین اثر از قبل هست، کندتر.

| Who sends to Bale | What changes (M) |
|---|---|
| صفِ پیام‌ها | بالا |
| ارسالِ یک‌باره (`send_once`) | هیچ: هر دو از قبل «نامعلوم» بودند |
| کد ورود (`phone_codes`) | هیچ: فقط کلمهٔ log |
| `karb-hub` | هیچ: فقط کلمهٔ log |
| خواندن پیام‌ها (`updates`) | هیچ: «بعداً» می‌ماند و تست دارد |
| فرستندهٔ دوم، اگر روزی بیاید | بعد از 502 سراغش نمی‌رود. درست است، وگرنه پیام دو بار می‌رود |

**صاحب سایت چه می‌بیند:** در صفحهٔ پیام‌های نرفته «معلوم نیست رسیده یا نه»، با دکمهٔ فرستادن دوباره. متن درست است. یک خط برای یادداشت نسخه کم است.

**برای بعد:** Kavenegar و Mellipayamak هنوز 502 و 504 را «نرسیده» حساب می‌کنند، پس پیامکِ پولی ممکن است دو بار برود. بعد از مکث، همین قاعده آن‌جا هم.

### 2 · Tick box (`d79a79909`): yes

- تیک‌باکس و radio وقتِ فشردن دیگر جابه‌جا نمی‌شوند. با صفحه‌کلید هنوز از زیر نوار بیرون می‌آیند، چون آن‌جا فشردنی نیست (M).
- فیلدهای متنی مثل قبل‌اند. تست دقیقاً همان حالت را می‌سازد: نیمهٔ پایین زیر نوار، فشردنِ نیمهٔ بالا.
- `EntityForm` را همهٔ فرم‌های داشبورد دارند، نه فقط نوشته و صفحه؛ همه‌جا بهتر می‌شود.
- **ترتیب:** یادداشتش در پوشهٔ `docs/releases/v0.18.55/` است؛ پس بعد از #1548 (یادداشت نسخه به شکل پوشه) وارد شود.

### 3 · Queue (`a4418a0a6`): yes; the lock's repair is **not** in it

- تنها کامیتِ تازه: نسخه‌ای که خودِ ابزار تست را عوض می‌کند یا فقط سند است، در صف نمی‌ماند. همان `ci-gate.sh`ِ `ci-merge` را می‌پرسد و اگر
  جواب نگیرد، نسخه در صف می‌ماند. چیزی ضعیف‌تر نشده (M).
- `lstart` هنوز در هر سه جا همان است: `check-queue:304`، `check-share:42` و `:45`. نکتهٔ ۴ قبلی سر جایش است و احتیاط‌هایش هم.

## 2026-12-31 · Train A's test commit: yes. The better repair is k1's. The queue at `5f463a4c4`: yes, with the lock's repair next

About: `d47b6d80a`, `acc820ba6`, `5f463a4c4` against `98b4bf8c8` · for 5, 13 and k1

**همه از خواندن است؛ چیزی اجرا نکرده‌ام.**

**1 · `d47b6d80a`، `toy_module.rs`: بله.** هر چهار شرط برقرار است (M): متن را trigger از ردیفِ واقعی `outbox` برمی‌دارد؛ `fetch_one` بدون گزارش
قرمز می‌شود؛ آخرین گزارشِ همان سایت خوانده می‌شود؛ هر دو انتظار دست‌نخورده است. اگر خط ماژولِ پشتِ ماژول خراب گم شود، تست باز قرمز می‌شود.
علتِ تازه هم درست است: `drop_stale` گزارشِ منتظرِ روزهای قبل را با ساعت واقعی حذف می‌کند، و گزارش تست مال ۲۳ دسامبر است.

**2 · برای درازمدت: `acc820ba6`ِ k1 بهتر است (J).**

- علت را برمی‌دارد، نه اثرش را: تستی که ساعتش ثابت است نباید کنار کارهایی بدود که ساعت واقعی دارند. کار پس‌زمینهٔ بعدی هم همین تله را نمی‌سازد.
- دوباره از خودِ `outbox` می‌خواند و جدول و trigger کمکی نمی‌خواهد. `morning_brief.rs` هم همین‌طور ساخته می‌شود (M).
- چیزی از دست نمی‌رود: فرمان‌ها همان‌اند و تستِ «شروع سایت» هنوز سایت را کامل بالا می‌آورد (M).
- در تکهٔ کوچک بعدی **جای** trigger بنشیند، نه کنارش. توضیحِ غلط هم با آن می‌رود. Train A منتظرش نماند.

**3 · `5f463a4c4`، پاک کردن پوشهٔ کار: بله.** دو بار نگاه کردم (M):

| Question | Answer |
|---|---|
| ممکن است پوشهٔ دیگری پاک شود؟ | نه. باید ریشهٔ checkout دقیقاً `$w/tree` باشد؛ پوشهٔ معمولی، symlink و جوابِ خالی همه `stop` می‌شوند |
| شاخه‌ای جابه‌جا می‌شود؟ | نه. `reset --hard` به کامیت دیگری نمی‌رود و checkout جدا (detached) است |
| ساخته‌ها می‌مانند؟ | بله. `clean` بدون `-x` است و `target` بیرون از `tree` است |
| مخزنِ تودرتو؟ | می‌ماند؛ `-f` یکی است |

تنها حالتی که کارِ کسی پاک می‌شود: پوشهٔ کاری بدهند که `tree`ِ آن checkoutِ شخصی خودشان است. پوشهٔ کار همیشه جدا باشد.
پیشنهاد، نه شرط: یک `clean -fdq` دیگر **بعد** از checkout، چون فهرستِ نادیده‌ها با کامیت عوض می‌شود.

**4 · قفل هنوز تعمیر نشده و حالا مهم‌تر است.** بعد از `98b4bf8c8` فقط همین یک کامیت آمده؛ `lstart` در هر سه جا همان است (M). اگر اجرای زنده اشتباهی
«رفته» حساب شود، اجرای دوم حالا فایل‌هایش را هم زیر دستش برمی‌گرداند و پاک می‌کند. تعمیر بعدی همین باشد:

- روی Linux: زمان شروع از `/proc/<pid>/stat` (ستون ۲۲)، که با ساعت و منطقهٔ زمانی عوض نمی‌شود. روی Mac: `TZ=UTC LC_ALL=C ps -o lstart=`.
- فایلِ `pid` بدون خط دوم: مثل قبل `kill -0`.
- تا آن موقع: در پوشهٔ کارِ صف، کسی دستی اجرا نکند؛ اسکریپت فقط روی ماشینِ بیکار عوض شود.

## 2026-12-31 · Merge 2 on dev, the test commit in `toy_module.rs`: not read yet, no verdict

About: `7f9d3d6f8` · for 5 and 13

**هنوز رأی ندارد:** این کامیت روی GitHub نیست (M: خودِ شناسه رد می‌شود و هیچ شاخه‌ای نسخهٔ تازه‌ای از این تست ندارد). push شود، همان وقت می‌خوانم.
تا آن وقت این **بله نیست**.

تستِ فعلی (در `8ef0f898b`) اگر خط ماژولِ پشتِ ماژول خراب گم شود، قرمز می‌شود (M). تست تازه وقتی به همان قوت است که:

1. متن از ردیفِ واقعیِ `outbox` بعد از فرمان `brief.send` بیاید، نه از تابعی که متن را می‌سازد.
2. اگر هیچ گزارشی در صف نرود، قرمز شود؛ مثل `fetch_one` امروز.
3. فقط **آخرین** گزارش همان سایت خوانده شود. اگر همهٔ متن‌ها جمع شوند، یک گزارش قدیمی‌تر می‌تواند خط گم‌شده را بپوشاند.
4. هر دو انتظار بماند: خط «۱ چیز تازهٔ آزمایشی» و **دقیقاً یک** «بخشی خوانده نشد».

## 2026-12-31 · The join of aliases, work, fleet and channels: yes

About: `ae3cdecc6` on `claude/join-modules-1`, base dev `97fed9c54` · for 5 and 13

**بله، به شرط اجرای کامل روی همین سر.** از خواندن است؛ چیزی اجرا نکرده‌ام.

- **همان است که خوانده بودم (M):** خط‌های اضافه و کم‌شدهٔ هر سه شاخه (`c36c03374`، `7434b41ee`، `7c5c6ce65`) بی‌کم‌وکاست در این سر هست.
  چیز تازه فقط شمارش‌هاست. میان پایهٔ قدیمی آن‌ها و `97fed9c54` هیچ‌یک از این ماژول‌ها و `records.rs` عوض نشده بود.
- **چهار تله:** جوابِ ورودیِ «Six heads with less SQL» در پایین همین‌جا هم درست است.
- **شمارش‌ها:** ۳۴۵، ۴۲۸، ۳۷۹، ۴۶۲ و ۲۷۵؛ با جمعی که روی کاغذ داشتم یکی است. فهرست `boundary_ratchet` فقط کم شده است.
- **پیام‌های هم‌لحظه با `id`:** قبول (J). فقط اگر ساعت ماشین عقب برود یا دو پروسه در یک میلی‌ثانیه بنویسند، ترتیبِ دیدن عوض می‌شود؛ پیامی گم نمی‌شود.
- **دو فرق کوچک دیگر که در پیام کامیت‌ها هست:** `work.close` با کلید خالی قدیمی‌ترین کار را برمی‌دارد، نه اولین ردیف جدول؛ و در channels اگر
  کلیدی دو بار در یک ردیف باشد آخری خوانده می‌شود. هسته چنین ردیفی نمی‌نویسد. هر دو قبول.
- **آن‌چه فقط اجرا نشان می‌دهد:** تست `which_rows_hold_a_name` در `fleet_jobs`. پیام کامیت fleet می‌گفت هنوز اجرا نشده بود. اجرای کامل آن را
  می‌پوشاند؛ شرط fleet همین است.

**پیش از اجرای کامل: `dev` جلو رفته است.** حالا `a26f48e6a` است (#1545، seo بدون SQL و صفحهٔ منبع بازدید). یک تعارض هست، فقط در `debt_guard.rs`؛
کدِ خود ماژول‌ها تعارض ندارد (M). عددها جمع دو کاهش است، نه یکی از دو طرف (حساب روی کاغذ؛ شمارش تصمیم می‌گیرد):

| Count | this head | dev now | together |
|---|---|---|---|
| raw queries | 345 | 352 | **339** |
| connections taken | 428 | 441 | **428** |
| calls that take one (now only printed) | 379 | 383 | **375** |
| SQLite-only lines | 462 | 491 | **462** |
| SQLite types | 275 | 274 | **266** |
| `OLD_UPDATE_HOOKS` | 15 | 15 | **14** |
| `OLD_CREATION_HOOKS` | 17 | 16 | **15** |

**دام:** `OLD_UPDATE_HOOKS` در هر دو طرف ۱۵ است، پس git تعارضی نشان نمی‌دهد و ۱۵ می‌ماند؛ عدد درست ۱۴ است و تست قرمز می‌شود. اگر جز این عددها
چیزی عوض نشود، این «بله» برای سرِ بعدی هم هست.

## 2026-12-31 · The test machines begin before deploy is through: yes

About: `98b4bf8c8` against `351f25753`, scripts only · for 5 and 13

**بله، ماشین‌ها شروع کنند.** در خودِ این تغییر چیزی ضعیف‌تر نشده است. در همان diff یک تکهٔ دیگر هست، قفلِ پوشهٔ کار، که در یک حالت ضعیف‌تر
شده و تعمیر کوچکی می‌خواهد. همه‌اش از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

**Deploy (M):**

- `boundary` هنوز باید اول سبز باشد. جوابِ خالی از GitHub هم «سبز» حساب نمی‌شود: چیزی شروع نمی‌شود.
- فقط «در حال اجرا» و «هنوز نیست» رد می‌شود. قرمز، لغوشده و skipped بدون همزادِ سبز، تکهٔ بعدی را نگه می‌دارد.
- «سبز» تا وقتی deploy تمام نشده ذخیره نمی‌شود، پس پیش از هر تکه دوباره پرسیده می‌شود.
- `ci-merge` در این diff نیست و هنوز deploy سبزِ همان کامیت را می‌خواهد. پس بدترین حالت، چند تکهٔ هدررفته است، نه یک merge غلط.

**The lock: a repair, before or right after (`check-queue`, `busy`; `check-share`, the start):**

| What | Why |
|---|---|
| `ps -o lstart=` → `TZ=UTC LC_ALL=C ps -o lstart=`، در هر سه جا و در تست | متنِ زمان به منطقهٔ زمانی بسته است: یک پروسهٔ واحد اینجا با دو `TZ` دو متن داد (M). آن وقت اجرای زنده «رفته» حساب می‌شود و دومی همان پوشه را عوض می‌کند. نتیجه می‌تواند سبزِ کدِ دیگری باشد |
| فایلِ `pid` که خط دوم ندارد (شکل قدیم) → مثل قبل با `kill -0` | امروز اجرای زندهٔ شکل قدیم «رفته» حساب می‌شود و اجرای مردهٔ شکل قدیم برای همیشه «زنده» |

تا تعمیر نیامده: اسکریپت را روی هر ماشین وقتی عوض کنید که هیچ اجرایی در کار نیست و پوشهٔ `busy` نمانده؛ و صف و اجرای دستی یک `TZ` داشته باشند.

نگهبانِ «یک کامیت برای هر درخت» و پیام‌های تازهٔ `queue-status`: بله؛ هر دو فقط سخت‌ترند (M).

## 2026-12-31 · Six heads with less SQL: aliases and work, fleet, channels, shop, booking, crm

About: the heads below · for 5, 13, accounts and the steward

**جواب کوتاه:** هر شش تا **بله**؛ fleet یک شرط دارد. همه از خواندن است.

| Piece | Head | Verdict | What is left |
|---|---|---|---|
| aliases، work | `c36c03374` | بله | – |
| fleet | `7434b41ee` | بله، **به شرط اجرا** | کامیت خودش می‌گوید تستِ جابه‌جاشده هنوز اجرا نشده: `fleet_jobs` کامل |
| channels | `7c5c6ce65` | بله | – |
| shop | **`88b83d5d2`**، نه `1cfb25246` | بله | سرِ شاخه یکی را برگردانده: **هفت** پرس‌وجو، نه هشت |
| booking (appt-0) | `5e0b20aaa` | بله | `pub mod own` → `mod own`: بیرون از ماژول کسی لازمش ندارد و اتصال را بیرون می‌دهد. شرط نیست |
| crm-0 | `993e5a742` | بله | در `5e0b20aaa` **نیست**؛ باید با آن یکی شود |

### The four traps (M)

| Trap | Found |
|---|---|
| فیلدی که نیست | fleet: ردیفِ بدون `state` مثل قبل نام را نگه نمی‌دارد و تست دارد. shop، booking: خالی مثل قبل خالی است |
| دادهٔ خراب | همه‌جا خطا می‌ماند. shop: ادعای خراب خطا می‌دهد و رویش نوشته نمی‌شود |
| `LIMIT` پیش از صافی | هیچ‌جا. `Find` بدون `limit` سقف ندارد |
| `closed` | اندازه گرفته شده: وقتی کسی «نه» گفته کمی کندتر، وقتی نگفته چند برابر تندتر |

### Checked besides

- **ایندکس‌ها:** `eq` می‌نویسد `IS`. ایندکس کامل و کلید `id` هنوز کار می‌کنند؛ ایندکسِ شرطی نه. تنها جایی که این فرق می‌کرد پیوند دموی crm بود
  و درست SQL مانده است. `work` از قبل هم از ایندکسش استفاده نمی‌کرد.
- **ترتیب:** channels از `rowid` به `id` رفته است. اگر ساعت ماشین عقب برود، دو پیامِ یک لحظه جابه‌جا دیده می‌شوند. قبول است (J).
- **shop، کد رهگیری:** خواندن دوم واقعاً بی‌اثر بود؛ همان نام پایین‌تر در همان جواب دوباره نوشته می‌شد.
- **booking، خاموش:** `ModuleRegistry::read` به روشن بودن ماژول نگاه نمی‌کند، پس صفحه‌های نوبت مثل قبل جواب می‌گیرند.
- **booking، درِ ۲۶:** راه بهتری نمی‌بینم. بردنش به `modules/all` فقط نامش را عوض می‌کند. با `booking_facts.rs` می‌رود.
- **crm، برای بعد:** در `rows::closed` مخاطبی که یک کلید را دو بار دارد «هیچ‌کس» حساب می‌شود، حتی اگر «نه» گفته باشد. هسته چنین ردیفی
  نمی‌نویسد. پیش از آن‌که ارسال‌ها به این تابع بروند (crm-1، crm-3)، خطا بدهد.
- **for F:** `Rows` در crm و `Own` در booking یک چیزند، دو بار نوشته شده.

### For accounts: the join

سه شاخهٔ اول پایهٔ قدیمی‌تر از `dev` دارند ولی بی‌تعارض روی هم می‌نشینند؛ تنها تعارض با booking در `debt_guard.rs` است. جمعِ عددهای خودشان
(حساب روی کاغذ؛ شمارشِ واقعی تصمیم می‌گیرد؛ shop و crm-0 در آن نیستند):

| Count | dev | + aliases, work, fleet, channels | + booking |
|---|---|---|---|
| raw queries | 358 | 345 | 337 |
| connections taken | 441 | 428 | 426 |
| calls that take one | 387 | 379 | 373 |
| SQLite-only lines | 491 | 462 | 441 |
| SQLite types | 283 | 275 | 269 |

## 2026-12-31 · Agent and brief: seven pieces

About: dev `97fed9c54`, 7,269 lines · for 5, F and the makers. Counted as the page builder below.

**جواب کوتاه:** دو تکه، ~۲٬۱۲۰ خط (۲۹٪)، همین حالا می‌روند و جایشان هم هست: `crates/engine`. و یک سؤال می‌تواند ~۹۰۰ خط را **حذف** کند،
نه جابه‌جا: دستیار امروز دو حلقه دارد.

| # | Piece | Files | Lines | Who calls it | What is missing |
|---|---|---|---|---|---|
| A | **The kernel's chat loop** | `core/agent/` | 1,819 | engine, server; **no file of core** | **nothing: today**, into `crates/engine` |
| B | **The engine's alerts** | `server/engine_alerts.rs` | 301 | `server/engine.rs` | **nothing: today**, into `crates/engine` |
| C | **Change sets**: a batch a person approves | `core/changeset.rs`, `changeset_op.rs`, `api/changesets.rs` | 1,463 | engine, A, the piece library, inbox | goes with the page builder's D2: what it simulates is pages, theme and pieces |
| D | **Chat link** (Bale) | `core/bot_link.rs`, `api/bot.rs` | 939 | hub, `core/auth.rs`, onboarding | step 1 with a key as the caller, step 5; `auth.rs` turned round |
| E | **The assistant's addresses** | `api/agent.rs`, `chat_files.rs`, `views_assistant.json` | 620 | dashboard | step 1; Files; a page read by id (step 4) |
| F | **Morning brief** | `server/brief.rs`, `api/brief.rs` | 1,082 | jobs, dashboard | steps 3 and 1; the inbox's door; the lead's phone by step 4 |
| G | **Proposed cards** | `server/proactive.rs` | 695 | jobs, brief | steps 3 and 4, proposals' door; see below |
| – | Starting the engine | `server/engine.rs` | 350 | `app.rs` | stays with the server's start: my advice is another row |

### What goes today (M, unless marked)

**A · `core/agent/` → `crates/engine`.**

- هیچ فایلی از core آن را صدا نمی‌زند؛ فقط `lib.rs` نامش را دارد. مصرف‌کننده‌هایش `engine` و سرورند. پس هسته واقعاً کوچک می‌شود.
- موتور از قبل به core وصل است، پس دور تازه‌ای نمی‌سازد.
- **بهایش:** ۸ پرس‌وجوی SQL از هسته به بیرون می‌آید (`agent_message`، `bot_turn`)، پس شمارندهٔ «SQL بیرون هسته» بالا می‌رود. آن‌ها همان روز پشت
  درِ خود موتور بروند.
- این جواب سؤال F هم هست: `agent_message` بعد از این فقط یک نویسنده دارد، موتور. پاک کردنِ ۹۰روزه در `core/retention.rs` می‌ماند.
- `Keys and MCP` دو نام از آن می‌خواهد (`command_tools`، `OUR_NOTES`). بهتر است این دو در هسته بمانند، کنار فهرست فرمان‌ها (J).
- خطر: دو تست بزرگ (`agent_turn`، `agent_answer`) همراهش بروند و یک انتظارشان عوض نشود.

**B · `engine_alerts.rs` → `crates/engine`.** کد اصلی‌اش `AppState` ندارد؛ فقط تست‌هایش دارند، پس تست‌ها در `server/tests` بمانند.

A اول، B بعد از آن: هر دو به `crates/engine` می‌روند. با تکه‌های A و B صفحه‌ساز فایل مشترکی جز `lib.rs` و شمارش‌ها ندارند.

### Two loops for one assistant: a question for the founder, through 5

- `api/agent.rs` و `api/bot.rs` در هر پیام می‌پرسند کلید موتور روشن است یا نه. خاموش باشد (پیش‌فرض)، حلقهٔ قدیمی `turn.rs` جواب می‌دهد؛
  روشن باشد، حلقهٔ موتور (M).
- اگر موتور برای همه روشن شود و مدتی خوب کار کند، ~۹۰۰ خطِ حلقهٔ قدیمی پاک می‌شود و D و E هم کوچک‌تر می‌شوند (J).
- این رفتار دستیار را عوض می‌کند، پس تصمیم سازنده نیست. A منتظرش نمی‌ماند.

### Two pieces that open with a form we already have

- **D:** `auth.rs` در چهار جا لینک‌های چت را در همان تراکنش می‌بندد (M). ماژول `mcp` همین کار را با رویدادِ «کاربر خاموش شد» می‌کند (M).
  فرقش زمان است: بسته شدن تا ~۱۰ ثانیه بعد می‌افتد. **for F:** این فاصله قبول است؟
- **G:** سه قاعده دارد: نوبت، پیشنهاد، درخواست. هر کدام مال ماژول خودش است. اگر هر ماژول کارت خودش را پیشنهاد دهد، خواندن از سه ماژول دیگر
  لازم نیست و فقط سقف روزانه مشترک می‌ماند (J).

### What must stay together

| Together | Why (M) |
|---|---|
| همهٔ کارهای یک بستهٔ تغییر + ثبتِ «تأیید شد» | **یک** تراکنش: `changeset.rs:963-1005`. `KERNEL.md` می‌گوید «یکی‌یکی»؛ کد این‌طور نیست |
| پیام‌های یک نوبتِ گفتگو + پاسخِ ذخیره‌شدهٔ بات | یک تراکنش: `turn.rs`، تابع `store`. `agent_message` و `bot_turn` یک صاحب داشته باشند |
| استفاده از کد لینک + بستن لینک قبلی + ساختن لینک تازه | یک تراکنش: `bot_link.rs`، تابع `redeem` |

**Stored shapes that may not change:** `agent_message`، `bot_turn`، `changeset` (با `ops` درونش)، `chat_link`، `chat_link_code`،
`proactive_case`، و گروه‌های تنظیماتِ دستیار، گزارش صبح و کارت‌ها.

### Order

A ← B ← (با قدم ۳) F ← G ← (با قدم ۱ و ۵) D و E ← C همراه D2ِ صفحه‌ساز.

**کجا حدس زده‌ام:** ~۹۰۰ خطِ حلقهٔ قدیمی از فهرست تابع‌هاست، نه از حذف واقعی. ممکن است یکی دو نام هنگام ساختن باید `pub` شوند.

## 2026-12-31 · Page builder and look: the other five pieces (part 2)

About: dev `97fed9c54` · part 1, with the table of the pieces, stands just below. The steps by number are the ones I could find in F's
answers: 1 addresses that answer data and write, 3 settings, 4 named read, 5 limits, 7 a command on another's transaction. If a number is
wrong, F's list counts.

**جواب کوتاه:** بزرگ‌ترین گره یک قدم هسته نیست، یک **برش** است. مدل صفحه (D) باید دو نیم شود: ~۵٬۳۰۰ خطِ خودِ درخت به کتابخانه‌ای **زیر**
هسته می‌رود، و ~۲٬۳۰۰ خطِ ذخیره و فرمان بعداً. با A، B، C و دو فایل رسم، این ~۱۰٬۶۰۰ خط است: ۵۷٪ این ردیف.

| Piece | Lines | What is missing | Kind |
|---|---|---|---|
| **D1** the tree: `node`, `blocks`, `composition`, `expand`, `layout`, `page`, `action`, `source`, `translatable`, `change`, `mod` | ~5,330 | a crate under the kernel, after A; ~16 kernel names turned round (below) | crate and a cut |
| **D2** what is stored: site's `theme`, `chrome`, `settings/{site,layout}` (1,086), `library` (568), `pages_cli` (675) | ~2,330 | the four settings groups: step 3. `library`: D1. `pages_cli`: a way for a tool to run beside the server | step 3, order |
| **E** versions of a document | 1,120 | nothing: my advice is that it **stays** in the kernel | F's decision |
| **F1** `style`, `tokens` | 1,284 | only D1 and A as crates: both are pure | order |
| **F2** the rest of the drawing | 2,714 | D, Languages; values in place of `AppState`; a declared door between shared programs; steps 1 and 3 | a door that is in no step I know |
| **G** blog | ~703 | step 4 (translations of a post), F2, Languages | step 4, order |
| **H** a visitor's form | 1,114 | step 5 takes the limiter and the buyer's limits (~220 lines) away; step 1 for the POST; then D and F2 | steps 5 and 1 |

### Why D is one knot, and how it opens

- هفت فایل درخت همدیگر را دوطرفه صدا می‌زنند (`node`، `blocks`، `composition`، `page`، `source`، `action`، `expand`)، پس تکه‌تکه نمی‌روند (M).
- هسته هم به آن‌ها بسته است: `module.rs` در ۱۱ خط و `sdk.rs` در ۵ خط (M، `architecture.rs`). هر ماژول بلوک و منبعش را با همین نوع‌ها
  می‌گوید.
- پس D1 نمی‌تواند **بالای** هسته برود. **زیر** هسته می‌تواند: core آن را صدا می‌زند، نه برعکس (J).
- نام‌هایی که باید برگردند: `FieldErrors`، `Definition` و همراهانش، `schema_errors`، `is_public_prefix`، `RESERVED`، `slug_ok`،
  `source_hash`، ثابت‌های `stored_shapes`، `EntityDef`، `Read` و `PageFuture` در `SourceDecl`، و `view::read`.
- دو تا سخت‌ترند: `SourceDecl` تابعی با `Read` نگه می‌دارد، پس خودش در core بماند؛ و فرمان‌های تهِ `change.rs` به D2 بروند.
- **نمونهٔ کوچک، پیش از شروع:** فقط `layout.rs`، `expand.rs` و نوع `Node`. اگر این سه بدون نام تازه در sdk جدا شدند، بقیه هم می‌شوند.

**for F, three questions:** (1) D1 زیر هسته: بله؟ `NOW.md` می‌گوید درخت گره‌ها در هسته می‌ماند و جدا گزارش می‌شود؛ این راه هر دو را نگه
می‌دارد. (2) E در هسته بماند و ردیفش عوض شود؟ (3) درِ میان برنامه‌های مشترک: Booking، Members، Control room و Dashboard همه
قاب صفحه را از F2 می‌خواهند و من این را در قدم‌هایی که دیدم پیدا نکردم.

### What must stay together

| Together | Why (M) |
|---|---|
| ذخیرهٔ صفحه یا ظاهر + نسخهٔ سند + رویداد | یک تراکنش: `entity/mod.rs:1339`، `settings/mod.rs:651`. برای همین E باید کنار `entity` بماند |
| حذف صفحه + پاک شدن نسخه‌هایش | همان تراکنش: `entity/mod.rs:1317` |
| حذف یک «قطعه» + بررسی اینکه صفحه‌ای به آن وصل نیست | `library.rs:154` در همان نوشتن `site_page` را می‌خواند. پس `library` و رکورد صفحه یک صاحب داشته باشند |

**Stored shapes that may not change by a byte:** `site_page`، `site_post`، `site_composition`؛ گروه‌های تنظیمات `theme`، `chrome`، `site`،
`layout`، `header` و `phone`؛ نسخه‌های سند با نوع `page` و `settings:theme`؛ و `derivation_version` که هر سایت روی آن قفل است. اگر بلاگ
ماژول جدا شد، نوع `post`، جدول `site_post` و حقِ `post:*` همان بمانند.

### Order

A و B هم‌زمان ← C ← نمونهٔ D1 ← D1 ← F1 ← D2 (با قدم ۳) ← H (با ۵ و ۱) ← F2 همراه Languages ← G.

**کجا حدس زده‌ام:** عددهای D1، D2، G و H از برش فایل‌هاست و ~۵٪ جابه‌جا می‌شود. یکی ماندن صفحه‌ها را فقط اجرا نشان می‌دهد.

## 2026-12-31 · Page builder and look: eight pieces (part 1: what goes today)

About: dev `97fed9c54`, 18,564 lines · for 5, F and the makers. Counted from the `use` lines: a name reached by a method is not seen.

**جواب کوتاه:** سه تکه، ~۳٬۹۷۰ خط (۲۱٪)، همین حالا بدون هیچ قدم تازهٔ هسته می‌روند: اول `theme`، هم‌زمان `markdown`، بعد `brand`.

| # | Piece | Files | Lines | Who calls it | What it calls |
|---|---|---|---|---|---|
| A | **Theme**: colours, steps, derivation | `core/theme/` | 2,375 | site model, style, tokens, brand, theme API, studio | only `karb-look` |
| B | **Markdown and formulas** | `server/markdown.rs`, `mathml.rs` | 1,095 | `server/render.rs` alone | `jalali::latin_digits` |
| C | **Brand** | `server/brand.rs` | 499 | app, config of a site, dashboard shell, packs, control room, render | `Rgb` and `contrast` (A), `Config` in two functions |
| D | **Site model**: page, node, block, piece, change, site settings | `core/site/` without `post.rs`, `core/settings/{site,layout}.rs`, `server/pages_cli.rs` | 7,659 | kernel (`module.rs`, `sdk.rs`), agent, languages, dashboard shell, packs, notices | A, entity, commands, settings |
| E | **Versions of a document** | `core/document.rs`, `core/document/` | 1,120 | kernel: `entity`, `settings`, `retention` | event log, entity, settings |
| F | **Drawing the page** | `server/public.rs` without the blog, `render`, `style`, `tokens`, `header_ui`, `phone_ui`, `api/theme`, `api/compositions` | 3,998 | booking, members, control room, languages, module pages, agent | `AppState`, A to D, languages, visits, booking |
| G | **Blog** | the blog in `public.rs` (~540 with its tests), `posts_source.rs`, `core/site/post.rs` | ~703 | languages, packs, search engines | F, languages |
| H | **A visitor's form** | `server/forms.rs`, `server/action.rs` | 1,114 | booking, shop's pages, and its limits by 8 rows | D, F, languages |

### What goes today (M, unless marked)

**A · Theme → a new crate `karb-theme`, beside `karb-look`.** The best first piece.

- هیچ نامی از هسته صدا نمی‌زند، SQL ندارد و `AppState` ندارد. پس بعد از رفتن، دری به عقب باز نمی‌ماند.
- داخل خود `karb-look` جا نمی‌شود: `look_crate.rs` آنجا `static`، `include_str` و `schemars` را رد می‌کند. crate جدا می‌خواهد.
- دو `include_str!` به `design/tokens/` مسیرشان عوض می‌شود؛ `v1_snapshot.txt` همراهش برود و یک بایتش عوض نشود.
- صدا زننده‌های بیرون از core مستقیم `karb_theme` را نام ببرند. اگر فقط `pub use` در core بماند، جابه‌جایی اسمی است.
- `architecture.rs:398-457` و `web/dashboard/scripts/tokens.mjs:13` نام `core/src/theme` را دارند.
- خطر کم است: خروجی با عکسِ v1 و تست‌های `theme_*` سنجیده می‌شود.

**B · Markdown → a new crate (say `karb-markdown`).** Can start at the same time as A: no common file but `lib.rs` and the counts.

- فقط `render.rs` صدایش می‌زند. تنها نامش از هسته `latin_digits` است؛ یک تابع کوچکِ خودش بگیرد تا به core وصل نماند (J).
- این کد جلوی HTML و لینک خطرناک را می‌گیرد: فقط جابه‌جا شود، یک خطش عوض نشود، و تست‌هایش همراهش بروند.

**C · Brand → a crate, after A.**

- `of_site` و `install_for` همهٔ `Config` را می‌گیرند، ولی فقط پوشهٔ داده و lane را می‌خواهند؛ همان دو مقدار داده شود.
- مقدار سراسری‌اش (`current()`) می‌ماند. این بدهی است، نه مانع (J).

**for F:** کتابخانه‌ای زیر هسته که core هنوز صدایش می‌زند (A)، «رفته» حساب می‌شود؟ به نظرم بله: LEAVES برگشت از درِ بسته را رد می‌کند و اینجا
برگشتی نیست (J).

## 2026-12-31 · The note of a version, second commit

About: `2ddbbd0a1`, on `f10f9f5c8` · for 5 and 13

**رأی: بله.** هر دو همان است که منظورم بود.

- بعد از ادغام (M): هیچ اسکریپت یا CI هنوز `check-release-note closed` را خودکار صدا نمی‌زند. جای خوبش کنار بررسی یادداشت، پیش از
  ساختن تگ است (J).

## 2026-12-31 · The note of a version may be a folder

About: `f10f9f5c8` · for 5 and 13

**رأی: بله، بدون شرط.**

- نسخه‌های قدیمی همان صفحه را دارند؛ فایل بدشکل صفحه و شروع برنامه را نمی‌خواباند؛ تست‌ها ضعیف‌تر نشده‌اند (M).
- ترتیب به نام فایل است، پس تکهٔ تازه همیشه آخر نمی‌آید (M).
- دو نکتهٔ «بعد از ادغام» در `2ddbbd0a1` انجام شد.

## 2026-12-31 · The queries of crm and appointments, and the engine

About: dev `97fed9c5` · for 5, F and the makers

The whole list, in English: branch `claude/crm-booking-queries`, `docs/operations/2026-12-31-crm-booking-queries.md`.

| module | all | now | side table | waits |
|---|---|---|---|---|
| crm | 110 | 30 | 11 | 69 |
| appointments | 60 | 35 | 11 | 14 |

**F's two corrections go before my text:** no trait is needed, a shared function takes `&mut Records<'_>`; and the last set of each module
deletes the old form, until then the module is not "done".

Four traps for every set (M):

- `COALESCE(state,'draft')` با `eq` یکی نیست: ردیفِ بدون `state` گم می‌شود. صافی در Rust باشد.
- `find` دادهٔ خراب را `null` می‌دهد، ولی `fetch` امروز خطا می‌دهد؛ همان خطا بماند.
- اگر صافی در Rust است، `LIMIT` بعد از صافی بیاید.
- `closed` همهٔ کسب‌وکارها و مخاطب‌ها را می‌خواند؛ پیش از عوض شدن اندازه گرفته شود.

Engine: ماژولی مثل بقیه نیست. SQL جدول‌های خودش پشت یک در بماند؛ ~۱۷ پرس‌وجویش به جدول‌های هسته و دو خواندنِ
`server/proactive.rs` از جدول‌های آن، از درِ صاحبشان بگذرند (J). تصمیم با F است.

## 2026-12-31 · What the 17 rows of LEAVES.md wait for

About: dev `e5219b721` · for 5 and F

هیچ ردیفی امروز کامل نمی‌تواند برود. «خط» یعنی همهٔ خط‌های فایل‌هایی که به آن چیز نیاز دارند؛ عددها هم‌پوشانی دارند. SQL جداست.

| # | چه چیزی نیست | ردیف | خط |
|---|---|---|---|
| 1 | قرارداد برنامهٔ مشترک: ردیفی نام‌های ردیف دیگر را از درِ اعلام‌شده صدا بزند | 9 | 40,300 |
| 2 | تنظیمات در sdk | 10 | ~16,100 |
| 3 | نشانی‌ای که می‌نویسد (POST، PUT، DELETE) | 12 | ~13,400 |
| 4 | پاسخِ داده (JSON) | 13 | ~9,200 |
| 5 | اجرای فرمان دیگر از کار یا فرمان | ~7 | ~9,000 |
| 6 | ارائه‌دهنده با پاسخ فوری | 6 | ~8,900 |
| 7 | سقف و شمارنده | 8 | ~7,300 |
| 8 | پیشنهاد و صندوق | 3 | ~7,300 |
| 9 | مشتریِ واردشده به‌عنوان `Who` | 2 | ~5,900 |
| 10 | فایل و متن خام، آپلود | 7 | ~5,600 |
| 11 | خواندنِ نام‌دار از ماژول دیگر | 6 | ~4,700 |
| 12 | کار پس‌زمینه با حافظه | 5 | ~3,600 |
| 13 | کلید یا دستگاه به‌عنوان `Who` | 3 | ~2,000 |
| 14 | شمارش بدون رویداد | 1 | ~1,900 |
| 15 | تغییر صفحه هنگام خروج | 4 | ~1,600 |
| 16 | کوکی و نشست | 2 | ~1,400 |

F has made eight steps of it; the steps go before this table.

## 2026-12-31 · `karb status` counts failed run-once jobs

About: `a0a65f5b5` · for 5 and provision-fixes

**رأی: بله، با یک تعمیر.** وقتی این فایل نوشته شد، شاخه هنوز همان نسخه بود.

- **پیش از ادغام (M):** کارِ ماژولِ خاموش با `status = 'failed'` و `last_outcome = 'skipped'` تمام می‌شود (`once.rs:335-355`،
  `jobs_once.rs:354`)، پس سایت سالم تا ۲۴ ساعت `degraded` می‌شود. `skipped` جدا شمرده شود و سطح را بالا نبرد، با یک تست. جملهٔ
  «used up their attempts» هم درست شود.
- چیز شخصی در خروجی ندیدم؛ v0.18.35 جدول را دارد (M).
- بعد (J): `last_outcome` کنار نام فرمان بیاید.

## 2026-12-31 · The visit sources page from its document

About: `793ddd2be` · for 5 and cell-design

**رأی: بله، بدون شرط.** متنِ حق در `views.rs` درست شد.

- بعد: با بیش از ۲۰۰ منبع، جمعِ هر نوع کم نشان داده می‌شود (خطای قدیمی، M). سرور روی همهٔ ردیف‌ها جمع بزند.
- دو خواندنِ دیگر بازدید (overview و live) هنوز `"signed in"` می‌گویند، ولی مسیرشان `analytics:read` می‌خواهد (M).

## 2026-12-31 · The modules' 14 public pages take the way of addresses

About: `0d6cec6c8` · for 5 and mcp. Later commits of the branch are not read.

**رأی: بله، با یک تعمیر.** به ۱۴ صفحهٔ امروز آسیبی نمی‌زند؛ صفحهٔ بعدی را گرفتار می‌کند. در `server/module_pages.rs` (M):

1. `head` همیشه `false` است؛ `Method` هم در `Asked` بیاید. `forms_closed` یا پر شود یا نوشته شود که برای صفحه پر نمی‌شود.
2. `at.private` برای صفحه نادیده می‌ماند؛ شرط بشود `at.private || page.path.contains("{token}")`.

`docs/guides/new-karb.md:177` هنوز `m.public_page` را یاد می‌دهد.
