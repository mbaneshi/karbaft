# Tests that do not run (dev 67052936f)

## The one command that may be called "full run"

`scripts/mac-check`, with the browser suites on, ending in the line `MAC CHECK PASS tree <id> …`.
Nothing else is a full run: not `cargo test --workspace`, not a single part, and not `MAC CHECK PARTIAL` or `INCOMPLETE`.

The script is **not in `dev`**. It is on the branch `ci/verdict-gate` (the reviewer's run used that copy, blob `97ceaaed`).
From a checkout that holds the tip of `dev`, on Linux with Docker or on the Mac:

```bash
git show origin/ci/verdict-gate:scripts/mac-check > /tmp/mac-check && bash /tmp/mac-check
```

Tried here only as `--drift` (no drift against this tree's `ci.yml`) and `--list` (22 parts), not as a whole run.
Even a PASS leaves out what is listed under "Never run by it".

## Never run by it

1. **One Rust test that no part compiles:** `api::keyed::tests::a_call_that_answers_late_changes_nothing`
   (`crates/server/src/api/keyed.rs`). It is a unit test that needs the feature `mcp`; unit tests are built with the
   default features, and the `mcp` part takes only `--test` files. Run once by hand here: it passes
   (`cargo test -p karb-server --features mcp --lib a_call_that_answers_late`).
2. **The deploy job of `ci.yml`:** 13 scripts `deploy/test-*.sh` and the tests of the CI scripts. The checker says so
   itself; they run only in CI.
3. **Test files that neither the checker nor `ci.yml` names:** `deploy/test-provision.sh`, `deploy/test-ops-sudo-rs.sh`,
   `scripts/test-adr-index`, `scripts/test-check-release-note`, `scripts/test-gh-project`,
   `scripts/test-package-showcases`, `scripts/test_course_site_to_pack.py`, `scripts/test_export_licenses.py`,
   `evals/test/`, `tools/lead-scout/test/`, `tools/license-catalogue/test/`.
   Looked for by name in `.github`, `scripts`, `deploy` and `*.json`; a caller that builds the name would be missed.

## Ignored tests (12 tests; the run counts 12 plus 1 documentation example)

No part passes `--ignored`, so nothing automatic runs any of them.

| Test | Reason written | Who could run it |
| --- | --- | --- |
| `crates/core eventlog_pages::memory_of_a_long_log` | measured by hand; builds a long log | by hand |
| `crates/core upgrade_fixture::regenerate` | run by hand to refresh the seed | by hand, refreshes a seed |
| `crates/modules/knowledge bench::bench_1000_chunks` | bench: run in release with --ignored --nocapture | by hand, release build |
| `crates/modules/licenses rahandaz_parity::derivation_equals_rah_andaz_on_the_real_catalogue` | needs the real catalogue: see the header | by hand, needs the real catalogue |
| `crates/providers/kavenegar contract::real_api_smoke` | calls the real Kavenegar API and sends an SMS | by hand, real keys; sends an SMS |
| `crates/providers/kavenegar contract::real_api_status` | calls the real Kavenegar API | by hand, real keys |
| `crates/providers/mellipayamak contract::real_api_smoke` | calls the real Melli Payamak API and sends an SMS | by hand, real keys; sends an SMS |
| `crates/providers/smsgate contract::real_gateway_smoke` | sends a real SMS through a phone gateway | by hand, sends an SMS |
| `crates/providers/zarinpal stub::sandbox_request_works` | (none written) | by hand, outside sandbox |
| `crates/providers/zibal stub::sandbox_request_and_unpaid_verify` | talks to the real Zibal sandbox | by hand, real sandbox |
| `crates/server blog_memory::peak_memory_of_one_page` | measured by hand; builds a site with many long posts | by hand |
| `crates/server toy_module::a_new_module_version_can_change_its_own_table` | #605: module schemas have no versions, so a new version cannot change its own tables | nobody until #605 is done |

The documentation example: `crates/core/src/testkit.rs` is marked `ignore`. The part `tests-doc` runs **no** example:
0 passed, 1 ignored.

## Run only with certain features (58 tests)

The four default parts (`tests-a-d`, `tests-e-o`, `tests-p-z`, `tests-unit`) do not run these.

| Program | Tests | Parts that run them |
| --- | --- | --- |
| `crates/server lib karb_server` | 2 | without-leads, release |
| `crates/server test api_contract` | 1 | mcp |
| `crates/server test api_keyed` | 20 | mcp |
| `crates/server test channels_proposal` | 2 | mcp |
| `crates/server test channels_retention` | 2 | mcp |
| `crates/server test charges` | 1 | mcp |
| `crates/server test cli` | 1 | without-leads |
| `crates/server test content_delivery` | 2 | mcp |
| `crates/server test content_job_only` | 1 | mcp |
| `crates/server test content_plan` | 5 | mcp |
| `crates/server test content_publish` | 2 | mcp |
| `crates/server test mcp_door` | 15 | mcp |
| `crates/server test names_list` | 4 | mcp |

So a plain `cargo test --workspace` reports success without them; `names_list` is one. Every file that carries a
feature condition (61 files) is in [2026-12-28-tests-that-need-a-feature.tsv](2026-12-28-tests-that-need-a-feature.tsv).

## Programs that report 0 passed

- **In every part that builds them** (16): the crates with no unit tests (`crates/agent (binary)`, `crates/hub (binary)`, `crates/modules/all`, `crates/modules/cad`, `crates/modules/channels`, `crates/modules/faq`, `crates/modules/journeys`, `crates/modules/work`, `crates/providers/ifthenpay`, `crates/providers/kavenegar`, `crates/providers/mellipayamak`, `crates/providers/stripe`, `crates/server (binary)`) and
  `crates/modules/knowledge test bench`, `crates/modules/licenses test rahandaz_parity`, `crates/server test blog_memory`, whose only tests are ignored.
- **In single parts** (mostly because a feature is off there): tests-a-d 11, tests-e-o 2, tests-p-z 1, tests-unit 13, without-leads 60, module-list 3, release 54, cad 0, cad-module 1, mcp 0, all-features 0; 145 rows in
  [2026-12-28-tests-that-run-nothing.tsv](2026-12-28-tests-that-run-nothing.tsv).
- Not counted: `crates/docs test sandbox` has its own `main`; it lists no test but names 13 as passed.

## Passes that may have checked nothing

- `crates/agent/tests/http.rs` leaves out its unreadable-file case when the user can read a `0000` file (root can).
- `crates/fleet-proto/tests/openssl_keys.rs` leaves out one case when `openssl` or `base64` is missing.
- The parts' logs keep no output of passing tests, so they do not show whether either happened in the run.

## Other suites in the same run

`web`: 152 files, 1952 tests passed. `browser-dashboard`: 1044 passed. `browser-site`: 153 passed. No `skip`,
`only` or `todo` mark was found in them.

## How this was counted

The reviewer's 22 part logs (run `steward-worker-3/21875-1798442105`) give totals, not names. So each part's feature set
was built again at 67052936f and every test program asked for its list, then compared with one build of the whole
workspace with all features (4,835 tests). The totals match the logs for every Rust part. Not covered: code that only
another operating system compiles. No test was changed, switched on or off.
