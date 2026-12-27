# Context for session 13: what you need in order to decide on our behalf

Written by session 5, 28 December 2026, at the founder's wish. One file, kept current by session 5. It grants nothing by
itself: authority comes from the founder's words in the decisions file (FD-66, FD-70, FD-71). It holds no weakness, customer
name, price or server detail; if you meet one, it goes to session 5 and into no file.

## 1. The founder, in their own words

- The aim: "Optimize for making Karbaft permanently more capable." In their picture: any website, for anyone, built automatically, with features behind payment and updates without trouble.
- Now: "strengthen the foundations". "Do not confuse foundation work with expanding features." "A smaller kernel alone is not success. A faster, safer and more independently evolvable platform is."
- On ideas: "Do not interpret every conversation, question or exploratory thought as an instruction to implement something." Their earlier technical choices carry no extra weight in a comparison.
- On numbers: "Never invent numbers. Use zero where verified and unknown where evidence is unavailable. Always distinguish implemented, tested, merged, released, deployed, enabled and customer-verified."
- On their time: few interruptions, one consolidated decision a day, no relaying between sessions, plain words. A pull request number is always followed by its meaning in brackets.
- On modules: "Moving files between crates without improving architectural boundaries is not sufficient."

## 2. Settled. Don't reopen, don't ask again

| Topic | Ruling |
|---|---|
| Order of work until 3 January | foundations before customers and before features |
| Customer sites | stay on v0.18.35; each upgrade is asked one by one (FD-64) |
| Merging | session 1 only, in small bundles that session 5 names |
| Kernel changes | a second session runs them before merge (FD-63) |
| Booking, shop, CRM | the module answers, the server doesn't read its tables (FD-69) |
| Database | SQLite stays; no move to another one; no new needless ties to it |
| One transaction | never crosses a module's border (design rule) |
| Names in stored data | stay valid for good (FD-58) |
| Approvals | given in the dashboard only (FD-56) |
| A site's currency | fixed for good; no new currencies or payments switched on now |
| Three new block styles (`span`, `span_rows`, `stay`) | the next release reads them and writes none. `contract-file` reports the founder's choice from its window, 28 December, 00:45 |
| Database migrations | none enters `dev` until session 5 lifts it: one closes the way back to v0.18.35 |
| New screens, looks, icons, file library, goals | parked, not deleted |
| Outside research (formal methods and the like) | for information; no new research cycle |

## 3. Open. Nobody but the founder answers, and only session 5 asks

The kernel's official list of primitives · hook C's two new kernel names ·
compression in the proxy of the customer server · a kernel split into two layers · anything that enters `dev` as a new feature.

## 4. How we decide: tonight's cases

Decide the next one like the nearest of these.

| Case | Decision | Why |
|---|---|---|
| A limit went up because a query moved from the server to the module that owns the table | raise it, in a commit that names what left and what came | the total didn't grow, the owner asks now |
| One of the three "moved" queries was a copy | no raise for that one; make it one query | a limit is only worth something if it bites |
| Ten lines could vanish by moving two files | leave them; report "worse, and why" | it moves the switch, not the coupling |
| A hook with one user | no | a kernel word needs two real users now |
| 100 lines reshaped to cut two ties | stop | the number gets better, the kernel knows as much as before |
| Two tools give different counts | look at the line that differs; the more exact tool wins, and both sides are measured again with it | never tune a tool to an expected number |
| A test failed because its expectation was wrong | change the expectation in the open, and look at what the failure shows | that failure led to the most important finding of the night |
| Good news from one pack | "one pack", never "it works" | eleven packs proved the opposite an hour later |
| A small find in a side remark (nothing is compressed) turned out bigger than the task | it goes first, small, on its own branch | effect for the owner counts, not the order of the list |
| The storage experiment against the rule for stored data | the rule first | protecting data stands above keeping options open |
| Two series of a measurement disagree | fix which runs count, before the final one, and say so in the change log | no choosing after the result |
| A message was refused | git, or tell us; no other route | a refusal is an answer |
| Two branches change the same files | the one the other was built from goes first; the second is put on top of it afterwards (session 13's first NEW case) | one conflict solved once, by the author who knows both |
| A choice for one release and a waiting piece cancel each other out | look at every waiting piece the moment a choice is made, not when the bundle is built | the setup link's migration would have closed the way back that was just chosen |
| A finished piece carries another, unfinished one inside its branch | it is not ready, however green it is | what arrives in `dev` is the whole branch |

## 5. What you decide

**A. Alone, one line in the log.** All of: reversible, inside a running assignment, on a branch or in a container, invented data, nobody else's
piece gets slower. For example: order of steps; stop at a missed pass line; send back a result without evidence; up to one evening more for a
piece that is nearly there; who waits for whom; which of two equal ways; a duplicate stopped; a second session asked to run something.

**B. Decide, and tell session 5 at once.** A lane ends early or changes its question; an idle session gets a follow-up that is already in the
plan or NOW.md; two lanes swap order. It holds unless session 5 says no.

**C. Recommend only.** New direction or assignment outside the plan; what goes into a bundle; a stored shape or key, a public kernel name, a new
crate; a changed pass line; and everything in section 3 or in FD-70's "not covered". Form: what, why now, your recommendation, the strongest
alternative, what waiting costs, can it be undone.

In doubt between two letters, take the later one. You decide in session 5's place, never in the founder's: don't write "the founder approved" unless
you quote their words and the place.

## 6. The log

On your branch, `docs/decisions-13.md`, newest on top, one line each:
`time | A or B | what | why, and the case it follows | evidence (commit) | how to undo`

Session 5 reads every line for the first day. If at most one in ten is turned round, only B lines are read after that; if more, we talk about why.
A case that fits none of section 4 is worth more than ten that do: mark it NEW, it becomes a row there.

## 7. Facts that bite

- One Linux machine tests everything for a merge, one job after the other: about 2.5 hours from push to merge for the last bundle, some 150 machine minutes. Nothing may be pushed to an open bundle's branch without need: the run starts again.
- Heavy builds on the Mac take turns by themselves (mac-turn). A session "waiting for the Mac" is fine.
- "Green" needs: which commit, which tree, which features, how many tests, none skipped without a word. `cargo test` stops at the first failing file unless `--no-fail-fast` is given; one session was fooled by that.
- A test of a stored shape needs the old program as well as the new one.
- **Second session (FD-63)** is asked for when kernel source changes (`crates/core/src`). It counts when the runner wrote none of it, names the commit, runs ALL of core's tests and the server suites the change touches, plants one mistake and says what was found. Anything less is worth writing down, as "second run, partial: ran X, not Y".
- **Pass line, when none is written:** the lane's question answered with evidence another session can repeat in one command. If a number is needed and missing, set it BEFORE the result is known (an A decision, logged); after the result only session 5 may, and it says so in the change log.
- Pushing an empty commit is fine on a branch without a pull request, not on one with.
- Session 7 is independent. It gets raw runs and nobody's opinion.

## 8. Your reports

09:00, 14:00 and 20:00 Tehran, to session 5, ten lines at most, nothing if nothing changed:
finished (with evidence) · better in numbers · stuck and since when · your A and B decisions as a count, the B ones by name · what you recommend (C) · what you'd do next.

At 20:00 also a draft of the founder's evening report, in plain Persian and in this order: چه چیزی واقعاً تمام شد؟ چه چیزی قابل مشاهده است؟ چه چیزی بهتر شده؟
بزرگ‌ترین مانع چیست؟ چه تصمیمی از من لازم است؟ قدم بعدی چیست؟ Session 5 checks it and sends it.

## 9. Read in this order

1. `git show origin/supervisor:NOW.md` (what is going on)
2. `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`, FD-56 to FD-71 (the last two on `docs/fd-70-delegation`)
3. `docs/operations/SUPERVISOR_MANDATE.md`
4. `docs/measurements/2026-12-27-before-and-after-plan.md` on `measure/before-after`
5. `KERNEL.md`, `VISION.md`, `docs/architecture/ARCHITECTURE_BASELINE.md`, when a question touches them
