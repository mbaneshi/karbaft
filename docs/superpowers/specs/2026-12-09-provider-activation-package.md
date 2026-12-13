# Provider activation package (FD-23): real keys on Karbaft's own engine

**Status:** APPROVED by the founder on 2026-12-09 ("i have access to this website myself, so, i am agree with deploy"), as written: numbers in §1-§2 unchanged. Activation still goes one provider at a time (§5); nothing is active until each step runs.
**Decision owner:** founder. **Date:** 2026-12-09.
**What it unlocks:** real AvalAI, Bale, Kavenegar and Zibal on karbaft.ir, the Karbaft
company's own site. It does **not** unlock customer data, other businesses' sites, or the
demo engine.

The founder approved the FD-23 exemption in principle on 2026-12-09 ("capped personal
testing, no customer data"), on the condition that budget, duration, security controls and
rollback are approved before any production credential reaches a server. This page sets
those four things down. Every number is a proposal: change any of them, then sign.

## 1. Budget caps

| Provider | What costs money | Proposed cap | How the cap is enforced |
|---|---|---|---|
| AvalAI (AI) | Tokens per model call | **۵۰۰٬۰۰۰ تومان** total for the test | (a) The AvalAI account is topped up with only this much. (b) The site's prepaid wallet gets a wallet row topped up with the same amount, so every call holds and charges against it. **Without a wallet row the engine runs in "free mode" and holds nothing**, so the wallet row is mandatory and is checked before the key goes on. |
| Kavenegar (SMS) | Each SMS | **۳۰۰٬۰۰۰ تومان** of account credit | (a) Account credit. (b) `[end_users] codes_per_hour` lowered from 100 to **20**. (c) SMS is used only for sign-in codes and the owner's own alerts; no bulk or marketing SMS. |
| Zibal (payments) | Zibal's fee per real payment | **5 real payments of ≤ ۱۰٬۰۰۰ تومان each**, all by the founder, refunded or kept as test revenue | Zibal merchant panel; the plan and wallet amounts in the dashboard |
| Bale (messenger) | Free | none | Only the founder's own chat is linked; the official @KarBaftBot keeps one poller only (see §3) |

## 2. Duration

**14 days** from activation (proposed start: the day after signature). On day 14, either
the founder extends the package with new numbers, or the keys come off (rollback, §4).

## 3. Security controls

1. **Where keys live:** only in `/etc/karb/karbaft.toml` on the karbaft host (mode 0600,
   root), handed to the app as a systemd credential. Never in the repo, chat, issues,
   logs or backups' file names. The repo's local `.env` is never printed.
2. **Prerequisite engine fix (before SMS):** the Kavenegar key is read from a separate
   `key_file`, which the locked-down app user cannot read today, because the unit hands in only the
   TOML as a credential. Fix: pass key files in as credentials too (small PR, filed
   separately). Until it lands, SMS stays off.
3. **Fresh keys:** every key put on the server is newly created for this purpose, so it can
   be revoked alone. Old keys that were ever pasted anywhere are revoked.
4. **Bale:** one poller per token. The second-poller question is still unverified, so it
   is tested only on a **throwaway bot** the founder creates, never on @KarBaftBot.
5. **Personal data:** only the founder's own data during the test. Redaction before any AI
   call stays on (H0-3). No real lead or customer data is sent to AvalAI.
6. **Watching:** daily check of wallet balance, AI invocations (lane B's observability
   page once released) and `journalctl -u karb@karbaft -p warning`. Any surprise → rollback.
7. **Server:** key-only SSH, root locked, fail2ban, ufw (80/443/22), nightly backup plus
   off-host copy (done 2026-12-09).

## 4. Rollback (each step alone is enough)

| Situation | Action | Time |
|---|---|---|
| A provider misbehaves or costs jump | Remove its section from `/etc/karb/karbaft.toml`, `systemctl restart karb@karbaft` | 1 minute |
| A key may have leaked | Revoke it in the provider's panel, then the step above | 5 minutes |
| A release with providers breaks the site | `sudo /usr/local/sbin/karb-ctl rollback karbaft` (previous binary and pre-upgrade database) | 2 minutes |
| End of the test (day 14, not extended) | Remove all provider sections, restart, revoke keys | 10 minutes |

## 5. Order of activation (one at a time, verified before the next)

1. Engine fix for key files merged and released (§3.2).
2. **AvalAI**: wallet row and top-up → key on → one test call from the dashboard → check
   charge and invocation record.
3. **Bale**: link the founder's own chat → one message round trip.
4. **Kavenegar**: one sign-in code to the founder's phone.
5. **Zibal**: one real payment of ≤ ۱۰٬۰۰۰ تومان → verify the callback, the wallet credit
   and the receipt.

## 6. Signature

- [ ] Budget caps (§1) approved, as written or as amended: ________
- [ ] Duration (§2) approved: ________
- [ ] Security controls (§3) approved
- [ ] Rollback (§4) approved
- Founder: ________ Date: ________
