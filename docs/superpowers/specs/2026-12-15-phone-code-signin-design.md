# Phone-code sign-in for dashboard users (#192) — design

**Status:** approved by the founder in chat on 2026-12-15 ("yes, go and build it"); the choices marked *(my call)* are open to correction. **Box:** engine (kernel auth) + every site's `/admin`. **Needs:** `core-change` (auth lives in `crates/core`).

## Why

Owners of new sites get a one-time setup link by SMS. On 2026-12-14/15 three demo owners never got theirs (the phone gateway was asleep or off), and the founder had to create accounts by hand on the host. Passwords also bring "forgot password" with no self-service reset. The founder's direction (#192): sign in with a code sent to the phone, no password.

## What the user sees

1. `/admin/login` asks for **mobile number** (Persian or Latin digits, `+98`/`0` accepted).
2. A 6-digit code goes out by **SMS** (provider failover: smsgate → kavenegar) — or by **Bale** if the account has linked Bale (the official bot / notify link), so an SMS outage does not lock anyone out.
3. The user types the code → signed in. "Send again" after 60 s.
4. Password sign-in stays available as a second tab while this is proven (migration below).

## Accounts

- A dashboard user gets an optional, **verified** `phone` (normalised `09xxxxxxxxx`), unique per site.
- **New sites:** `create-owner` takes the owner's phone; the owner signs in by code on first visit. The setup link becomes optional (kept for the CLI and as a fallback), so a lost setup SMS is no longer a dead end — the owner just asks for a code.
- **Existing users:** add a phone from «حساب کاربری» (verified by a code) or by the CLI `user set-phone`.

## Security limits *(my calls, conservative)*

- Code: 6 digits, stored hashed (as `end_user_code`), **5 minutes**, **5 wrong tries** then burnt.
- Throttles: per phone **3 codes / 15 min** and **10 / day**; per IP **10 code requests / hour**; per site a daily cap (SMS costs money, #343).
- Unknown number: same response as a known one ("if this number has an account, a code was sent") — no account enumeration; no SMS sent.
- Every request, success, failure and lockout is an **audit event** (no code, no full number in the event; last 3 digits only).
- Sessions as today (cookie, 30 days, revocable from «حساب کاربری»); a code sign-in revokes nothing else.
- **Operators** (anyone with `fleet:accept` or `*:*` on the control room): **code AND password** (two factors), because SIM-swap on the operator would hand over every customer site. *(my call)*
- **Break-glass:** the host CLI `user set-password` and `user set-phone` (root on the host only), documented in deploy/README.

## Reuse

The end-user code machinery (`crates/core/src/end_user.rs`: `issue_code`, `verify_code`, hashing, attempts, the SMS send path and `codes_per_hour`) is generalised so dashboard users and end users share one tested implementation; the tables stay separate (different populations, different retention).

## Migration

1. Ship with both tabs (code default, password second).
2. Owners without a phone keep password sign-in; the first-run checklist asks them to add a phone.
3. After it is proven (founder's call), password becomes optional per site; operators keep both factors.

## Not in this change

The customer portal on karbaft.ir (#198) and single sign-on into a customer's site (#193) build on this identity; designed next.

## Acceptance

- [ ] Sign in by SMS code and by Bale code; wrong code, expiry, burn, throttles and enumeration covered by tests
- [ ] `create-owner --phone` works without a setup link; a demo owner signs in by code end to end on production
- [ ] Operator needs code + password; break-glass CLI documented
- [ ] Audit events for every step; no code or full number in logs or events
