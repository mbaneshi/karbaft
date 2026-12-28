GREEN: everything GitHub's `deploy` job runs, by hand on v0.18.44's head 8a78d4726: 23 of 23 steps. This doesn't replace the job for a merge.

Steps read from that commit's `ci.yml` and run in its order, on Linux, in a clean folder, 09:10 to 09:22 UTC. Nothing had to be looked up on 595366a14 as a fault of the code.

| Step | Result |
|---|---|
| tests of the CI scripts (closed, legs, features, scope, full, held, trim, test-ci-test), deploy gate, takeover script | 10 of 10 green, shellcheck with them |
| shellcheck of the deploy scripts | green with 0.11.0. **0.9.0 and 0.10.0 report 80 hints (SC2317, SC2015) in karb-care and test-provision, 0.12.0 warns (SC2337, SC2115) in three files**: which version GitHub's machine has decides |
| test-ctl · test-care · test-home | green (769 · 44 · all) |
| test-restore-drill · test-rollout-backup | green (177 · 147) |
| test-backup-systemd | green with REQUIRE_SYSTEMD=1, but in a throwaway Ubuntu 24.04 container with its own systemd 255: this machine has none |
| test-ops · test-offsite · test-agent-ops | green (418 · 10 · 26) |
| test-job-runner · test-host-ops · test-host-renew | green (297 · 150 · 97) |

## The two that no job names

- **`deploy/test-provision.sh`: green**, 61 checks with the stand-in and 45 with a real program (built from 002477f49). It needs `sqlite3`; without it 15 checks turn red
  with a message about the currency, which leads the wrong way. The machine that runs it in future needs `sqlite3`, or the test should say so first.
- **`deploy/test-ops-sudo-rs.sh`: ran to its end, exit 0, but it judges nothing.** It prints what sudo-rs answers, for a person to read, and ends with 0 whatever that is. As a step
  of a job it would always be green.

Also named by no job, seen in passing: `scripts/test-adr-index`, `test-check-release-note`, `test-gh-project`, `test-package-showcases` (these four run once here, all green) and `test-dashboard-version` (not run: it builds the dashboard several times).
