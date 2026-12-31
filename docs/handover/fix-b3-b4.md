# Two repairs in how the server answers: B3 and B4

Both on `dev` `2f7cd0f05`, for `dev` after v0.18.59 is tagged. For 5 and F2.

## B3: a write is not left half done with its caller · `claude/row-runs-to-end`

**Red first** (the first commit, tests only):

| Test | On `2f7cd0f05` |
|---|---|
| `staff`: `a_caller_gone_half_way_leaves_nothing_half_done` | the person is off; the alerts still go to their number; no review in the log |
| `staff`: `a_refused_change_of_the_alerts_switches_nobody_off` | 409, and the person is off all the same |
| `booking_flow`: `a_held_time_still_gets_its_code` | the time is held, no code is sent |

**What changed:**
- `to_the_end.rs`, one layer around every route: a request that may change something runs in a task of its own, so it ends though its caller hangs up. A GET, HEAD or OPTIONS stops with its caller, but for `/pay/callback`, where the bank sends the payer's browser back with a GET. `addresses.rs` had the same for modules alone; that copy is gone.
- `switch_off` writes in one transaction: the person off, the alerts moved, the review logged, or none of it. The rights of both commands are asked first, as before.
- One new function of the kernel, `staff::set_active_in`: what `users.set_active` does, on the caller's transaction. The command itself uses it. It is no name of the sdk. **For F:** the kernel is touched here.

**To know:** a request that may change something is no longer cut short when its caller leaves.

## B4: a handler that panics answers 500 · `claude/row-panics`

**Red first:** `panics`: `a_panic_is_a_500_that_says_nothing_and_the_next_request_works`. On `2f7cd0f05` nothing answers the caller. It asks an address under `/v1`, one that is not, a GET and a POST, and a page.

**What changed:** `faults.rs`, one layer around every route: the usual problem JSON under `/v1`, the site's error page elsewhere. Neither tells what happened; the log has it, as before, from the panic hook.

## Joining the two

Both add a layer at the end of `build_app_with`. B4's goes last, so that it stands outside: a write that panics comes back through B3's layer. Tried in a checkout of its own: `panics` and `staff` are green on both together.

## Run

- B3: the server's unit tests, `staff` 10, `booking_flow` 43, `addresses` 42, `roles`, `changesets_api`, `maintenance`, `shop_order_path`, `forms`, `end_users`, `offer`, `plans`, `booking_language`, `sample_gate`, `h0_safety`, `visits_same_numbers`, `kernel_invariants`; with the feature `mcp`: `mcp_door` 28 and `api_keyed` 27, the test of a key's caller who hangs up among them.
- B4: `panics`, `addresses`, `public_site`, `maintenance`, `sample_site`, `boundary_ratchet`.
- Both: `boundary-check`, `boundary-rises`, clippy.
- **Not run:** the 22 parts, `join-current`, a real connection cut on a running site.
