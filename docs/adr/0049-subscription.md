# 0049 — Subscription: when an event is committed, run a command · two-way

**Status.** Proposed 2026-12-22. Built as package B of the AI lane (`docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`; program `docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, primitive 2, decisions P5 and W2). Builds on ADR 0042 (run-once jobs).

**Context.** A module could run work on a timer (ADR 0031) or once at a set time (ADR 0042), but nothing could say "when this happens, do that". So work that follows an event lived inside periodic scans: the CRM's pulse read every won deal every ten minutes to find the few that were due a referral ask. The program's next steps (an event starts a run of the engine) need the same thing.

**Decision.**

1. **A subscription is a declaration.** `SubscriptionDecl { name, event, command, delay, perms }`, declared by a module with `ModuleBuilder::on`. `event` is the event's name as the log holds it, for example `lead.created`. `name` is 1 to 64 of `a-z`, `0-9`, `_`, `.` and unique across the site. `delay` is at most 366 days. A badly formed declaration, a name declared twice or a command that is not registered stops the boot.
2. **A bookmark on the event log.** Table `subscription_bookmark` holds, per subscription, the last event sequence number its scan has read. The scan reads the events after the bookmark that carry the subscription's event name, at most 100 per pass, and schedules one run-once job for each (`jobs::at`), in the same transaction that moves the bookmark. So an event is never lost and never scheduled twice, whatever stops in between.
3. **One job per event.** The job's key is `sub:<name>:<event sequence number>`. It runs at the event's time plus the delay, in the `default` lane, with five attempts. The command runs as the system actor holding exactly the declared permissions, with the cause of its run-once job (`once:<id>`), and must be safe to run twice (ADR 0042).
4. **The input holds names only.** `{entity_type, entity_id, event, at}`: the record's type and id, the event's name and its time. Never a value of the record. A command that needs the record reads it itself, with its own permissions.
5. **A subscription starts at the tip.** The first scan that sees a subscription sets its bookmark to the last event in the log. Older events do not fire. A subscription that is no longer declared loses its bookmark; if it is declared again later it starts at the tip again.
6. **The scanner is a kernel job.** `subscription.scan` (permission `subscription:system`, never for agents) runs every 10 seconds in the `default` lane. One pass is one transaction: a pass that fails leaves nothing behind and the next one reads the same events again.
7. **The events of run-once jobs cannot be subscribed to** (`job_once.*`): a scan writes them, so they would feed themselves.
8. **First consumer: the CRM's referral ask (W2).** `crm.referral.ask` runs on the `crm_opportunity.updated` and `crm_opportunity.created` events. A deal that is not won, or is already asked, ends there. A won deal whose wait has not passed gets a run-once job at its due time. A deal that is due but cannot be asked yet (the pulse or the referral message is off, a draft is still open, the message is missing) is tried again a day later, for 30 days past the due time. The rules of the ask itself are unchanged: one ask per deal, on the channel and contact of the latest decided outreach, as a draft the founder approves. The pulse no longer reads won deals.

**What changes for the CRM, stated plainly.**

- The ask is written when it is due, not at the next ten-minute tick, and it is no longer counted in the pulse's batch of 20 drafts. `crm.pulse.run` no longer reports `referrals_drafted`.
- A deal that could not be asked is tried once a day, not every ten minutes, and is dropped 30 days past its due time.
- A deal won before this change, whose ask was still waiting, is not picked up: a subscription starts at the tip. Any later change to that deal picks it up.
- Each change to an opportunity now adds one run-once row and its events to the log.
- The ask now rests on its waiting job. If that job ends without a retry (the CRM module was off when it ran, or five attempts failed), the deal is not asked until it changes again. The earlier scan read every won deal at every tick.
- Shortening `referral_after_days` does not move a job that already waits; lengthening it does, when that job runs.

**Consequences.**

- Subscription enters the kernel with one consumer in use. The second, the engine's workflows, is package F of the same plan. It carries the ledger's review date, 2027-02-20, 60 days after it entered, as `KERNEL.md` sets: no second consumer by then means deciding again whether it stays.
- A subscription has no filter beyond the event's name. A command that wants fewer events checks the record and returns.
- The delay is fixed in code. A wait that an owner can change (the CRM's `referral_after_days`) is done by the command scheduling itself for the right time.
- The scan polls every 10 seconds; an event's command starts within that time plus the lane's wait.
- New names. Table `subscription_bookmark` (migration `20261222180000_subscription.sql`). Command `subscription.scan`, permission `subscription:system`. In the CRM: command `crm.referral.ask`, event `crm_opportunity.referral_waits`.
- The design still assumes one server process per database (ADR 0020).

**Reversal.** A module stops calling `on` and goes back to a scan that calls the same command; the CRM's earlier scan is in the history of `crates/modules/crm/src/pulse.rs`. The table can then be left unused.
