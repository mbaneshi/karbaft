# KarBaft experience program

**Date:** 2026-12-17 · **Status:** draft for the founder's approval. Items under "Decided" already are.
**Children:** `2026-12-17-theme-engine-design.md`, `2026-12-17-rah-andaz-on-karbaft-design.md` (on the port branch for sample customer 7).

## 1. Intent
Rich public sites, a dashboard as clear as Vercel, Cloudflare or Linear, and the founder's own sites running on KarBaft. Today the engine works; the experience does not yet match it.

## 2. Decided
| Decision | Source |
|---|---|
| The founder's own sites move onto KarBaft on Arvan; this outranks the earlier order | 2026-12-16 |
| Names: **KarBaft**, **کاربافت** | 2026-12-16 |
| Page script budget by tier: 10 / 35 / 100 KB | FD-51 |
| Looks must differ in layout and sections, not only colour | 2026-12-17 |
| The four-design preview is close enough for now | 2026-12-17 |

## 3. Workstreams and order
| # | Workstream | Done when | Depends on |
|---|---|---|---|
| 1 | **Dashboard quality** | Every screen explains itself, the menu follows the owner's tasks, lists are pleasant to work in, a command bar exists | none |
| 2 | **Section contract** (extension) | A module adds a page section with no core edit (ADR 0026, approach C) | none |
| 3 | **Theme engine** | An owner picks a look in the real product | 2 |
| 4 | **Composer** | Drag, reorder, live preview, media picker (desktop first) | 2, 3 |
| 5 | **Own sites, natively** | No site depends on a hand-made copy of its old pages | 3, 4; sample customer 7 also needs the licences module |
| 6 | **Platform** | One site list in the dashboard; our domain or the owner's own | none |
| 7 | **Conversation and agents** | The agent changes pages through the same data, with approval | 4 |
| 8 | **Selling** | The landing page shows real features with live preview | 3 |

**Why 1 first:** it is the founder's sharpest complaint, it needs no engine change, and it sets the quality bar for 4.

### Approaches to the order
| | Order | Trade-off |
|---|---|---|
| **A (recommended)** | Dashboard, then section contract, theme, composer | Visible quality soon; public looks come later |
| B | Theme and composer first | Public sites shine first; the dashboard stays weak for longer |
| C | Everything in parallel | Fast on paper; one founder cannot review it, and seams collide |

## 4. Rules that apply to every workstream
- Persian, RTL, Jalali; WCAG 2.2 AA; keyboard reachable; no foreign asset.
- Visitor pages stay phone first. **Proposed change:** the builder may be desktop first; the phone keeps viewing, approving and small edits.
- Each new idea is an addition: a look, section, effect, pack or module.
- ReUI is a quality reference. Only its MIT parts may be ported; paid parts may not be used in a site builder. Base controls stay Bits UI.
- One description per feature feeds the dashboard help and the landing page.

## 5. Open work outside this program
Draft PR #405 (README) is open. The port branch for sample customer 7 and `docs/theme-engine` are not pushed. The project instructions still state the old order and change with this program. Operational follow-ups are kept outside the repository.

## 6. Open questions
- What the founder means by the "bio cell" concept.
- Whether multilingual changes the order.
- Which industries matter first.
- Whether looks may be tuned token by token.
