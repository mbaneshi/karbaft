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

## A1, a new module (trial run, after side only so far)

| | after |
|---|---|
| hidden acceptance test | passed, all 21 lines |
| places to know | 227 |
| files changed | 47, of them 34 outside the module (`A1-ties.md`) |
| lines added / removed | 1,183 / 33 |
| minutes until the module's own Rust tests were green | 9 |
| minutes until the dashboard's tests were green as well | 24 |
| minutes until everything was green | 64 |

Between minute 24 and 64 lie two full checks and what the first of them found.
