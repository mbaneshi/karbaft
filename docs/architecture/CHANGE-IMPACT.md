# What a change cost, and what the next one is spared

**Measured, no decision.** The founder's question for every change: "Will this make the next module, industry and customer easier and cheaper to support?"

**Who fills in the next column:** whoever merges a row of [`LEAVES.md`](LEAVES.md), in the same pull request, with the commands below.

Counted on 30 December 2026. None of the five was in `dev` (`52a085423`) then; the Shop is unfinished. A column is the difference between its two commits and nothing else. Redirects stands on Leads, so its column starts where Leads ends.

| Question | Cmd | Leads without SQL | Redirects without SQL (second on the same way) | Offers | Shop (unfinished) | Built-in parts |
|---|---|---|---|---|---|---|
| From (`B`) | | `52a085423` | `f792fc0ee` | `697f955c2` | `74aa320a2` | `52a085423` |
| To (`H`) | | `f792fc0ee` | `c8dc4bd03` | `d7d43035a` | `7ec3d4df1` | `26a56827f` |
| Kernel lines | 1 | +406 −11 | +111 −30 | +197 −33 | +39 −1 | +240 −249 |
| Names in `core::sdk` | 2 | 103 → 106 | 106 → 106 | 103 → 107 (6 new, 2 gone) | 103 → 104 | 103 → 103 |
| Ways to register | 2 | 17 → 17 | 17 → 17 | 17 → 18 | 17 → 17 | 17 → 17 |
| Server lines | 1 | 0 | 0 | +150 −185 | +82 −139 | +127 −170 |
| Server lines that name a module | 2 | 124 → 124 | 124 → 124 | 124 → 123 | 124 → 114 | 124 → 124 |
| Raw queries in modules | 2 | 370 → 363 | 363 → 362 | 370 → 370 | 372 → 368 | 370 → 370 |
| SQLite-only queries in modules | 2 | 493 → 491 | 491 → 491 | 493 → 493 | 497 → 497 | 493 → 493 |
| Storage types in modules | 2 | 302 → 292 | 292 → 285 | 302 → 302 | 304 → 302 | 302 → 302 |
| `.conn()` in all modules | 3 | 438 → 431 | 431 → 431 | 438 → 438 | 441 → 443 | 438 → 438 |
| `.conn()` in its own module | 3 | 17 → 10 | 0 → 0 | 171 → 171 (`crm`) | 42 → 44 | no module of its own |
| Files touched | 4 | 24 | 15 | 23 | 27 | 57 |
| Other modules touched | 4 | none | `leads` | none | `appointments` | none |
| Wiring by hand: `modules/all` | 1 | 0 | +2 −1 | 0 | 0 | 0 |
| Wiring by hand: `app.rs` | 1 | 0 | 0 | +2 −1 | 0 | +59 −15 |
| Wiring by hand: build list (`Cargo.toml`) | 1 | 0 | 0 | 0 | 0 | 0 |
| Tests added, taken away | 5 | 12, 0 | 3, 0 | 7, 0 | 10, 3 | 9, 0 |
| Dashboard lines changed | 1 | 0 | 0 | 0 | 0 | 0 |
| Dashboard lines in its own folder at `H` | 6 | 58 | 45 | unknown: shares `sales` | 3,988 | no module of its own |

## What the next one is spared

1. Shown once: Redirects came after Leads with no new SDK name, no new way to register and no server line, because it used `Find`, `Records` and `RecordHook`, which were there; the kernel still grew by 81 lines net for it (a hook that reads its own records, a read for public pages, typed rows).
2. Those additions are there for a third module, but whether it needs more is not known until one is measured; for Offers, Shop and the built-in parts there is no second user yet, so what they spare is unknown.
3. Unknown for a new industry, a new customer and a new module's dashboard: all five rework code that was already there, and none changed a dashboard line.

## The commands

`B` and `H` are the two commits of a column.

```bash
# 1. lines added and taken away; PATHS is one of: crates/core/src, crates/server/src,
#    crates/modules/all, crates/server/src/app.rs, '*Cargo.toml', web
git diff --numstat $B $H -- PATHS | awk '{a+=$1; d+=$2} END {print "+" a+0, "-" d+0}'

# 2. once with B and once with H checked out: SDK_NAMES, WAYS_TO_REGISTER,
#    SERVER_TO_MODULE_LINES, MODULE_RAW_QUERIES, SQLITE_ONLY, SQLITE_TYPES
cargo test -p karb-core --test debt_guard print_the_counts -- --nocapture

# 3. lines per module, once for B and once for H
git grep '\.conn()' $H -- ':(glob)crates/modules/*/src/**' | grep -v tests.rs | cut -d/ -f3 | sort | uniq -c

# 4. files, then the module folders among them (`all` is the wiring)
git diff --name-only $B $H | wc -l
git diff --name-only $B $H -- crates/modules | cut -d/ -f3 | sort -u

# 5. tests added; with '^-' in place of '^\+', tests taken away
git diff $B $H -- crates | grep -cE '^\+\s*#\[(tokio::)?test'

# 6. MODULE is leads, redirects or shop
git ls-tree -r --name-only $H web/dashboard/src/routes/MODULE | while read -r f; do git show "$H:$f"; done | wc -l
```

## What the numbers do not say

- Lines include comments and blank lines. A moved test counts as one added and one taken away.
- Command 2 counts names, not methods: Redirects added methods to names that were there, and the count does not see them.
- Command 2 counts all modules together. `.conn()` is one way to take the connection; a function that is handed one shows in the storage types instead.
- The Shop's two new `.conn()` lines are in the unfinished head.
