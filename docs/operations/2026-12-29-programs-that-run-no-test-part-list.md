# Test programs that run 0 tests: a start, handed to mcp

Partial and unfinished; `accounts` is not continuing it. Tree 274453288669
(v0.18.41, commit 22b277bdb).

The parts run through `scripts/ci-test`, so their logs do not name a program
that ran nothing. The commands are in the checker (git blob 97ceaaedc5, lines
559-575). For each part: `cargo test --no-run --message-format=json` with its
arguments, then each program with `--list` and `--list --ignored`.

Listed: tests-a-d, tests-e-o, tests-p-z, tests-unit. **Not listed:**
without-leads, module-list, release, cad, cad-module, mcp, all-features (the
disk filled; put the target folder where more than 30 GB is free).

Programs with no runnable test in one of the four:

| Programs | Part | What is known |
|---|---|---|
| server: api_contract, api_keyed, channels_proposal, channels_retention, charges, content_delivery, content_job_only, content_plan, content_publish | tests-a-d | named in the mcp step's command; not listed there yet |
| server: mcp_door, names_list | tests-e-o | the same |
| server blog_memory; knowledge bench; licenses rahandaz_parity | tests-a-d, tests-p-z | one ignored test each, nothing else |
| docs sandbox | tests-p-z | its own `main` |
| bins agent, hub, server; libs modules/all, cad, channels, faq, journeys, knowledge, work; providers ifthenpay, kavenegar, mellipayamak, stripe | tests-unit | no unit test, or all behind a feature: not told apart |
