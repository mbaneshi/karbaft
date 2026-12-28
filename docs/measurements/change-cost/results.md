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

## Does the method hold?

- The hidden tests do: all four runs passed, and none had to be repaired after a run.
- **Files changed outside the place where the change belongs** holds: almost the same list from two agents that knew nothing of each other.
- **Places to know, counted from the record, does not hold with one run a side.** It measures the reader more than the code, and its script had to be repaired twice on the way.
- No run looked outside its own tree.
