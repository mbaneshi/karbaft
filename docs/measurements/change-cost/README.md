# What does a change cost? How section 1 is run

The plan is `../2026-12-27-before-and-after-plan.md`. This folder holds what it asks to have fixed before the first run: nine briefs (`briefs/`), a hidden acceptance test for each (`tests/`), the full check that decides "green" (`green.sh`) and the script that counts (`count.py`). Results come later, in `results.md`.

- **Sides.** `v0.18.35` and `dev` at b812767b8, each an export by `git archive`, with a folder name that does not say which side it is and one commit named `start`. T3 starts after `prep-t3.py`. Both keep their own warm build folder and are set back between runs.
- **Who does it.** A fresh agent for each task and side, same model and settings, one at a time because the machine is shared and minutes count. Its whole order is: the folder, the brief, `briefs/closing.md`.
- **What it can see.** The agents work in the same container, so nothing keeps them away from the other tree or from this folder but the order not to look. `count.py` lists every path outside its tree that a run touched (`outside`); a run that read the other side, the tests or the plan is thrown away and shown as such.
- **Finished** means: the acceptance test passes on the tree the agent left, after `green.sh` said `ALL GREEN`. The one who wrote the test runs it.
- **Counted** by `count.py` from the run's own record: `places` (files changed plus files opened, each once), files and lines, minutes until green.
- **If an acceptance test turns out to be wrong itself,** it is repaired in a commit that says so, and both sides are judged again by the repaired one.

Checked before the first run: on both untouched programs every test fails, on the same lines and for the reason its brief names (T1 8 lines, T2 10, T3 4, T4 11, T5 9, H1 11, H2 49, A1 8 and then a missing file, A2 12).

Known weakness: the briefs and tests were written by a session that wrote part of the new code. They were written from the old tag, but the choice of what a brief says is still that session's. No test has yet been seen to pass, because nobody has done the tasks; the test of a task may be stricter than its brief. The first runs, T3 and A1, are the trial of that.

## Changes after the first commit of this folder

- After the first run (T3, before) and before any run on the other side: `count.py` counted every file a search with a wildcard matched as opened, and started the clock at an entry older than the run. Both repaired; that run is counted again by the repaired script. Minutes spent in the full check are now shown apart, because they are the same work for every task.
- The starting point of T3 also holds the pack's lines in `packs_v2.txt`, written by the test itself on each side. Without them the tree would start red for a reason that is not the task.
- On this machine both sides build without debug data (`[profile.dev] debug = 0`).
- Both untouched trees were checked in full first: 4,571 tests pass before and 4,757 after; red were only the looks table, the form's list of packs and that reference file, all because of the new pack.
- After A1 on the after side and before A1 on the before side: `count.py` counted files named in `wc` as opened, although `wc` shows no content. Repaired; A1 went from 397 places to 227, T3 stayed as it was.
