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
