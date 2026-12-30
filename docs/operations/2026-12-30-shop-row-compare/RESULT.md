# The row Shop, `fec5e37ad` against `dev` `54a933235`

**Same in what was asked, but for the agreed step. Two other differences: the signed-in command and module lists carry the new mark, and the delivery check is slower on large sites.**

Made-up data only. `shoprow.py run` on each program: exit code 0 both, 634 observations each. The old program asked twice: exit code 0, 0 differ. `shoprow.py diff old new`: exit code 1, 20 of 634 differ.

| Asked | Result |
|---|---|
| 1. The checklist, to the byte (ids and port replaced): shop on, off, on again, a pack's samples only, the owner's own product, paid without delivery and the reverse, beside booking, a dentist's site; sites in fa, en, pt, each also asked in the three | same |
| 2. The delivery check: the lines | same, at 11, 5,011 and 20,011 lines |
| 3. The public API's description and a key's tool list, to the byte; `x-sample-text` in neither | same, and in neither |
| 4. A build without the shop on a database that had it | 9 differ: `first_product` is gone (old 9 steps, new 8); the rest the same |
| 5. A pack applied twice (output, checklist, check) | same |
| From v0.18.52 with a half-done checklist, to this program, back, and again | each program starts with exactly what the one before left |

## The two other differences

- **11 observations:** signed-in `/v1/commands` and `/v1/modules` now hold `x-sample-text` on `location`, `provider`, `service`, `shop_category`, `shop_product` (schemas named `object` among them). With the mark taken out, the bytes are equal.
- **Time of the check** (median of 7, the whole `pack apply` with its start):

| Extra products | Old | New |
|---|---|---|
| 0 | 0.31 s | 0.33 s |
| 5,000 | 0.54 s | 0.94 s |
| 20,000 | 1.21 s | 2.81 s |

It grows in a straight line, a little more than twice as steep.

Not asked here: the morning brief.

Handover: docs/operations/2026-12-30-shop-row-compare/RESULT.md | for: 5, contract-crate, F | run: python3 shoprow.py diff old-54a933235.json new.json
