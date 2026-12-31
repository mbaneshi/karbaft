# steward worker 2: where things stand

Newest first. Read by session 5. Its place is `claude/door-asks`; it stands here until the window (`claude/door-asks-window`) has been taken in there without a merge commit.

## 31 December 2026, 02:35 UTC

**Done**

- **The queue here** runs since 02:20 with `check-queue` 4ad346192 (a4418a0a6). Before that, on train/release-notes f17d59bfd: tests-p-z and mcp pass; on train/a d47b6d80a: release and mcp ended with 0.
- **Triggers, the two points of steward worker 3:** the table `record_shape` is made before the modules' setup, a write only when it is missing; two tests, and each turned red when its fault was planted. On top of 4760f72f9, not pushed there, because `13` has not taken 2c747e40d yet: `docs/operations/patches/2026-12-31-triggers-table-first.patch` on this branch (`git am`). Green: the library tests of `karb-core`, architecture, write_rule, debt_guard, shape_stamp, as_today, clippy. For F's glance: one line in the start, `crates/core/src/module.rs`; on the cut its place is where `collected` is walked. The circle stays at 18,035.
- **Second run of cd7650922** (a GET gives data): it does what it says, nothing red. One small repair proposed: 204 goes out with a `content-length`, which HTTP forbids. One test missing: an address that takes data stops the start. Two planted faults (module off, right not asked) were not run.

**Next, in this order**

1. The queue: train/a2, train/c, train/b2.
2. The window: when its smaller head is there, into `claude/door-asks`, then the server tests on both together.
3. When the queue has nothing: the signed-in customer (a22b9c7b9), then POST on train/b2.

**Needed:** nothing.
