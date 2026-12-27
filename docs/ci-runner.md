# CI runner (optional, faster CI)

CI runs on GitHub's shared `ubuntu-latest` machines. The repository is private since
2026-12-23, so their minutes count against the plan's monthly quota. `rust` was one 17-minute job
that compiled from a half-warm cache. A runner of our own keeps its build folders between
runs, so later runs recompile only what changed. It is **optional and switchable**: the heavy
jobs (`web`, `rust`, `dashboard-e2e`, `site-e2e`) read the repository variable `CI_RUNNER`.

| `CI_RUNNER` | Where the heavy jobs run |
|---|---|
| not set | GitHub's `ubuntu-latest` |
| `karb-ci` (in use on 2026-12-25) | our runner, for pushes to `dev` and for pull requests from branches of this repository |

A pull request **from a fork never reaches our runner**: the workflow falls back to
`ubuntu-latest` for it. To go back at any time: delete the variable. Nothing else changes.

## Security (read before registering)

A runner executes whatever a workflow says, so whoever can push a branch here can run code on it.
- Only branches of this repository run on it (the fork rule above). Our own agents and
  Dependabot push such branches; treat anything they push as code that runs on the host.
- Host: `ubu` (the lab server). **Never register a runner on a machine that holds personal
  keys** (not the Mac, not a customer host such as arvan-box or the karbaft host).
- The runner user needs Docker (the Playwright jobs run in a container), and Docker access is
  root-equivalent on that host. Use a host with nothing else worth stealing.
- In GitHub: Settings, Actions, General, "Fork pull request workflows from outside
  collaborators": choose **Require approval for all outside collaborators**.
- The runner token lives only in the runner's own config on the host. No PAT, no secret in
  the repository.

## Set up (founder, once, on `ubu`)

Registering a runner needs a GitHub token, so it is a founder step.

1. In GitHub: Settings, Actions, Runners, **New self-hosted runner** (Linux, x64). It shows
   the download commands and a one-hour token; use those (they are always the current version).
2. On `ubu`, as a dedicated user:
   ```bash
   sudo adduser --disabled-password --gecos "" karbci
   sudo usermod -aG docker karbci
   sudo -iu karbci
   # the download commands from step 1, then:
   ./config.sh --url https://github.com/mbaneshi/karbaft --token <TOKEN> \
     --name ubu-karb-ci --labels karb-ci --unattended --replace
   exit
   cd /home/karbci/actions-runner   # or wherever step 1 unpacked it
   sudo ./svc.sh install karbci && sudo ./svc.sh start
   ```
3. Tools the jobs expect on the host: `git`, `curl`, `jq` and a C toolchain (`build-essential`,
   `pkg-config`). `rustup` comes into the runner's account with the first job, the pinned Rust
   with it; Node and pnpm come from the workflow's own actions. If the first run names something missing, install it
   and add it here.
4. Check that GitHub shows the runner **Idle** (Settings, Actions, Runners).
5. Switch on: `gh variable set CI_RUNNER --body karb-ci --repo mbaneshi/karbaft`.
6. Switch off: `gh variable delete CI_RUNNER --repo mbaneshi/karbaft`.

## What a pull request runs, and the rules that go with it

| Run | Jobs |
|---|---|
| a single pull request | `changes`, `lint`, `test`, `web`, `deploy` |
| a push to `dev`, a release carrier (`batch/*`, `release/*`), a change to `.github/` or `scripts/ci*` | everything |

A single pull request therefore leaves out the `without-leads`, `release` and `cad` legs and both browser
suites (`dashboard-e2e`, `site-e2e`). The rule is `scripts/ci-scope.sh`; the run's summary says what was left out.

- A change to the kernel or to a migration: the second session that runs it covers what the light set
  leaves out, and the pull request names that run and the commit.
- While the full run on `dev` is red, nothing else merges until it is repaired or taken back.
- A branch that joins several pieces of work and is not named `batch/*` or `release/*` is safe on the light
  set only when a second session has run every leg and both browser suites on its exact tree.

`web`, `deploy` and the browser suites are not repeated on files they already passed. The key covers our
files only, so a change in the runner image or the date is noticed later than a repeat would have noticed it.

Measured on 2026-12-26 on our runner, one run of each, so a first figure and not an average:

| Run | Machine time | Start to end |
|---|---|---|
| full pull request round before the light set (median of 11 green runs) | | 158 min |
| first light run (#1387, a joined branch) | about 75 min | 130 min, part of it waiting for the runner |
| `dev` after a merge whose Rust legs had all passed (#1385) | about 69 min | 69 min |

## What makes the checks fast

- **A leg that passed on exactly these files does not run again** (`scripts/ci-legs.sh`, job `changes`).
  Reference pictures of the browser tests do not count, because no Rust test reads them. A leg leaves
  its mark, a line in the Actions cache `passed-<leg>-<files>`, only when it passed. So `dev`
  right after the merge of a tested, up-to-date pull request runs only the browser and deploy checks.
  To run everything all the same: "Re-run all jobs".
- **Libraries are optimised, our own code is not**, and **test sites live in memory**
  (`.github/ci-cargo.toml`, copied to `.cargo/config.toml` on the runner). The runner needs `/dev/shm`
  with about 1 GB free per job.
- **Several test programs run at once** (`scripts/ci-test`, in place of `cargo test`), behind other work on
  the same machine (`nice`). Same tests, same folder, same settings, and the documentation's examples after
  them. A program that dies or says nothing counts as failed. The longest programs start first and each of
  their tests gets a process of its own: many test sites in one process wait for each other.
- **`site-e2e` builds its own program**, so the public pages are checked minutes after a push.
- **Our runner keeps the compiled libraries on its disk** (`_work/karb-target`), GitHub's machines fetch
  them from the Actions cache. Our own code is compiled anew in both places, so a leftover of another
  branch never counts. Before each job our own old outputs are removed (`scripts/ci-trim`); past 30 GB the folder still starts empty.
- **`setup-node` keeps no package cache on our runner.** `_work` is a link to another disk there, and
  the action then finds no lock file and stops (2026-12-24). The runner has its own pnpm store.
- **Nothing depends on artifact storage.** A private repository has little of it, it is counted over
  the month, and once it is full every upload fails. Pictures are kept only when a run failed, two
  days, and a failed upload turns nothing red.

- **`setup-node` keeps no package cache on our runner.** `_work` is a link to another disk there, and
  the action then finds no lock file and stops (2026-12-24). The runner has its own pnpm store.

## Three runners on `ubu` (one job at a time per runner)

One runner runs one job at a time, so the seven parallel `rust` jobs would queue behind each
other. `ubu` has 8 CPUs: run three runners side by side, each in its own folder, with the same
label. Repeat for `runner-2` and `runner-3`, with a fresh token from the "New self-hosted runner"
page each time (a token is good for one hour):

```bash
sudo -iu karbci
mkdir runner-2 && cd runner-2
# the download commands from the GitHub page, then:
./config.sh --url https://github.com/mbaneshi/karbaft --token <TOKEN> \
  --name ubu-karb-ci-2 --labels karb-ci --unattended --replace
exit
sudo bash -c 'cd /home/karbci/runner-2 && ./svc.sh install karbci && ./svc.sh start'
```

Each runner keeps its own work folder and build cache (about 20 GB each): check `df -h /` first.

### Files of root (2026-12-18, again 2026-12-24)

`dashboard-e2e` and `site-e2e` used to run in a root container. What they left in the runner's work
folder and in its pnpm store belonged to root, and a next job failed with `Permission denied`. Both
now start the browser with `docker run --user`, so no job writes as root. What is left from before
goes away with one command on `ubu`: `sudo chown -R karbci:karbci /data/karbci-work`.

## Trial

Turn it on, push one branch, and compare the `rust` job times with the table in the PR that
added this file. Keep it only if it is clearly faster and stable. If `ubu` is down, jobs wait
for a runner that never comes: delete the variable and re-run.

## Upkeep

- The runner updates itself. Free disk now and then:
  `docker system prune -af` and `rm -rf /home/karbci/actions-runner/_work/_temp`.
- Keep `ubu` off any list of production hosts; it is a lab.
