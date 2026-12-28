# Second run: claude/built-in-parts (f0e8a141b)

**Result: it passes. Nothing is lost, doubled or refused on the way there and back.** It does not merge into today's `dev` by itself: `crates/core/tests/architecture.rs` and `docs/architecture/LEAVES.md` conflict.

Run on the head as given (base 39a3de54a), not on the joined tree. Invented data only.

## 1. The parts it touches

`karb-core` whole and `karb-server` whole (it holds `command_list`, `inbound_work`, `entities_api`, the modules page and the packs):

| Build | Passed | Failed | Ignored |
|---|---|---|---|
| without features | 2,634 | 0 | 4 |
| leads only | 2,722 | 0 | 4 |
| all features (mcp, charges, content, channels) | 3,269 | 0 | 4 |

Not run here: the other crates, clippy, the browser parts.

## 2. There and back

Throwaway sites from the `mobile-shop` pack with its demo rows, the real program of each version on one database, signed in, over HTTP. No database migration differs between v0.18.35, v0.18.49 and this head.

| Path | What happened |
|---|---|
| new by this build, then v0.18.49 | no `site` row; v0.18.49 treats `site` as on and writes the row (on) itself, with one module event |
| new by this build, then v0.18.35 | the same |
| then this build again, then v0.18.49, then this build | the row stays as it was; no content row gone or added; no module row or event added by a start |
| new by v0.18.49 (with the row), this build, v0.18.49, this build | the same; `faq` switched off and on under each writes its own two events and nothing else |
| new by this build, v0.18.35 switches `faq`, this build | the same |
| `modules.set_enabled` on `site` under this build | refused, `module.unknown` (404), both ways |

119 commands in every state where `site` is on.

## The case F named: v0.18.49 with `site` enabled = 0

**Confirmed, with one precision: the public pages were never hidden.**

| | v0.18.49, site on | v0.18.49, site off | this build, row says off | v0.18.49 again |
|---|---|---|---|---|
| public `/`, `/about`, `/contact`, `/blog`, `/sitemap.xml` | 200 | 200 | 200 | 200 |
| signed in: pages, posts, saved pieces (`/v1/entities/…`) | 200 (4, 3, 0) | 404 | 200 (4, 3, 0) | 404 |
| commands | 119 | 105 (14 editing commands gone) | 119 | 105 |

So installing this build on such a site gives the owner back the signed-in pages and posts and the editing commands. Visitors see no change. The row is left as it was (off), and rolling back switches them off again. The modules page never showed `site`, so only a direct command could have switched it off.

## 3. Faults of my own

| Fault | Seen |
|---|---|
| the events part given as a module | red: 2 tests |
| `site` given as a module | red: 188 tests |
| a module says `built_in` in its manifest | red: the start is refused |
| the part's command missing | red: 11 tests |
| a set of `site` commands missing | red: 6 tests |

Further faults in the kernel's switch-off protection were planted; their result goes to session 5 directly.

Handover: docs/operations/2026-12-28-second-run-built-in-parts.md | for: 5, modular, F | stands: f0e8a141b passes in three builds and there-and-back; faults above seen; left: resolve the two conflicts with dev, then merge
