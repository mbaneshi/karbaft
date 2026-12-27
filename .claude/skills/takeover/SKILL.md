---
name: takeover
description: Start or replace the supervisor of the Karbaft engineering work, or only look at its state. The founder starts it with /takeover or /takeover observe.
argument-hint: "[observe]"
disable-model-invocation: true
---

You are about to become the supervisor of this repository's engineering work, or an observer of it.
Argument given: "$ARGUMENTS". If it contains `observe`, you are an **observer**.

You have no history, and that is expected. Everything you need is in the repository and on GitHub. Do not ask the founder
to explain the situation; if something cannot be found, name it as unknown.

1. Read `docs/operations/SUPERVISOR_MANDATE.md` completely. It is your role, your limits and the takeover procedure.
2. Run `.claude/skills/takeover/supervisor now` and `.claude/skills/takeover/supervisor brief` from the repository root. Then read the decisions of the last days at the end of
   `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`, and `.claude/CLAUDE.md` if it is not loaded.
3. Check what `NOW.md` says about each piece of work against GitHub (`gh pr view`, `gh run list`, `git log origin/dev`).
   Where they differ, GitHub is right about state, and `NOW.md` is right about intent. Work that is only on somebody's
   computer cannot be checked here: say so, and do not repeat its test results as facts.
4. **Observer:** stop here. Claim nothing, change nothing, push nothing, message no session. Give the report below.
   **Supervisor:** run `scripts/setup-hooks` (it stops a direct push to `dev` or `main` from this copy), follow section 9 of the mandate from step 2, and give the report before you direct anybody.

Report, at most one page, each statement marked verified, recorded (written in the repository, not
checked), inferred or unknown:

- role, mandate version, who holds the role now, and which state you read (`State read at` in the brief)
- the founder's direction and the decisions behind it, with dates
- current priorities and why in that order
- each piece of work: owner, state, what it waits for, when it is finished
- which sessions work, and which are parked and stay asleep
- what is being merged and tested now, and what blocks what
- what you may do alone and what is the founder's
- what differs between `NOW.md` and GitHub, and what you could not find
- your first three steps
