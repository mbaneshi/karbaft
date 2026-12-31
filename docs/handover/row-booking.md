# Row "Booking": what the listed doors free

Read, not built or run: `booking.rs` (1,509 lines) and `booking_facts.rs` (175) on `train/b2` `ecb8cdad3`; the list at `a9e9a2f11`. Line counts are approximate; "?" marks what I am unsure of.

**No block of lines leaves on wave 1 alone.** An address moves whole, and each one also needs something below.

| Order | Lines (about) | Listed doors it needs | Still needs, not on the list |
|---|---|---|---|
| 1. done, ticket, their summary | 230 | `Page{status}`, `Go`, `req.t`, site name; `req.lang` | find the block on the published page; a place's time zone words (`dates::zone`) |
| 2. cancel link | 105 | `Page{status}`, `runs()`, `req.t` | per-address limit; reading the form |
| 3. code page, confirm, hold | 600 | `runs()`, `Go`, `Page{status}`, `send_now`, site address | limits and refunds; find the block; redraw the page with typed values and errors; where the visitor came from |
| 4. the block on a page, choices, routes, language, shared helpers | 550 | `req.lang`, `req.t` | a module view inside a page that takes `?s&p&d&w` and runs `find_slots` |

`tx.run`: I found no line in these two files that it frees.

**Not covered by any listed door**
- The block inside a page (`block_view`, and `public.rs` calling it). F asks k1 to write this.
- Finding a block on a published page, pieces expanded (`booking_block`).
- Limits: per address, per phone (shared with sign-in), per site per hour, wrong codes; refunds; `Retry-After`. `Refuse::Full` exists, but nothing counts for a module, and `Request` carries no client address.
- A form's body: `Request::body` is a stub on this branch. `runs()` may bring it (?). Hold reads repeated fields.
- `send_now(phone, text)` takes no code; today `send_code(phone, code, text)` lets a provider send the code its own way. As listed, that is lost.
- "Can this site send SMS at all" (services needing a code are not offered without it).
- The "not open yet" state inside the block, and the server's list of booking pages for it (`readiness.rs`).
- `booking_facts.rs` (175): five other server files ask it (brief, onboarding, main, proactive, work rules). Named reads may serve (?); whether the server can ask one, I did not check. No new door is listed for it.
- `codes_per_hour`: the host gives it when it builds the module (F's answer to `m.config`).

**Module or shared program: module** (as `LEAVES.md` says): it has a switch and a build feature. But the server serves some of it regardless, and a move changes that unless chosen otherwise:
- *Not built in:* the `/b/...` routes are still mounted and answer "booking is closed" in words the server keeps (`wording.rs`). Unmounted, they become the plain not-found page (?).
- *Switched off:* the block, hold, confirm and cancel answer closed. The code, done and ticket pages do not ask the switch. A module's page that is off is not-found unless its path holds `{token}`; these do not, so keeping today's behaviour needs a way to say so.
- *Off:* other rows still ask `booking_facts` (reads, not commands).
