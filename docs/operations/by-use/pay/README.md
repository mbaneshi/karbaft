# What a purchase grants is attached, not named: payments by use, before and after

**Verdict (steward worker 2, 31 December 2026, 08:10 UTC): THE SAME.** New `599a834e7` (`claude/pay-grant`: the kernel's payments no longer name plans; the server attaches what a paid purchase grants), old `fae2d36d7`, its parent. 488 requests to each, 2,782 lines written down (answers, what the gateway was asked, balance, ledger, payments, plans, purchases, end dates, events, messages), **0 differ**.

| | Commit | SHA-256 of the program | `karb --version` |
|---|---|---|---|
| old | `fae2d36d7` | `223fa14b7ce1e7738327fce1e5c9c27ce0743c40885d6151e175388e1af2ccab` | 0.18.56-192-gfae2d36d7 |
| new | `599a834e7` | `2b22602c7c2a3f5d6274c3e0b66c6d1e6ef8b8c0754d9a718cef68cffd4d4799` | 0.18.56-193-g599a834e7 |

**It can see a difference.** With `planted.patch` on the new program (a purchase grants its days twice) 118 lines differ, the first being 60 days held where 30 were bought.

**The books agree, on each program by itself, at all twelve looks:** the balance is the charges less what was spent; as many charges in the ledger as payments verified; as many plans granted as purchases paid. At the end: 10,400,000 rial, 25 charges, 3 spent, 36 plans.

**What my own scenario did wrong first.** One run said that lines differ: the made-up gateway, while silent, used up a number at a moment left to chance; both programs had asked it equally often. Two runs then said 0, but with a mask that wrote a balance of 1,000,000 and of 2,000,000 alike, so they are not what the verdict rests on. It rests on the run after that was mended.

## The next head, `ad3676332`: nothing is verified until something can grant it

**THE SAME where everything is attached:** against `fae2d36d7` again 488 requests, 2,782 lines, **0 differ** (new program `f4335390e5276eaf9ad31e4e6838794b89ef0b68dba19fb6f38849a13f410601`). **And RIGHT where something is not** (`unattached.py`, 08:28 UTC):

| Left out | At the callbacks (two, or eight at once) and at the minute's pass | Attached again |
|---|---|---|
| what a purchase grants | `pending`; the gateway is never asked to verify, only looked at by the pass; the paid purchase stays open, nothing is granted, no new one begins (503) | settled once, granted once; the second callback and eight at once add nothing |
| the wallet | the same for a charge | credited once |

Not paid and cancelled ones expire at the pass meanwhile; another amount and another order are refused once it is attached. The kind that is still attached goes on as ever. **The rule is seen to fail on the head before:** with `599a834e7` the gateway was asked to verify, by the callback and by the pass, though nothing could be granted.

A site of karb always attaches both. So both programs carry one local change (`detach.py`, never pushed) by which one can be left out: `599a834e7` with it is `beceb6b7…`, `ad3676332` with it `9d20e053…`.

## What is asked

A wallet's charge and a plan's purchase, each time both; the gateway is a stand-in on the same machine that speaks as Zibal does. No key, no address outside, no money, all data invented.

| Asked | What stands afterwards, in both programs |
|---|---|
| paid, the callback three times more, once claiming failure | credited or granted once; the later ones say `ok` |
| not paid, though the address says success | nothing; paid after all, and called again: once |
| eight callbacks at the same moment | once |
| one customer's two payments at the same moment | both, end to end, no day lost |
| fourteen unknown ones: no number, letters, too long, a quote, another's name | `unknown`, nothing written |
| the gateway silent, 500, 503, 401, 404, not JSON, an unknown code | `pending`; well again: once. Nothing begins meanwhile (503) |
| another amount or another order | `mismatch`, nothing given, and closed: a right answer afterwards does not open it |
| after the plan became dearer, cheaper, shorter, longer, was renamed, moved, withdrawn | what was bought at that price and for those days |
| after the account was erased | the purchase is granted to the account that is gone |
| given back whole, in part, too much, twice; by a writer | once, never above the price; a writer 403 |
| a feature paid from the wallet, a wrong price, six at once | once |
| nine left open and nobody comes back; the pass every minute | paid: settled; not paid, cancelled, unknown: expired; silent: asked again at the next pass |

## Two things to know; both are the same before the change

- **A payment sends no message.** The box of messages stays empty throughout, though the owner's chat is set: neither owner nor payer hears of a payment, one that did not match included.
- **After a purchase was given back,** opening the gateway's address once more still says that the payment was confirmed and the purchase is active; the receipt under it says it was given back.

## Not asked

ZarinPal · the real gateway · a program stopped in the middle of a settlement · a site with no gateway · a payment left open for days with nothing attached, until the gateway gives the money back by itself · a purchase paid at the very end of a plan.

## Again

```
scripts/by-use <old> <new> --config=docs/operations/by-use/pay/site.toml --features=leads,shop,studio,cad \
    --dashboard=none -- python3 docs/operations/by-use/pay/pay.py
```

For `unattached.py`, first `detach.py <checkout>` and a local commit on each side; then the same call with it in place of `pay.py`. About three minutes each, most of it waiting for the pass that runs each minute.
