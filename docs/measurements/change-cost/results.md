# What does a change cost? Results

Before = `v0.18.35`, after = `dev` at b812767b8. One run per cell unless said otherwise: one run shows whether the method works, not which side is cheaper.

## T3, one more entry in a table (trial run)

| | before | after |
|---|---|---|
| hidden acceptance test | passed | passed |
| **places to know (the rule as fixed)** | **24** | **70** |
| of those, pictures and `demo.json` files taken by a wildcard | 1 | 45 |
| places without those (added after seeing the result, not the rule) | 23 | 25 |
| files changed | 4 | 8 |
| lines added / removed | 16 / 1 | 29 / 4 |
| minutes until green | 20.2 | 21.8 |
| of those, the full check | 18.3 | 16.8 |

What it says:

- By the fixed rule the new version is almost three times dearer. That is written here as it came out. It does not come from the code: the files the task needs are the same four on both sides. The second agent also made the pack's preview picture and corrected a guide, which the first one named and left undone.
- So a single run measures the agent's thoroughness at least as much as the code. In a task this small it hides any difference.
- Minutes: nine tenths are the full check, whose length has nothing to do with the task.

## A1, a new module (trial run)

| | before | after |
|---|---|---|
| hidden acceptance test, 21 lines | passed | passed |
| **places to know (the rule)** | **137** | **227** |
| of those, only opened | 92 | 180 |
| files changed | 45 | 47 |
| **of them outside the module** | **33** | **34** |
| lines added / removed | 1,088 / 33 | 1,183 / 33 |
| minutes until the module's own Rust tests were green | 8 | 9 |
| minutes until the dashboard's tests were green as well | 31 | 24 |
| minutes until everything was green | 69 | 64 |

What it says:

- **The ties are the same.** 30 of the files outside the module are the same on both sides. A new module had to be made known in 33 places before and in 34 on `dev` b812767b8. This is the steadiest reading of the trial: it hardly depends on the agent.
- Only before: `inbox_api.rs`, `portuguese-baseline.json`, `inbox/page.test.ts` (the last one belongs to a mistake the agent repaired on the way). Only after: `KERNEL.md`, `boundary_ratchet.json`, `role_reads.rs`, `messages/index.ts`. The baseline is new since the refactoring: one more place to know.
- By the fixed rule the new version is dearer again, by two thirds. How much an agent reads before it starts differs from agent to agent, as T3 showed; one run a side cannot say whether this is the code. It must not be read as "unchanged" either.
- Minutes to the end are near each other (69 and 64), and most of them are two full checks a side.
- `dev` b812767b8 does not hold the kernel moves nor the repaired module ties (tree 08924f46). This says nothing about them.

## A1 once more, on `dev` 2d894e94a (v0.18.40)

One run, 28 December 2026, same brief, same full check. Expected before the run: 20 to 26 files outside the module, most likely 22 (`A1-v0.18.40-expected.md`).

| | v0.18.35 | `dev` b812767b8 | v0.18.40 |
|---|---|---|---|
| hidden acceptance test, 21 lines | passed | passed | passed |
| files changed | 45 | 47 | 37 |
| **of them outside the module** | **33** | **34** | **18** |
| lines added / removed | 1,088 / 33 | 1,183 / 33 | 1,176 / 15 |
| minutes until the module's own Rust tests were green | 8 | 9 | 8 |
| minutes until everything was green | 69 | 64 | 37 |

- **34 to 18, but not all of it is the code. Read it as "about 21".** 21 files went away and 5 came:
  - **14 because of the code:** the texts (17 to 30 in `A1-ties.md`), as the reading had said. A module now brings its texts, lessons and names in its own folder, in three languages.
  - **3 because of this agent's choice:** it left the inbox card without an approve button of its own (`inbox/logic.ts` and `inbox.test.ts`; `INLINE_APPROVE` is still there), and gave `role_reads.rs` no sample. Nothing went red.
  - **2 were only comments** (`menu.ts`, `inbox/+page.svelte`).
  - **2 I can't assign without a second run:** `messages/index.ts` (the module's own error) and `modules.test.ts`.
- **The 5 that came** are no program code: a guard's numbers (`debt_guard.rs`), two lists of names (`names.txt`, `module-entities.json`), and the list of stored shapes with its page.
- The time to the end is not comparable: this run did one full check, the two before it two each, and the machine was not equally busy.
- "Places to know" is left out: with one run it measures the reader (see below). One run a version also means 18 can be a file or two off.

**The 18, why each was touched, and which running piece takes the reason away**

| File | Why | What takes it away |
|---|---|---|
| `Cargo.lock` | written by cargo | nothing; generated |
| `crates/modules/all/Cargo.toml`, `crates/modules/all/src/lib.rs` | the list of modules | nothing; one list must exist |
| `crates/server/Cargo.toml` | the same list a second time | nobody yet |
| `crates/server/src/readiness.rs` | what a sold module still lacks is a list in the server | the owner's-work door (`first_missing`), `refactor/owner-work-train` |
| `crates/server/tests/entitlement.rs` | the test for that | the same |
| `crates/server/tests/h0_safety.rs`, `home_export.rs` | what a visitor sees, what is exported: said per record in a server test | nobody yet; the record could say it itself |
| `crates/server/tests/kernel_invariants.rs` | a sample row and a sample call | nobody yet; the module could bring its sample |
| `crates/server/tests/pack_demo.rs` | the modules a demo leaves empty | nobody yet |
| `crates/core/tests/debt_guard.rs`, `crates/server/tests/boundary_ratchet.json` | the module wrote raw queries of its own: 387 to 389, 495 to 497 | `module-db`: a read by a condition, and a field that only the program sets |
| `crates/server/tests/names.txt`, `web/dashboard/src/lib/messages/fixtures/module-entities.json` | new names, written by a test | nothing; that is their purpose |
| `crates/server/tests/shapes_allowed.txt`, `docs/architecture/STORED_SHAPES.md` | a new record the older version cannot read | nobody yet; a new module's own table should not need a line |
| `KERNEL.md` | "fourteen modules" becomes "fifteen", by hand | nobody yet; a count that a test could write |
| `docs/architecture/SYSTEM_MAP.md` | written by a test | nothing; generated |

**Worth knowing beside the number**

- A new module still raises two guards that may only fall. It is not carelessness: reading "late and not back" and locking one field have no door, so the module wrote SQL.
- The rule "a new shape is read one version before it is written" cannot be met by a new module in the default build. The agent listed it as a gap and said so. The rule needs a sentence for that case.

## A1 a third time, on v0.18.44 with `claude/modules-come-out`

One run, 28 December 2026, same brief and full check. The tree is 1b22c912f of that branch. Expected before the run: 19 to 22 files outside the module, most likely 20 (`A1-v0.18.44-expected.md`).

| | v0.18.35 | `dev` b812767b8 | v0.18.40 | v0.18.44 |
|---|---|---|---|---|
| hidden acceptance test, 21 lines | passed | passed | passed | passed |
| files changed | 45 | 47 | 37 | 38 |
| **of them outside the module** | **33** | **34** | **18** | **20** |
| lines added / removed | 1,088 / 33 | 1,183 / 33 | 1,176 / 15 | 1,117 / 22 |
| minutes until the module's own Rust tests were green | 8 | 9 | 8 | 7 |
| minutes until everything was green | 69 | 64 | 37 | 46 |

- **No gain since v0.18.40, as expected.** All 18 files of that run are in this one, for the same reasons. The table of the 18 above still says what would take each away.
- **Two came:**
  - `crates/server/tests/names_list.rs`: **caused by `claude/modules-come-out`.** That test may run only in a full build, and the branch wrote the full build out as a list of modules, so a new module has to be added to it. `feature = "default"` in place of the list says the same and never needs a new line; tried here: 4 tests in the full build, none in a build without `licenses` and the others, as now. Not in the branch, because it was accepted without it. A small follow-up.
  - `crates/server/tests/inbox_api.rs`: this agent's choice, a test of its own that nothing asked for.
- So the code asks for 19, one more than before, and that one can go again.
- The module again raised two guards that may only fall (375 to 377, 493 to 497): reading what is late and locking one field still need SQL of its own. `claude/find-and-records` is meant for the first; nobody has the second yet.
- The minutes to the end say little: other builds ran on the machine during this run, and its prepared programs were deleted before the start. One full check, 24 minutes.
- One run a version: a file or two either way means nothing.

## Does the method hold?

- The hidden tests do: all five runs passed, and none had to be repaired after a run.
- **Files changed outside the place where the change belongs** holds: almost the same list from two agents that knew nothing of each other.
- **Places to know, counted from the record, does not hold with one run a side.** It measures the reader more than the code, and its script had to be repaired twice on the way.
- No run looked outside its own tree.
