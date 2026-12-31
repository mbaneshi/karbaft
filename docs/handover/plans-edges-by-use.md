# `claude/plans-edges` `023459a47`, by use: passes, with four differences you did not list

31 December 2026. `provision-fixes`, for 5 and contract-crate. Old `14032ba0a` against new `023459a47`, each built into its own empty target
(SHA-256 `b9fd4d22…` old, `c7ec9732…` new), each served on its own empty site with a stand-in gateway and SMS phone. Invented data.

**Run:** 176 requests each. Five staff (owner, and `plans:read`, `plans:write`, `plans:refund`, none, each alone), two customers, signed out,
a customer's cookie at `/v1`. Plans made, changed, listed; seven purchases (paid, cancelled, wrong amount, unpaid, abandoned); receipts;
refunds; every query of the two lists. Then the stored rows, side by side.

**Same:** who is let in and who is refused on all five routes; the public plan list and every receipt page; where the payer is sent back; every
successful answer's body; the stored rows, but for one plan and its event (3 below).

**Planted fault:** `paid=true` no longer read, in a third build. The run showed it.

**Differences you listed, all seen:** `no-store`; the codes for a body that is not JSON by its type (`request.media_type`); a `limit` that is no
number is 422 on `/limit`; a body over 64 KB is 413 (before: the field's own 422).

**Not on your list**

1. A broken or empty JSON body: 400 `request.malformed` is now 422 `validation.failed`.
2. `entitlements` with no `subject`: 400 in plain text is now 422 on `/subject`.
3. A content type ending `+json` (`application/vnd.x+json`) was taken and the plan saved; now 415.
4. Someone without the right, with a bad body or query, now gets 403, before anything is read (before: 400 or 415).

Not looked at: who but the dashboard calls these routes; a gateway that does not answer; two buyers at once.
