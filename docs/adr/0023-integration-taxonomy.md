# 0023 — Five kinds of external integration, one home each · two-way

**Status.** Proposed 2026-12-07; awaiting founder decision.

**Context.** The owner's ~20 live sites integrate the same outside services over and over: Kavenegar and `smsgate`, Zibal, AvalAI, Bale, Telegram, Arvan Object Storage and Umami (a read-only inventory of the live sites and their source, 2026-12-07). The roadmap also names Iranian platforms that are not providers at all: Divar, Torob, Neshan and, later, Basalam, Digikala, Moadian, Post/Tipax and Shahkar. Without a rule, each new name gets argued from scratch, and the easy mistake is to make everything a kernel "port". That puts vendor names in the kernel and breaks `KERNEL.md`'s promise that the kernel knows nothing about any one industry.

**Decision.** Every external integration is one of five kinds. Its kind decides where it lives and how it is built.

| Kind | Test | Lives in | Shape |
|---|---|---|---|
| **1. Capability** (port + adapter) | Could a site swap this provider for a competitor without changing business logic? | Trait in `Capabilities` (kernel); adapters in `crates/providers/<vendor>` | Fake adapter + one contract suite every adapter passes; ordered provider list for failover; metered per ADR 0019 |
| **2. Channel** (publish out) | Is it a place where we list or sell the site's things? | A module (`crates/modules/channel_<vendor>`), never the kernel | The site's own catalog or content is the source of truth; a mapping to the channel's format; sync through the scheduler; per-item sync status. Pull channels (the channel fetches a feed) are a read-only public route; push channels call the channel's API |
| **3. Source** (comes in) | Does it send us people or messages? | Intake → Party + timeline, with a `source` tag | Inbound webhook or poller normalized to one inbound type; nothing bypasses intake, so retention and redaction apply |
| **4. Display** | Do we only show it? | A theme block | No backend code (Enamad and Samandehi seals, an embedded map) |
| **5. Userland** | Is it scraping, bulk data or a lead engine? | Outside `ground`, using `/v1` | Not ported into the kernel (already the rule in `PRIMITIVES.md` and ADR 0019) |

A vendor may be more than one kind: Divar is a channel (ads) and a source (chat). Each kind is built separately and shares only the vendor's connection record.

**Capabilities (kind 1) today.** SMS, AI and messenger have traits. Payment and blob storage are to be built. **Analytics is not a capability:** there is no provider to swap and the data is ours, so it is the Metrics primitive (13), which replaces Umami. OTP login, the scheduler and the credit ledger are kernel features that *use* capabilities; they are not capabilities themselves.

**Port shapes that are fixed now**, because the existing sites already show them:
- **Payment** follows the gateway redirect: `request` → redirect → `callback` → server-side `verify`. A payment changes state only after `verify`, and `verify` is idempotent per payment intent.
- **Blob storage** supports two upload strategies: presigned direct-to-bucket (S3-compatible) and through the app (local disk, `onprem`). The port reports which one an adapter offers. A caller never assumes presigning exists.
- **Messenger** has an inbound half as well as `send`: webhook or poller, normalized to one update type, so several sites can share one platform bot through the control plane.

**Rules for every integration.**
1. **Official APIs only.** No scraping in a production build; scraping is userland (kind 5) at most. This applies to Divar and Torob in particular.
2. **Never inside the request path.** Every outbound call goes through the outbox or the scheduler, with an idempotency key, retry with backoff and an event-log entry. Payment redirects are the one exception, and they are recorded as a payment intent first.
3. **Credentials and caps per site**, through the Connections page (ADR 0019): our account by default, the site's own account as an option.
4. **Tests without a network.** A fake adapter plus the contract suite for each capability; recorded fixtures for each channel and source.
5. **Works `onprem` and through an internet cutoff.** Outbound work queues and resumes. A missing integration degrades a feature; it never stops the site.
6. **One crate per vendor**, with its licence stated, so the AGPL kernel carries no vendor code.
7. **A real consumer first.** An integration is built only when a named site or customer needs it. Until then it is a row in [`docs/roadmap/integrations.csv`](../roadmap/integrations.csv) with `status=parked`.

**The registry.** [`docs/roadmap/integrations.csv`](../roadmap/integrations.csv) has one row per vendor: kind, port, direction, whether an official API is confirmed, the consumer that asked, status and `onprem` behaviour. It links to the capability row in `matrix.csv` (`matrix_id`). **`matrix.csv` still decides priority. The registry only says where a vendor lives and what is known about it.** A new vendor name becomes a row in the registry, not a new design discussion.

**Why.**
- The kernel stays vendor-free: only kind 1 adds anything to it, and only as a trait.
- "Could a site swap it?" is the test that separates a port from a connector. Torob and Divar fail it, and treating them as ports would force a shared interface onto things that share nothing.
- Every pattern here already exists in the owner's code: smsgate→Kavenegar failover, Zibal verify-before-state in four apps, filetransfer's presigned multipart upload and rah-andaz's first-party event beacon. The ADR codifies them; it invents nothing.

**Rejected.**
- **Everything is a port.** Puts Divar, Torob and Moadian vocabulary in the kernel.
- **Everything is a module, with no kernel traits.** Loses failover across providers and the shared contract suite for SMS, AI and payments.
- **A plugin runtime (WASM) for integrations.** Already parked in `PARKING.md`; compile-time crates are enough until a third party writes one.

**Consequences.**
- Adds `docs/roadmap/integrations.csv`. `docs/roadmap/README.md` and the Layer 2 table in `docs/PRIMITIVES.md` point to it.
- The payment and blob traits are designed to the shapes above when their rows start (payments: Phase W; blob: row 1a).
- Analytics moves out of the "driver" framing. Its `matrix.csv` row (`analytics`) is unchanged.
- Facts about Divar (Kenar), Torob's feed, Neshan's API and other channels are recorded as `official_api=unverified` until someone checks the vendor's current documentation. Nothing is designed on an unverified row (roadmap README: "Channel and API capabilities are verified before anything is designed on them").
- Reversible: re-homing an integration means moving a crate, not migrating stored data.
