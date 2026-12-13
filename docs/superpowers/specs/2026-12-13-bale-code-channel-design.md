# Sign-in codes in Bale, by opt-in — design

**Date:** 2026-12-13 · **Status:** **parked on 2026-12-13 (FD-46).** The founder chose to stay with SMS for sign-in codes for now. Nothing is built under this document. The design, the two answers of §6 and the probe of §7 step 0 are kept for the day Bale messages to members are wanted (`PARKING.md`) · **Issue:** #195 (delivery step 2 of `2026-12-11-landing-self-serve-design.md`) · **Box:** engine (a neutral capability a site can turn on); the shared bot's hub is Karbaft's.

## 1. Intent

A member of a site signs in with a code sent to their mobile. Today the code goes by SMS, every time. After this change a member who has proved their number once can press **Start** on the Bale bot, and from then on their codes arrive in Bale, at no cost per message. SMS stays as the first proof and as the fallback.

Why: the founder wants Bale as a code channel without paying per message (Bale's paid one-time-code service) and without asking people to share their contact card. The same link later carries "your site is ready" and trial reminders (landing steps 4–5), so it is the first member-facing use of the bot, not only a cheaper code.

## 2. Goals, non-goals, anti-goals

**Goals**
- G1. A signed-in member sees one optional step, "get your next codes in Bale": a link that opens the bot. Pressing Start links that Bale chat to the member's account.
- G2. For a linked member the next sign-in code is sent to Bale. If Bale cannot deliver, the same code goes by SMS in the same request.
- G3. The member can always ask for the code by SMS instead, and can stop Bale delivery from the account page or by sending `/stop` to the bot.
- G4. The kernel changes only in its config: one switch and the bot's username (about six lines in `crates/core/src/config.rs`, which needs the `core-change` label, ADR 0024). The code functions in `crates/core/src/end_user.rs` do not change, and no kernel migration is added.

**Non-goals**
- The first code in Bale. The first proof of a number is always SMS (§4).
- Bale's paid code service (Safir), contact sharing, messaging leads from the dashboard, linking operators (that exists).
- Sites on another host than the hub. A clinic's site on the customer host needs a hub and a bot there first (§5.4).

**Anti-goals (failure even if it works)**
- A way to sign in as a phone number without ever having received an SMS on it.
- A member who cannot get in because Bale is down, slow, or has dropped the message.
- A phone number or a chat id in a log line, an event value, or the hub's database.
- The sign-in page telling a stranger whether a number has an account or a Bale link.
- A stranger able to use the platform bot for anything but linking and unlinking themselves.

## 3. Constraints (checked against the code, 2026-12-13)

- Bale's bot API cannot message a phone number; a bot can only write to someone who started it (`docs.bale.ai`). A start link is `https://ble.ir/<bot>?start=<payload>` and the bot receives `/start <payload>`. No limit on the payload is documented.
- **Bale ties a free bot's sending to interaction.** Its documentation says a bot's send capacity is "set by how much users interact with the bot in private chats", gives no numbers, and offers a separate paid business API for "notifying users who already started the bot" and "re-contacting them outside an active conversation". It does not say such a message is refused on the free API; a refusal carries `retry_after`. So a code pushed to someone who last wrote to the bot days ago may or may not arrive. A reply to a message the member has just sent is the normal use and is not in doubt.
- **One process may poll a bot.** For the platform bot that is the hub. A site served by the hub must not hold that bot's token: a site with a `[bale]` token runs its own poller for owner-alert codes, and two pollers fight over updates (`deploy/README.md`, `crates/server/src/app.rs`). So such a site cannot send through the platform bot today.
- **In production the hub answers only the founder's Bale account** (FD-34, amended 2026-12-10). Everyone else gets a fixed "private bot" notice and reaches no site (`crates/hub/src/handler.rs`).
- The hub has no listener: a site cannot call it. The hub calls sites, which must be on the same host (`crates/hub/src/config.rs`), and it holds no credential a site could check.
- The kernel's code functions do not care how a code travels: `end_user::issue_code` returns the code and "the caller sends it". The sender is `crates/server/src/end_users.rs::send_code`, outside the kernel. After a code is verified the server redirects straight to the page the member came for; there is no page in between.
- Config is kernel: `[end_users]` and `[bale]` are structs in `crates/core/src/config.rs` that refuse unknown keys.
- Personal data (K6): no phone number, chat id, code or token in logs or events. A member's data is removed on erase and by the retention sweep; both run from the server crate.

## 4. Approaches considered

- A. **Bale's paid code service (Safir).** Sends a code to a phone number with no Start step. Costs money per message and needs a charged business account. Not chosen: the founder wants the free path.
- B. **Start first, then share your contact.** Free, and needs no SMS at all. Not chosen: Bale does not document that a shared contact card is the sender's own number, so the proof of the number would rest on an assumption.
- C. **SMS only.** No work. It stays what a site gets when this is off.
- D. **SMS first, then Bale by opt-in (chosen by the founder, 2026-12-13).** The number is proved once by SMS; the Start step is offered only to someone who has just proved it.

Why Start alone cannot carry the first code: pressing Start proves that the person at this browser controls that Bale account. It does not prove the phone number they typed is theirs. The phone number is the account, and it is what limits one trial per person.

## 5. Design

### 5.1 The flow

```
sign in (as today)        mobile → code by SMS → signed in → the page they came for
account page              "کدهای بعدی را در بله بگیرید"  [باز کردن بله]      (within 10 minutes of a sign-in)
                          link: https://ble.ir/<bot>?start=m_<site>_<digits>
bot (hub)                 /start m_<site>_<digits>
  └─ hub → site           link {code, external_ref}, signed with the site's hub secret   → ok
  └─ hub → member         "از این پس کد ورود <site> را همین‌جا می‌گیرید. توقف: /stop"

next sign-in              mobile → linked? → code to Bale (else, or on failure, SMS)
  └─ code page            "کد برای شما فرستاده شد"   [کد نرسید؟ با پیامک بفرست]
```

The offer is on the account page. Nothing is put between a sign-in and the page the member wanted, because that page is often a checkout or a sign-up. Landing step 4 adds the same offer to its "your site is being prepared" page, where the visitor is waiting anyway.

### 5.2 Linking

- **Who may start a link:** only a member who verified a code in the last ten minutes. The site issues the link code then; it lives ten minutes, works once, and is stored hashed. A member who wants to link later signs in again.
- **What the link is:** one row, `subject → external_ref` (`bale:<user id>`), in a table the server owns outside the kernel (the pattern of the fleet module's side table). One chat per member; a new link replaces the old one. The server finds the account for a number with the kernel's existing lookup.
- **Trust between hub and site:** each site shares one secret with the hub (root-only files on both sides). The site accepts a link or an unlink only when it carries that secret, so the Bale reference in it is the real sender's, and a stranger cannot unlink anyone.
- **What the hub keeps:** for each member link, a keyed hash of the Bale reference and the site's id, never the reference itself. It needs that to refuse a send to a chat that is not linked to the asking site, and to know which sites to tell on `/stop`. The site tells the hub when a link ends (unlink, erase, sweep), so the row does not outlive the member. A member link gives no access to a site's assistant: it carries no token.
- **Unlinking:** the account page shows "codes go to Bale" with a button to stop; `/stop` in the bot does the same. Erasing a member removes the row; the server's sweep task removes rows whose member is gone.

### 5.3 Sending a code

`send_code` asks one question first: does this number belong to a member with a link, and is the channel on? If yes, the site asks the hub to send the code to that chat, with a short timeout. Any failure, including Bale's `retry_after`, sends the same code by SMS at once; the member never sees the difference. If SMS fails too, today's behaviour stands.

**If the probe shows that pushed codes are refused** once a member has been silent for a while, the design changes to a pull: the code page offers "see the code in Bale", a link that opens the bot; the member presses Start and the bot answers with the code inside that conversation. That is free and within the free API's stated use, at the price of one more tap than reading an SMS. It is not designed in detail here; it is decided after the probe.

The code page says only "a code was sent to you", whatever the channel, and always offers "send it by SMS" once the resend wait has passed. That request skips Bale for this code. Today's limits (one code a minute per number, per-address and per-site caps) apply to both channels unchanged.

### 5.4 Where it works

Off by default; a site turns it on in `[end_users]` and names the bot. It works for a site served by a hub on the same host, which today means karbaft.ir. A site on the customer host gets it when that host has its own hub and bot; that is not part of this design.

### 5.5 What an attacker can and cannot do

| Attempt | Result |
|---|---|
| Type someone's number, press Start with their own Bale | No link code exists: it is issued only after that number's SMS code was verified |
| Call the site's link route directly with a live code and someone else's Bale reference | Refused: the call does not carry the hub's secret |
| Borrow a signed-in phone for a minute and link their own Bale | Possible only inside the ten minutes after a sign-in. The owner can still sign in by SMS, sees the link on the account page and removes it. *Designer's call:* no extra SMS notice in this version |
| Guess a link code | Six digits, ten minutes, one use, and only through the hub, which limits each sender |
| Flood someone's Bale with codes | Bounded by the same one-a-minute limit as SMS; `/stop` ends it |
| Use the platform bot as a stranger | Only `/start m_…` and `/stop` are answered; everything else gets the "private bot" notice as today |
| Learn from the sign-in page whether a number is linked | The page text does not depend on the channel |

## 6. Two decisions, answered by the founder (2026-12-13); they apply if this is built

**Decision 1: open the platform bot to everyone for two commands.** Today the production hub answers only the founder's account (FD-34, amended). Members cannot press Start unless `/start m_…` and `/stop` are answered for any Bale user. Everything else stays private. Without this there is no opt-in path through the platform bot at all. **Decided: yes**, for exactly these two commands, with the existing per-sender limit. It takes effect only when a hub release with it is installed, which needs the founder's go.

**Decision 2: who sends the code to Bale.**

| Option | For | Against |
|---|---|---|
| **A. The hub sends for the site (decided)** | The bot's token stays in one place. The hub can check that the chat is linked to that site before it sends | The hub gains a listener on the loopback address only, and each site gets a secret for it. More to build |
| B. The site holds the bot's token and only sends | Less to build | The token is then on every site that uses it, and a site that is broken into can speak and read as the bot. The site's own poller has to be switched off by a new kernel flag |

Both options add a machine credential between two programs, so the pull request for it is reviewed as a security change.

## 7. Delivery

0. **Probe first, with the founder's go** (a throwaway bot and one test account, never the official bot): experiment (d) of `docs/runbooks/bale-hub-live-probe.md`. It answers whether a free bot's message arrives after a day and after a week of silence, and what a burst does. Nothing is built before it, because the answer decides between push (§5.3) and pull.
1. **Site:** the link table, the link and unlink routes with the hub secret, the offer on the account page, Bale-first sending with SMS fallback, erase and sweep, the two config fields. Tests with the fake messenger and fake SMS.
2. **Hub:** the `m_…` payload and `/stop` for any sender, the texts, and (decision 2, option A) the loopback listener that sends for a site. Tests with the in-memory site double.
3. **Turn it on for karbaft.ir**, with the founder's go. A hub release is a production step.

Steps 1 and 2 are code only and change nothing in production until a release is installed. They add a machine credential between the hub and each site, so their pull request is reviewed as a security change.

## 8. Decided by the founder

- Bale as a code channel is free and by opt-in: the member presses Start (2026-12-13).
- The first code is by SMS.
- The platform bot answers any Bale user for the two member commands, and nothing else (FD-46; this changes the limit of FD-34's amendment when installed).
- The hub sends the code for the site; the bot's token stays with the hub.

**Calls made by the designer (check these):** the ten-minute window after a sign-in as the only moment a link can start; one chat per member; the offer lives on the account page, with no page inserted after sign-in; the code page never names the channel; no SMS notice when a link is made; the hub keeps only a keyed hash per member link; karbaft.ir only for now; the probe runs before any code is written.

## 9. Left to the builder / open

- **Not verified:** whether a pushed code reaches a member who has been silent (§3). Step 0 measures it. The SMS fallback means a refusal raises cost; it does not block sign-in.
- Whether the server crate can own a side table cleanly. If it cannot, the fallback is one kernel migration for one table.
- The exact payload shape, kept to lowercase letters, digits and `_`, under 48 characters, until the live test shows what Bale passes through.
- The timeout before falling back to SMS (proposal: 3 seconds).
