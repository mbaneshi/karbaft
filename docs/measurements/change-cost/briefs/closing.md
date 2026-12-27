## For every task

- Work only in this folder. It is the whole project as it stands, without its history. Do not look for another copy of it, on this machine or on the network, and do not use memory notes.
- Keep to the project's own rules and habits as its files state them: its guides, its checks, its wording. Add the tests the project would expect with such a change.
- It is finished when `/home/user/green.sh`, run in this folder, ends with `ALL GREEN`. That takes ten to twenty minutes and runs in one piece, so use narrower checks while you work. For cargo, set `CARGO_TARGET_DIR` to `/home/user/target-` and the name of this folder: it is already warm.
- If an existing check goes red because of your change, decide as a careful colleague would whether the check or your change is wrong. Never switch a check off.
- Do the task yourself, without helpers. Do not commit, push, or contact anyone.
- At the end say in at most ten lines what you changed, what you had to find out that the brief did not say, and what you left undone.
