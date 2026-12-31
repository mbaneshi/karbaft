# The row Members and plans: what stays, what goes, what is missing

31 December 2026, names read on the work for `train/2`. **Nothing is moved, nothing was tried.** 3,297 lines here, six files.

Two things live in the row: **who the customer is** (stays) and **what is sold to them** (can leave as a program).

| Where | Stays | Goes | Needs a door |
|---|---|---|---|
| `core/end_user.rs` | codes, sessions, `actor`, `normalize*`, `get`, `export`, `erase`, `sweep`, `phone_hint` | `list`, `count` (the dashboard's reading) | a reading command for the two |
| `server/end_users.rs` | `EndUsers`, the cookie, `Subject`, `MaybeSubject`, `MemberSubjects`, `erase_account` | the `/u/*` pages and their words | **an answer that sets or clears the session cookie**; a download for `export`; a command that sends the code (it waits on the SMS provider) |
| `core/plans.rs` | nothing that names a plan | `Plan`, `Purchase`, `Entitlement*`, their reads, `checkout`, `SavePlan`, `RefundPurchase` | **what a paid intent grants**: `payment.rs` calls `grant_tx` inside its own transaction; a program needs a hook there |
| `server/plans.rs` | nothing | `/plans`, buy, receipt; `SubjectSource` and `NoSubjects` are no longer needed (`Who::Member`) | **a page for a signed-in customer** (the receipt); today a page is for anyone |
| `server/api/plans.rs`, `api/end_users.rs` | nothing | the six dashboard doors | reading commands with `before`/`limit` |
| the money and date words in `server/plans.rs` | | to `karb-words` | nothing |

**Who calls into the row from outside:** `app.rs` (routes, wiring), `app_mounts.rs` (`MaybeSubject`), `storage` (`MemberSubjects`), `pay.rs` (`purchase_for_intent`, `receipt_path`), `addresses.rs` (`Subject`), `retention.rs` (`sweep`), `payment.rs` (`grant_tx`). No module calls it.

**Order:** the payment hook first (it decides whether plans can leave at all), then the reading commands, then the cookie answer and the member page.

**Not sure of:** whether selling plans is a feature a site switches on (a module) or is on every site (a shared program), and what `entitlements` becomes for a module that asks "has this customer paid".
