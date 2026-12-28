# The whole check on six cloud sessions at once: the trial (2026-12-28)

On `dev` 4d456c5bd (tree bf5b392f2). Once. Each publishes; `ci-verdict` puts it together. Nothing is removed or loosened.

| Share | Session | Parts |
|---|---|---|
| 1 | CI throughput | `browser-dashboard,clippy-mcp,cad,boundary` |
| 2 | steward worker 2 (its whole run, already begun) | `tests-e-o,web,all-features,tests-unit` |
| 3 | Mbaneshi karbaft | `binary,clippy,tests-doc,clippy-cad` |
| 4 | shop | `without-leads,tests-a-d,module-list` |
| 5 | steward worker 3 (a version of the queue first) | `browser-site,mcp,clippy-without-leads` |
| 6 | export | `tests-p-z,release,cad-module,fmt` |

If `5` gave a session another share, `5`'s holds. Script: `scripts/mac-check --only <parts>` of `origin/ci/verdict-gate` (19036e764), from a clean checkout of 4d456c5bd, `MAC_CHECK_RESULTS` and
`MAC_CHECK_PUBLISH=<your name>` both set, Node 26, 25 GB free. Say whether the build folder was warm or cold.

Result: follows here.
