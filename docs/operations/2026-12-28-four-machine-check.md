# The whole check on four machines (plan, 2026-12-28)

Tree `08924f46761075074c267faeef46bf2fba7a303e`, ref `refs/sv/next-bundle-trial-2`.
**Nothing in this plan has been measured on four machines yet.**

## What each machine does

A machine is one cloud session (4 cores, 15 GB of memory, 30 GB free). Run these in its checkout of
the repository, with its own number for N. The work folder must stay between the two runs.

```bash
git fetch origin claude/trusting-cray-sgnwz2 && git worktree add --detach "$HOME/check-scripts" FETCH_HEAD
```

```bash
"$HOME/check-scripts/scripts/check-share" N refs/sv/next-bundle-trial-2 08924f46761075074c267faeef46bf2fba7a303e
```

The first run is COLD (first build included). The same command a second time is the WARM run.
Each takes longer than one foreground command may: start it in the background, and run nothing
else on that machine meanwhile (another cargo stops the check).

| N | Parts (`mac-check --only`) | Cold, calculated | Warm, calculated |
|---|---|---|---|
| 1 | tests-a-d, browser-dashboard | 14 min | 10 min |
| 2 | tests-p-z, tests-unit, tests-doc, without-leads | 12 min | 8 to 9 min |
| 3 | web, release, module-list, cad, cad-module, mcp, all-features | 13 min | 11 to 12 min |
| 4 | fmt, binary, tests-e-o, all four clippy builds, browser-site | 13 min | 8 to 9 min |

All 21 parts, none twice. The time that counts for all four is the slowest machine's.

## What must be there first

check-share looks for these itself and stops with `NOT RUN` and the reason:

- git, node, pnpm, rustup and cargo, cc, pgrep. rustup fetches the pinned Rust version by itself.
- Shares 1 and 4: Docker. It starts `dockerd` when it is root, and fetches the Playwright image
  named in ci.yml (about 1 GB; 25 s here). No browser has to be installed.
- Network: github.com, crates.io, registry.npmjs.org, static.rust-lang.org, mcr.microsoft.com.
- NOT needed: postgres (no test names it), any key or login. `zstd` is only for the deploy
  job, which is not one of the four shares; machine 1's session runs it apart.

## Where the result goes

`$HOME/karb-share/out/run-1` (cold) and `run-2` (warm). Each session copies them to
`check-results/08924f46/share-N/` on its OWN branch and pushes that. The branch must have **no open pull
request**: a push to one would queue jobs on the merge machine. A failed part is pushed too, never
run again until it is green. If a run stops half-way, push what is there and say so.

## The one verdict

In `$HOME/karb-share/tree` of any machine, with the folders of all four:

```bash
"$HOME/check-scripts/scripts/check-verdict" share-1/run-1 share-2/run-1 share-3/run-1 share-4/run-1
```

It refuses a missing part, another tree, another version of mac-check, and a part that failed even
once. All four must use the same commit of the scripts. If `dev` moves on, a machine that starts
later may stop, because the tree must contain the tip of dev.

## From there to about five minutes (calculated unless marked)

Work in one warm pass today: about 2,250 s on one machine (sum of the parts of the 42-minute run,
first build taken out; measured). Divided by 300 s that is 7.5 machines with no loss at all.

| Step | What it gives | |
|---|---|---|
| No first build | 212 s less on a machine that starts with the main tests, 79 s with the build without leads | measured, one run each |
| Dashboard browser suite in three | 394 s becomes about 131 s plus 10 s of preparation, on three machines | 394 measured, rest calculated |
| Session 15: 41 server test programs, not 184 | building our crates 179 s becomes 98 s; running the tests is no faster | measured by session 15 (af1c242f) |
| Main tests cut finer | about 390 s of running: three machines 130 s each, plus the build of 98 s on each | 390 and 98 measured by session 15, split calculated |
| Smallest piece | one test program runs 58 s alone, so no split goes below that | measured |

Together: a warm machine needs about 100 s to build our crates before its first Rust test. With
130 to 150 s of tests after that, **about 4 to 5 minutes is possible on roughly 9 or 10 warm machines**.
With four machines it is not: the work alone is about 9 minutes each. Two things would have to be true that
nobody has tried: that containers can be kept warm (or start from a saved build), and that that many
sessions can run at once. The other feature sets have not been measured with session 15's change.
