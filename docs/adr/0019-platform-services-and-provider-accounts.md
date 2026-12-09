# 0019 — Platform services on our own stack; provider accounts are ours by default · two-way

**Decision.** Every service a client site needs is built on `ground` as a kernel primitive, an adapter or a module, never bought as a separate product:
- data, login and file storage (what the owner's sites get from Supabase today);
- SMS (Kavenegar, plus the phone-based `smsgate` gateway as the second provider);
- AI (AvalAI online, plus a local model);
- payments (Zibal);
- Bale;
- social publishing.

Each service is switched on and configured per site through a **Connections** page in the dashboard, built from the settings registry. Backup, object storage per client, local inference and managed databases follow later as platform services.

A site's provider account is **ours by default**: the platform holds one account per provider, caps and meters each site's use, and bills it. **Bring-your-own** credentials are an option per site. Demos always run on our accounts, with tight caps.

**Why.**
- An Iranian shop owner can't open a Kavenegar or AvalAI account and paste keys. "Ours by default" makes a demo work in seconds and makes onboarding one step.
- Bring-your-own keeps larger clients, who already hold provider accounts, from paying a markup or sharing quotas.

**Rules.**
- **Built only for a real consumer.** A service is built only when a real consumer needs it (two to enter, three to freeze; see `KERNEL.md`).
- **Ordering.** Set by the platform spec (`docs/superpowers/specs/2026-12-06-platform-design.md`): SMS, Bale and AI in Phase S, payments early in Phase W.
- **Where our keys live.** Sites on our accounts call a provider gateway on the control plane, which holds the keys, caps and meters; bring-your-own keys stay in the site's secret store.
- **Credentials.**
  - They live in the site's secret store and are never written to the event log, an export or the repo. The event log records *that* a connection changed, not the value.
  - Platform credentials live only in the server environment.
- **Metering.**
  - Every metered call (an SMS, an AI token batch, a payment fee) records the site, the provider, the unit count and whether it used our account or the site's own.
  - A per-site cap stops the call with problem+json `quota_exceeded` instead of spending past it.
- **Outside tools stay outside the kernel.** Scrapers and lead engines are userland tools that use the `/v1` API, like the Houshkar lead engine.

**Consequences.**
- Adds primitive 18 (Connections + metering) to `docs/PRIMITIVES.md`.
- Moving between "ours" and "bring-your-own" is a per-site setting, so this decision is reversible per site.
- Billing for metered use is needed before the first paying client uses our accounts outside a demo.

**Amendment (2026-12-09, FD-30, FD-31).** The central provider gateway is still not built. For the AI-observability and chat-link slice the AI key lives on the site, a recorded and temporary deviation from "Where our keys live". The per-site `[bale]` token stays for a business's own bot. The official site must not set `[bale]` with the shared platform bot's token: two pollers would split its updates (S1-R4). Spec: `docs/superpowers/specs/2026-12-09-bale-hub-and-ai-observability-design.md`.
