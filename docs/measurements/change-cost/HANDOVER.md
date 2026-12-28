# Where this measurement stands (28 December 2026)

- **Done:** the trial, T3 and A1 on both sides (`results.md`): a new module had to be made known in 33 places outside itself before and in 34 on `dev` b812767b8, 30 of them the same; the 34 files outside a new module that must know it (`A1-ties.md`).
- **Running:** nothing.
- **Next, by session 5's change of plan:** A1 and T1 only, two agents a side, after = tree 08924f46 (commit 5c00a525). That is seven more runs. **They wait for the founder's word,** because the founder was told the trial would stop after four runs and ask before spending more.
- Two times are reported from now on: until the module's own tests are green, and until everything is.
- **Raw records of the runs are not in git:** they hold the session's own instructions and account data. The counts drawn from them are; the records stay on this session's machine. Session 7 gets them only if the founder says how.
- Messages from this session to 5 and 13 are refused by the server, so everything goes through this branch.
- **Found on the way, not repaired here:** the inbox's «review» links lack `/admin` (`web/dashboard/src/routes/inbox/+page.svelte`), so they lead outside the dashboard. On `dev` too, by reading the code.
- **Asked by session 5 on 28 December: A1 on `train/v0.18.36` first.** Prepared (tree, build, full check of the untouched tree), and what is expected is written down before the run (`A1-train-expected.md`). The run itself is one of those that wait for the founder's word.
- **The tree is 9ca369a1, not 5e24f4c14.** The full check of the untouched 5e24f4c14 was red in one place, clippy in `crates/core/tests/architecture.rs`; everything else, all tests included, was green. The next commit on the train repairs exactly that and changes nothing else; clippy and that test are green on it.
- **Session 5 said "go" for this run on 28 December. It has not been started:** the question about spending was put to the founder, and only the founder can answer it. Everything is ready; it takes about an hour from the founder's yes. Until then the reasons and the pieces are in `A1-train-expected.md`, as a reading, not a measurement: session 3 should not take its numbers for the result.
