# Future Stress Test

> Software that evolves with the people who use it.
>
> نرم‌افزاری که همراه با انسان‌هایی که از آن استفاده می‌کنند، تکامل می‌یابد.

**Research proposal · Cycle 011 · Ten-year horizon**

Use these questions to assess the future cost of an architectural decision. They create no merge gates, implementation commitments or changes to the current refactoring order. The [architecture baseline](ARCHITECTURE_BASELINE.md), [ADRs](../adr/README.md) and [kernel ledger](../../KERNEL.md) retain their authority.

## Eight questions

| Criterion | Question | Evidence worth collecting |
|---|---|---|
| Discoverability | Can an authorized caller find the capability and its requirements? | A fresh caller identifies the inputs, permissions and available providers without reading source code. |
| Composability | Can existing capabilities work together? | Count custom connections, duplicated rules and changes to other modules. |
| Malleability | Can a site change behavior at runtime? | Change a rule on one site and record any rebuild, restart or impact on another site. |
| Intelligibility | Can a human and an AI explain what will happen and why? | Compare their predictions with an execution trace, including denials and required approvals. |
| Extensibility | Can we add the capability without growing the kernel? | List new kernel lines, SDK names and server branches. Explain any missing guarantee. |
| Portability | Can we replace storage and service providers independently? | Run identical business cases across adapters. Record changes to domain code and differences in rollback, retries and results. |
| Reversibility | Can we change, upgrade and safely recover? | Restore prior behavior on a copy. Check history, permissions, pending work and irreversible external effects. |
| Autonomy | Does the change reduce dependence on the founder? | Count completed cases and manual minutes separately for staff, the business owner and the platform maintainer. Include exceptions and repairs. |

## Where to ask during the current work

| Decision | Question to bring to review |
|---|---|
| Record shape and migration | Can a field evolve while old values retain their original meaning? A shape stamp alone cannot answer this. |
| SQL removal | Which driver types and direct or forwarded connections still cross the SDK boundary? |
| Offers and Shop extraction | What would a new module need to change in the server or kernel? |
| Module contracts and named reads | Can the same authorized read serve a module and a screen with stable, explicit fields? |
| Sign-in | Can a person delegate limited authority and revoke it while work is waiting? |
| Page builder and screen documents | Can an operator assemble a working tool and change it safely? Which interactions still need Svelte? |
| MCP and agent tools | Can an agent discover and invoke permitted commands under the same checks as a person? |

Smalltalk suggests looking at how components communicate. HyperCard prompts the question of who can build a tool. Lotus Notes prompts the question of how shared knowledge survives changes of staff and process. These are design analogies, not technology selections.

## Three tests on one foundation

Use synthetic records. Record the starting revision and capabilities before each test. Keep failures visible. A new capability written during a test belongs in its change log.

### 1. Ticketing — a developer extends the product

Add a support case to the existing prototype. Link a permitted contact, assign a task, request approval for a reply, then resolve and reopen the case. Repeat intake and restart while approval is pending. Revoke permission before approval in a separate run. Check for duplicate tasks, unauthorized replies and private notes in customer-visible output.

Record every kernel, server, module, UI, storage and pack change. Compare reuse of existing capabilities with a separate module. See [the Ticketing probe](https://github.com/mbaneshi/karbaft/issues/1517).

### 2. Factory — a business user or agent composes a tool

Freeze the runtime after Ticketing. Give each machine a record. Let a technician log a fault, notify the manager on the third occurrence of the same fault on that machine, and leave the repair experience for the next authorized technician.

For a reproducible trial, count distinct incident IDs per machine and fault code since the last confirmed repair. Notify once at the third incident. A confirmed repair resets the count and retains the history. This is a sample policy the site can change.

Replay the second incident, log the same fault on another machine and restart before the third incident. Check for exactly one intended notification. Verify that an authorized successor can find the repair and a restricted caller cannot. Try changing the threshold for one site only.

Can this be done without a kernel edit, handwritten SQL or recompiling Rust? Record the first missing contract and any manual intervention. Avoid adding factory-specific code to make the test pass.

### 3. Factory Evolution — the organization changes two years later

A paper walkthrough is sufficient for Cycle 011. The original developer has left. A new manager takes over, equipment changes and the repair process now requires a second review. One repair is already waiting for approval.

- Transfer responsibility and revoke former access. Preserve who made each past decision.
- Introduce the new equipment and process. Specify which rule version governs the pending repair and how a new case differs.
- Ask a new technician to retrieve the earlier repair, its source and the reason for the old decision. Verify access boundaries.
- Revert the new process on a copy. Check old and new records, links, knowledge, working capabilities and pending tasks. Avoid replaying external notifications.

Identify what the organization can change independently, what knowledge it would lose, and when it still needs the original developer or founder. Label paper conclusions as hypotheses.

## Report the result

For each meaningful decision, pick the relevant questions. Use **demonstrated**, **partial**, **blocked** or **untested**, and distinguish a measured run from a walkthrough. Avoid a combined score that hides one costly failure.

| Scenario and actor | Criterion | Revision and evidence | Result | First constraint or manual step | Smallest follow-up |
|---|---|---|---|---|---|
| Factory Evolution, new manager | Reversibility | Paper walkthrough pending | Untested | Pending approvals | Trace one old and one new repair |

Post the side-by-side findings in [the coordination Epic](https://github.com/mbaneshi/karbaft/issues/1510). Keep storage evidence in [the storage comparison](https://github.com/mbaneshi/karbaft/issues/1511) and comparable disagreements in [the difference tracker](https://github.com/mbaneshi/karbaft/issues/1523). The research prototype and the repository trial remain independent.
