# The two trembling tests, repaired (for v0.18.50)

**State: proven by the checks below. No full run: session 5 relayed the founder's rule that a builder runs the parts that concern its own work, and the whole test runs once, on the version.**

Parts run on the two commits: `cargo test -p karb-module-appointments` 182 passed, 0 failed; `cargo test -p karb-server --test client_notice` 7 passed; clippy on both and `cargo fmt --all --check` clean. The `browser-site` part was NOT run as CI runs it (see the limit below).

The commits are here as patches, because this session may push to `steward` only. On `dev` `4d456c5bd`:

    git switch -c fix/two-trembling-tests 4d456c5bd
    git fetch origin steward
    for p in $(git ls-tree --name-only origin/steward docs/handover/2026-12-28-two-trembling-tests/ | grep patch); do git show origin/steward:$p | git am; done

| Patch | What |
|---|---|
| 0001 | the shop's pictures: 01769fbdc brought onto `dev`, unchanged |
| 0002 | the two tests that refused `0912`: the number itself may stand nowhere; `0912` is still refused outside random ids and tokens |

No automatic repeat, no looser tolerance, no reference picture changed.

## The shop's pictures: ten runs, without and with

`shop.spec.ts`, all 11 tests, 8 busy loops on 4 cores. Picture: `shop-ten-runs.png` (the province field of the checkout).

| | Checkout pictures that differ from the rest |
|---|---|
| without 0001 | 2 of 20 (run 3 at 360 px, run 6 at 1280 px) |
| with 0001 | 0 of 20 |

The other eight pictures were the same in all twenty runs.

**Limit:** run with the Chromium of this machine (an older build than CI's image, no Docker here), which smooths text differently, so the committed references were not compared. The runs are compared with each other. The version's run in the Playwright image compares them with the references.

## The booking and client-list tests

| Test, run alone over and over | Before | After |
|---|---|---|
| `find_slots` `held_and_booked_times_are_gone` | 2 failed of 4,000 | 0 of 4,000 |
| `client_notice` `who_said_no_gets_nothing_and_the_preview_says_who_is_left_out` | 2 failed of 3,000 | 0 of 3,000 |

Planted leaks, each red: the booking's answer given the number as stored, with `+98`, and masked; the client list given the number as stored and masked.

Handover: docs/handover/2026-12-28-two-trembling-tests/README.md | for: 13 and 5 | run: git am the two patches on 4d456c5bd
