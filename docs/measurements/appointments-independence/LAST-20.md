# The last 20 changes to booking, against the eleven ties

The question: of the last 20 commits on `dev` that touch booking, could each have been made and proven inside the module if the eleven ties in `REPORT.md` (section "Prevents") were gone? If not, which tie stood in the way?

**Which commits.** The last 20 non-merge commits on `origin/dev` (2026-12-28) that touch `crates/modules/appointments`, `crates/server/src/booking.rs`, `crates/server/src/booking_facts.rs`, `crates/server/tests/booking_flow.rs`, `crates/server/tests/booking_language.rs` or `themes/default/blocks/booking.html`. Judged from each commit's files and diff.

| # | Commit | What | Files outside the module | Inside the module without the ties? | The tie in the way |
|---|---|---|---|---|---|
| 1 | 000ad4418 | a test switches the module on before rows | shop test (same fix) | **already inside** | none |
| 2 | d0e40e7fb | rustfmt order | none | **already inside** | none |
| 3 | 22c9be81b | SMS "no answer" kept apart from "not sent" | core, providers, hub, server `booking.rs` | no: a kernel and provider change | 1 for booking's part (the page that reports the send lives in the server) |
| 4 | 727976d21 | `booking.rs` and `pack.rs` stop naming module tables | server, shop | the commit **is** cutting a tie | 2 |
| 5 | 638bd2288 | one file for the server's booking questions | server | **is** cutting a tie | 2 |
| 6 | 23846f3ac | the last booking reads move into the module | server `proactive.rs`, `main.rs` | **is** cutting a tie | 3 |
| 7 | 30ec16764 | brief card and booking page ask the module | server `api/brief.rs`, `booking.rs` | **is** cutting a tie | 5, 1 |
| 8 | 85f1427e3 | off-module test matches ModuleDisabled | none | **already inside** | none |
| 9 | 8ffd0eba8 | brief and task rule ask the module for counts | server `brief.rs`, `work_rules.rs` | **is** cutting a tie | 5, 4 |
| 10 | 0e483e02b | onboarding asks the module for hours | server `api/onboarding.rs` | **is** cutting a tie | 2 |
| 11 | d8421f2f7 | readiness asks the module for its first missing step | server `readiness.rs` | **is** cutting a tie | 5 |
| 12 | 1f2e043f7 | the form-wide error key becomes a named constant | server `forms.rs`, `public.rs`, `booking.rs` | yes: booking would not be touched at all | 1 |
| 13 | a75970952 | identity, wallet, payment writes go through the write queue | core, server, shop | no: a kernel change; booking only proves it | none for booking |
| 14 | 7ef66ca0e | a send while the database is busy comes back filled, 503 | server forms, `booking.rs`, words, theme `booking.html`, shop | no: one rule for every public form | 1, 6, 7 (booking's part) |
| 15 | 789d60d19 | the dashboard counts in the site's currency | dashboard, crm, shop | no: several modules and the dashboard | none |
| 16 | 2146ee9e2 | x-money in generated reads | core, server, crm, shop | no: a kernel change | none |
| 17 | 3cd6cafa0 | records follow the site's own time zone | core, crm, charges, server `booking.rs`, dashboard | no: a kernel change | 1 for booking's part |
| 18 | 05e17a78d | know whether a text reached the phone, show it at the booking | core (migration), providers, server, dashboard | no: a kernel change | none for booking |
| 19 | 0c0d8f751 | an approval is told in Portuguese | server test `portuguese.rs`, dashboard (other fixes) | **yes** for the booking part | 1: the proof needs a booking made through the server's public page |
| 20 | bc6b9c5e4 | a visitor whose booking waited is told when it is approved | server test `entitlement.rs` (an unrelated helper in the same commit) | **already inside** | none |

## What it says

| | Commits |
|---|---|
| Already made and proven inside the module | 4 (1, 2, 8, 20) |
| Would have been inside with the ties gone | 2 (12, 19), both held by **tie 1** |
| Exist only because of the ties (moving reads into the module) | 7 (4, 5, 6, 7, 9, 10, 11) |
| Cross-cutting by nature: kernel, several modules or the dashboard | 7 (3, 13, 14, 15, 16, 17, 18) |

- **Tie 1, the server owning booking's public pages, appears in 6 of the 20** (3, 7, 12, 14, 17, 19). No other tie appears more than three times. Cut it first. It is also the one that needs a new kernel concept: a module's public form flow with its rate limits (`REPORT.md`, point 1). That is F's to name.
- Ties 2 to 5 cost 7 commits of moving reads, not changes to booking's behaviour. They are mostly gone on `dev` now (#4 to #11, and hook C for 5, held).
- Tie 6 (words) appears once; `refactor/booking-own-words` removes it. Tie 7 (the block in the shared module and the theme) appears once.
- 7 of the 20 cross the module by nature. No tie removal makes those faster to prove; they need the workspace run.

## The 7 that cross the module by nature, by kind

What each one would have to pass through a contract between modules, if modules were separate:

| Kind | Commits | What crossed |
|---|---|---|
| A new field through every layer | 18 (05e17a78d) | whether a text reached the phone: a kernel migration and outbox state, the providers' reports, the module's booking row, the dashboard |
| A kernel rule that every user obeys | 3 (22c9be81b), 13 (a75970952) | how a send fails ("no answer" is not "not sent"); how a write waits its turn (the write queue). Booking only uses them, and its tests prove them |
| A rule shared by every public form | 14 (7ef66ca0e) | a send while the database is busy comes back filled, with a sentence and 503: the forms code, booking's page, its words and its theme block, and shop's form |
| Money | 15 (789d60d19), 16 (2146ee9e2) | the site's currency beside every amount: in the kernel's generated reads and in the dashboard, for booking, crm and shop at once |
| A site-wide setting | 17 (3cd6cafa0) | the site's own time zone instead of Tehran: a kernel setting read by booking, crm and charges, and by the dashboard |

Language is not among the 7: the one language change (19, Portuguese) was booking's own text, held only by tie 1.

So a contract between modules would have to carry at least: **site-wide settings** (currency, time zone, language), **the kernel's services and their states** (sending and its outcome, the write queue), and **shared page behaviour** (how a public form refuses, waits or fails). Together with tie 1 (a module's own public form flow), the last one is a question for F.

**The one number:** with all eleven ties gone, **6 of the 20** booking changes (30 %) would have been made and proven inside the module, against 4 (20 %) today. The 7 tie-moving commits would not have existed. So of the 13 that change behaviour, 6 (46 %) would stay inside, against 4 (31 %) today.

## The bk_ lines still in the server, and what keeps each there

After `refactor/booking-own-words` (b5060c77f), 26 lines in `crates/server/src/booking.rs` still name a `bk_` key. The texts are in the module now: these lines only ask for them, through `w(key)`, in the language of the page being served. The 27th is the Portuguese test's prefix, `"bk_"`, in `wording_pt.rs`. What keeps each one in the server:

| Lines | Keys | Where | What keeps it there |
|---|---|---|---|
| 527–528, 538–539, 1331–1332 (6) | `bk_closed_*`, `bk_unknown_*`, `bk_link_*` | `closed`, `not_found`, `invalid_link` | The server serves booking's pages, so it also serves their "closed", "no such booking" and "bad link" pages: **tie 1** |
| 614–615, 827–828, 1130–1131 (6) | `bk_many_*`, `bk_smsmany_*`, `bk_wrongmany_m` | `rate_limited`, `hold`, `confirm` | The visitor limits (`AppState.booking_limiter`, `booking_limits`) are the server's, and so are their refusals: **tie 1** (a form flow with its limits). The codes-per-hour number behind `bk_smsmany_*` is in the kernel's config: **tie 8**, for those 2 lines |
| 864–865 (2) | `bk_cap_*` | `hold` | The module refuses (`limit.mobile`), and the server turns the error code into a page with a title and a sentence. Without tie 1 the module would say it itself; with it, a contract "error code → visitor's text" would be needed |
| 558 (1) | `bk_sms` | `code_text` | The server sends the code SMS through its own sign-in code service (`end_users.sms`, codes per phone): **tie 1**, and the sending of codes is the server's |
| 936–937 (2) | `bk_smsfail_*` | `hold` | The server sent the SMS, so the server reports its failure: same as the line above |
| 1184 (1) | `bk_wrongcode` | `confirm` | The confirm form is the server's page, and so is its "wrong code, n tries left": **tie 1** |
| 395, 442 (2) | `bk_any`, `bk_who` | the block's render | The server builds the booking block's page context: **tie 1**; the block itself is defined outside the module: **tie 7** |
| 1226–1231 (6) | `bk_st_*` | `status_label` | The ticket page is the server's and labels the booking's status. The status belongs to the module; it could hand its label over with the row, but the page that shows it would still be the server's: **tie 1** |

**All 26 are held by tie 1.** Two of them are also held by tie 8, and two by tie 7. None is held by the words themselves: once a module can serve its own public pages with their limits, every line moves with the page that uses it, and the server names no `bk_` key.
