# 0029 — The foreign lane: a host abroad runs KarBaft sites for clients outside Iran · two-way

**Status.** Accepted 2026-12-18 by the founder, together with the RFC. Nothing is built yet; slice S1 of the RFC is next. The "Iranian providers only" and "no foreign runtime dependencies" constraints in `.claude/CLAUDE.md` (from 28 December 2026 under the heading "خطِ ایران", the Iran line, once the new definition is merged) are **unchanged**: they apply to every `iran` site, and a pointer to this ADR was added next to them by the PR that accepted it. Design: `docs/superpowers/specs/2026-12-17-foreign-lane-on-ger-rfc.md`. Issue: #474.

> **Changed since (2026-12-27):** no longer "nothing is built": the `lane` setting (`crates/core/src/config.rs`), the host agent's outbound mode (#761) and payments version 2 (#748) are in `dev`. Consent-gated page tags are not.

**Context.**
- The hard constraints say the runtime uses Iranian providers only, and that users load no foreign scripts (FD-21). Both are right for the Iran lane: those providers and scripts are the ones that keep working through international cutoffs.
- The founder split the brands on 2026-12-11. The **outside-Iran lane is aiautobiz**. Its first client is a business in Dubai whose app now runs on a server the founder owns abroad (`ger`), outside this repository. That client needs things the Iran lane forbids: foreign analytics and ad tags behind a consent banner, foreign payment and messaging channels (Telegram, WhatsApp, Instagram), and English and Arabic pages.
- Iranian servers cannot reach those foreign APIs, so the foreign lane needs a host outside Iran. The founder decided on 2026-12-17 that `ger` is operated **the same way as arvan-box**: a host agent plus narrow wrappers, and we operate it.
- Without a written rule, either the Iran-lane constraints get quietly bent for one client, or the foreign client is served by a stack that is not KarBaft.

**Decision (proposed).**

1. **A foreign host is one more host in the existing model, not a new platform.** It runs `karb-ctl`, one systemd unit and one SQLite database per site, a reverse proxy in front, and the signed `karb-agent` with an allow-list (ADR 0020, the host agent RFC). It is the third deploy target next to `cloud` (ArvanCloud) and `onprem`. k3s is a later option, not a plan.
2. **Every site belongs to one lane, fixed when it is provisioned:** `iran` or `foreign`. The rules in `.claude/CLAUDE.md` apply to the `iran` lane exactly as written. The foreign lane has the rules in points 3 to 5. Neither lane's critical path may depend on the other: an Iran-lane site never calls a foreign-lane service, and the control room never needs a foreign host to answer.
3. **Foreign-lane providers.** Providers are chosen **per client and per market, behind the same adapter contracts**, and added only when that client's contract demands them. This ADR names no provider. Foreign providers are allowed on foreign-lane sites only; the Iran lane keeps its list.
4. **Foreign-lane page scripts.** A foreign-lane site may load third-party tags (analytics, ad pixels) only when its site configuration lists them, only after the visitor's consent, and never as part of the first-party script budget. They are off by default and absent on the Iran lane. How the consent gate is built is decided in the RFC's slice 5, not here.
5. **Isolation.** A foreign client's data never shares a database, a backup set or a host with Iranian customers' data, and the control room holds no foreign client's personal data beyond status (the same minimisation as for Iranian customers). Offsite backups of foreign sites **must not go to the private Bale group** that `karb-offsite` uses for Iranian sites; the destination is an open point in the RFC.
6. **Operation.** Everything on a foreign host goes through the agent and narrow wrappers. Every production step (deploys, DNS changes, tunnels, agent installs, anything customer-facing) needs the founder's go (FD-50), as on arvan-box.

**Not decided here.** Which payment, SMS or AI adapter the first client gets; the foreign messaging relay (the "ger relay" for Telegram, WhatsApp and Instagram, which has its own RFC); the control channel between the control room in Iran and a host abroad (to be chosen after it is measured); the backup destination; when k3s becomes worth it; whether UAE data protection rules constrain keeping a UAE client's data on a German server (not assessed; see the RFC).

**Consequences.**
- Adding a foreign site costs a lane flag and a site configuration, not a fork. The kernel does not change: the lane is a property of a site and its host, and the rules above are enforced by configuration review and the agent's allow-list.
- The Iran lane keeps its guarantees untouched. A reader of `.claude/CLAUDE.md` gets one extra line ("the foreign lane has its own rules: ADR 0029"), added by the PR that marked this ADR accepted.
- A new class of third-party script exists, only on the foreign lane. A test must pin that an `iran` site never renders one (the RFC's slice 5).

**Reversal.** Two-way. Nothing is built by this ADR. If the foreign lane is dropped, the foreign client's site moves to its own server or back to its previous stack, and the lane flag is never used. A host abroad can be removed with `karb-ctl remove` per site; data and backups stay with the client.
