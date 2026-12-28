# The feature gate: every feature behind an entitlement

**Status:** accepted by the founder on 2026-12-22 ("Accept gate defaults": every default in section 6 stands). Built since (read in the code at `a76d408cc`, 2026-12-28): the first slice of section 5, joined with #1307 (modules can be paid features). It is `crates/core/src/entitlement.rs` with the table `site_entitlement`, the commands `entitlement.purchase`, `entitlement.grant` and `entitlement.expire`, and the lock and its unlock sheet on the modules screen. Not built: trials and bundles, which have a place in the table and no command. Section 1 describes the program before this. Step 1 of the founder's direction "each feature behind a gate for payment": how far the engine is from it, and the smallest gate. No price is named anywhere; `<price>` and `<days>` are placeholders.

**Box:** 1 (engine: the gate and the site's entitlements), 2 (control room: the operator's grants and the catalogue of what is sold), 3 (the owner's screen).

**Read for this:** `crates/core/src/{plans,wallet,payment,module}.rs`, `crates/core/src/capability/{gate,payments}.rs`, `crates/server/src/{pack,pay,plans}.rs`, `web/dashboard/src/routes/modules`, `crates/server/Cargo.toml`, `deploy/`, `docs/metrics.md`, FD-20, FD-53, on `dev` at `ff1e516`.

## 1. What exists today

| Part | What it is | What it is checked against |
|---|---|---|
| **Plans** (`plan`, `plan_purchase`, `entitlement`; `plans.save`, `plans.refund`, `checkout`, `grant_tx`, `entitlements_for`) | What a business sells to **its own members**: a price, a duration and quotas (`storage_bytes`, `max_file_bytes`, `share_links`). The holder (`subject_id`) is a member of the site. An entitlement always comes from a purchase | The owner's view `GET /v1/plans/entitlements` reads it. It answers "what has this member bought from this business" |
| **Payments** (`payment_intent`; `open_tx`, `start`, `settle`, `reconcile`) | One intent per payment, verified on the server, with two purposes: `topup` and `purchase`. Adapters: Zibal and Zarinpal, one per site; `FakePayments` in tests and the Zibal sandbox | `settle` checks amount and order, then tops up the wallet or grants the member's plan |
| **Wallet** (`wallet`, `wallet_hold`, `ledger_entry`, `wallet_price_list`; `hold`, `capture`, `release`, `topup`) | One prepaid wallet per site (FD-20), an append-only ledger, and a price list the operator sets. A site without a wallet row runs in free mode | Every model call (the AI gate) and stored-file traffic take a hold and capture it at the listed price |
| **Module switch** (`site_modules`; `modules.set_enabled`, permission `modules:write`) | One row per module per site: on or off, with a `reason`. A module with no row is on. At boot a module whose needed capability is missing is switched off with the reason `capability.missing:<cap>`, and comes back by itself when the capability does | The switch is honoured in every surface a module has: its commands, the record API, views, the Daftar, its public pages, its blocks and bindings, its browser apps, its sitemap, its intake permissions and its inbox sources |
| **Build features** | `leads`, `appointments`, `shop`, `licenses`, `journeys`, `redirects`, `seo`, `aliases`, `cad` are cargo features; `faq`, `crm`, `fleet`, `knowledge` are always compiled. Production builds `--no-default-features --features leads` | `pack apply` refuses a pack that lists a module the binary does not carry, which is why `dental-leads` exists beside `dental` (#613) |
| **Control room** | `fleet_customer_site` holds site, host, business, brand, domain and notes | Nothing about what a site has paid for |

So the engine has two of the three things a gate needs: a single per-site switch that every surface already obeys, and a prepaid wallet with a price list and a ledger. The third, **what this site is entitled to**, is the new part. Member plans stay what they are: a business's own product.

## 2. What the gate needs

**Feature.** A stable key for one thing that can be sold: `module:shop`, `module:appointments`, and later finer ones (`shop.checkout`, `ai.agent.followup`). Keys are ids; tier labels (T0 to T8) and bundle names never appear in a check (FD-53).

**Declaring.** Each module names the feature it needs. A module with none is free. In the first slice the key is derived (`module:<id>`), so no manifest changes.

**Entitlement.** The site holds rows of `site_entitlement`:

```
feature     the key
source      plan | purchase | trial | grant
ref         the ledger entry, bundle or operator action that made it
starts_at   expires_at (null: no end)   revoked_at
```

A feature is entitled when at least one row for it has started, has not expired and is not revoked. Two rows for one feature never charge twice: a purchase of a feature already held until a later date is refused or extends it (FD-53: "no entitlement is charged twice").

**Where entitlements come from.**

| Source | Who | How |
|---|---|---|
| `purchase` | the owner | `entitlement.purchase {feature}`: takes `<price>` from the site's wallet at the price-list unit `feature:<key>` for `<days>`, and writes the row in the same transaction as the ledger entry |
| `plan` | the owner | the same, for a bundle: one ledger entry, one row per feature in the bundle |
| `trial` | the engine | once per feature per site, `<days>`, no charge |
| `grant` | the operator | `entitlement.grant {feature, until, note}` from the control room, through the site's API. For our own sites, demos and agreements made outside the product |

Money reaches us through the wallet top-up that exists (FD-20). An unlock is a wallet capture, so there is no second payment path and no new payment purpose.

**Locked, and visible.** `GET /v1/modules` gains, for a module that is not entitled, `locked: {feature, unit, trial_available}`. The dashboard keeps the feature's menu entry and its screen, with a lock and one action:

1. «فعال‌سازی» opens one sheet: what the feature does, `<price>` for `<days>`, the wallet balance.
2. Enough balance: confirm, then `entitlement.purchase`, then the module is on and the screen reloads. Not enough: the sheet's action is the top-up that exists, and it returns to step 1.
3. A trial, where one is left, is the same sheet with one button and no charge.

Unlock is therefore: payment (top-up, if needed), then entitlement, then on.

**Expiry.** A daily Job reads entitlements. `<days>` before the end the owner gets an alert. At the end the module is switched off with the reason `entitlement.expired:<feature>`; its data is kept, and nothing is deleted. Public pages of the feature answer as a module that is off does today. A new entitlement switches it back on by itself, the way a returning capability does. Renewal can be automatic from the wallet when the owner has said so (decision D3).

**Trust.** On our hosts the site's database is ours. On a business's own machine (`onprem`) a grant is a short document signed by the control room's key and checked by the site; the first slice is cloud only and leaves this to its own step.

## 3. Where the check lives

**One place: the module switch.** A module that is not entitled is a module that is off, with a reason. Every surface listed in section 1 already asks the switch, so none of them changes, and a feature cannot be reachable through a door that forgot to ask.

Concretely, `ModuleRegistry` gets one port, `Entitlements` (`fn entitled(&self, module: &str) -> Entitled`), asked in three places that exist:

1. `set_enabled(module, true)`: refused with a new error, `EntitlementMissing {feature}`, beside `CapabilityMissing`.
2. Boot: a module on without an entitlement is switched off with `entitlement.expired:<feature>` or `entitlement.missing:<feature>`; one that was switched off for that reason and is now entitled is switched on. This is the code path `capability.missing` takes.
3. The daily Job, and immediately after `entitlement.purchase` and `entitlement.grant`.

`list()` returns the lock. A module with no row stops meaning "on" for a gated module: the gate decides.

**Is it a kernel change? Yes, a small one.** It needs the founder's `core-change` label.

| File | Change |
|---|---|
| `crates/core/src/module.rs` | the `Entitlements` port; the three call sites; `locked` in `list()`; the two reasons |
| `crates/core/src/command.rs` | the `EntitlementMissing` error and its problem type |
| `crates/core/src/entitlement.rs` (new) | `site_entitlement`, `entitlement.purchase`, `entitlement.grant`, `entitlement.revoke`, the wallet capture, the expiry Job |
| `crates/core/migrations/<new>.sql` | the table |
| `crates/core/line-budget/<claim>.txt` | the size claim |
| `crates/server/src/app.rs`, `api/modules.rs` | wiring; the unit names in the price list |
| `crates/modules/fleet` | the operator's grant, and what each customer site holds |
| `web/dashboard/src/routes/modules`, the menu | the lock and the unlock sheet |

Finer features later (`shop.checkout` inside a module that is on) use the same port from a command's policy; that is a second step and not needed for the first slice.

## 4. One binary that carries every module

For the gate to decide, the binary must carry what it gates.

1. **Build.** Production builds with the default features (`deploy/Dockerfile`, `deploy/deploy.sh`, `justfile`, the release workflow). The cargo features stay for development and for a build that must leave a module out by agreement.
2. **Default state.** A new site starts with gated modules off and locked. A pack that lists `appointments` on a site without the entitlement is applied with that module locked, and says so in its plan (`= module appointments (locked)`), so `dental` applies everywhere and `dental-leads` is no longer needed (#613).
3. **Intake.** A module that is off registers no visitor permission and no public page, which the switch already guarantees. The release gate for personal data (`deploy/README.md`) is restated in terms of the switch.
4. **Sites that exist.** One migration step per site grants (`source = grant`, no end) every module that is on today, so nothing a customer uses is switched off by the change.

**Cost in memory.** `docs/metrics.md` has no controlled pair. The two nearest rows, both release builds on the same laptop one day apart, are: `leads` only, 41.5 MB binary (2026-12-17), and default features, 46.8 MB binary, 34.9 MB idle (2026-12-18). Production on 2026-12-13 measured 32.1 MB idle with a 43.7 MB `leads` binary and live data. The binary grows by about 5 MB; the idle cost per site is not yet known and is the first thing the slice measures, on arvan-box, same data, both builds, against the unit's `MemoryMax=96M`.

## 5. The smallest first slice

One locked feature on a scratch site, unlocked by a test payment, end to end.

1. A scratch site on arvan-box built with default features; `shop` is the gated module, everything else as today.
2. The kernel part of section 3 for module-level features only: the port, the table, `entitlement.purchase`, `entitlement.grant`, the expiry Job, the lock in `list()`.
3. The price list gains the unit `feature:module:shop` at a test `<price>` for `<days>`.
4. The modules screen shows «فروشگاه» locked, with the unlock sheet.
5. The run, as an automated test with `FakePayments` and once by hand with the Zibal sandbox: the owner opens the shop screen and sees the lock; tops up the wallet with a test payment; confirms the unlock; the ledger shows one capture, `site_entitlement` one row, and the shop's screens and public pages answer. The clock is moved past the end: the alert was sent, the module is off with `entitlement.expired:module:shop`, the products are still in the database, and a renewal brings the pages back.
6. Measured and written to `docs/metrics.md`: idle memory of the site with both builds.

Not in the slice: bundles, trials, automatic renewal, the operator's screen in the control room (the grant is a command), finer features, `onprem` signing, any real price.

## 6. Decisions (the founder accepted every default on 2026-12-22)

| # | Question | Options, default first |
|---|---|---|
| D1 | The grain of the first gate | **(a)** one feature per module, finer features later through the same port. (b) finer features from the start |
| D2 | How an unlock is paid | **(a)** from the site's prepaid wallet, at a unit in the operator's price list; top-up is the only payment. (b) its own gateway payment per feature |
| D3 | At the end of an entitlement | **(a)** an alert `<days>` before, then the feature is off and its data kept; renewal from the wallet only if the owner switched it on. (b) a grace period of `<days>` with the feature still on. (c) automatic renewal by default |
| D4 | The production binary | **(a)** carries every module once the slice has measured the memory per site and it fits `MemoryMax`. (b) stays `leads` only, and the gate covers only what that binary carries |
| D5 | Entitlements without payment | **(a)** the operator may grant any feature to any site with a note, and each feature has one trial of `<days>` per site. (b) operator grants only, no trials. (c) trials only |
