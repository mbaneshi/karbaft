# Many brands, many markets, one engine

**Date:** 2026-12-19 · **Status:** draft for the founder. Planning only: nothing here is built, and no code, DNS, server or provider account changes with this document. Written from the founder's chat of 2026-12-19.
**Builds on:** ADR 0018 (own infra cost), ADR 0019 (platform services and provider accounts), ADR 0020 (deployment model), ADR 0029 (the foreign lane), FD-38, FD-41, FD-50, `docs/runbooks/host-agent-production.md`, `docs/superpowers/plans/2026-12-17-native-coverage-plan.md`. **Related issues:** #196 (domains at scale), #421 (port all own sites), #474 (foreign lane).

## 1. The model in five sentences
1. There are three public brands: **karbaft.ir** (Iranian business owners, first target: dental clinics in Fars), **houshkar** (individuals and established businesses, a smart proactive assistant) and **aiautobiz** (outside Iran, on `foreign-host`).
2. Each brand is **completely separate**: identity, brand, strategy, go-to-market, accounts, trust marks, payment accounts and keys.
3. What is shared is **the founder, the infrastructure and the code core** (`karb`). Nothing else.
4. Each brand has **its own control room (dashboard) for the founder**, like the one karbaft.ir has today and may grow later.
5. When a brand needs a feature, it is added **on top of the core, and written down against that brand**: a brand's demand never silently becomes everyone's behaviour.

## 2. Everything is ours (FD-41, restated)
Capabilities are `karb` modules first. This includes publishing to social channels (the role Postiz would play), messaging relays, and any "backend as a service" role (the role Supabase would play): we do not run those products, we build the capability. What we cannot build stays behind an adapter: SMS gateways, payment gateways, language models, hosting. Adapters are thin code we write against a provider's API; a provider is replaceable, a product is not. AI helps us build whatever a brand needs; the product stays light, secure and customisable, which is the competitive advantage.

## 3. What each brand owns, and what is shared
| Thing | Shared | Per brand |
|---|---|---|
| Code core (`karb`, kernel, modules, ports) | yes | no |
| Infrastructure and host agent | yes (one model, several hosts) | no |
| Founder access | one person | no |
| Dashboard (control room view) | the code | one instance and view each |
| Domain zone for provisioned sites | no | yes (see 5) |
| Trust mark (Enamad or foreign equivalent) | no | yes |
| Payment account and merchant keys | may come from one *source*, never one *key* | yes |
| SMS, Bale/Telegram/WhatsApp bots, AI keys | may come from one source | yes |
| Copy, legal pages, pricing | no | yes |

A key that two brands could share is still issued twice: separate keys can be revoked, metered and audited separately (ADR 0019).

## 4. Two lanes, one adapter contract
Every site belongs to one lane, fixed at provisioning (ADR 0029). The `iran` lane keeps the Iranian-providers-only and no-foreign-runtime-dependency rules. The `foreign` lane (aiautobiz, `foreign-host`, later other markets) picks providers per client and market behind the **same adapter contracts**. Examples that will be needed there and are not built: a card-payment adapter (Stripe), messaging adapters (Telegram, WhatsApp, Instagram), foreign-language content. Reuse rule: a new market costs **new adapters and a lane flag**, not a fork. Each adapter ships with a contract test shared by all its implementations.

## 5. Per-site infrastructure: the gap
Every provisioned site must be able to set its own: domain, Bale bot, payment, SMS, and later more. Today (verified on `dev`, 2026-12-19):
| Need | State |
|---|---|
| Own domain per site | **Not built.** Sites run as `<name>.karbaft.ir` only. Moving a site to its own domain is a person's ticket (`docs/runbooks/host-agent-production.md`). Planned as #196 (wildcard certificate by DNS-01, custom domains with an ownership check); the feature registry marks it `coming`. ADR 0020 already warns that sites under one parent domain share cookie scope, which is another reason to give each customer its own domain. |
| Provision zone per brand | **One zone only.** The provisioning zone is a single control-room setting (`control_room.provision_zone = karbaft.ir`). A second brand needs its own zone (to be confirmed in code before design). |
| Connections per site (provider settings) | Provider config is per site today; the Connections page that lets an owner set them is deferred (ADR 0019). |
| Bale, SMS and payment providers | Adapters exist for Kavenegar, smsgate, Melli Payamak, Zibal, ZarinPal, Bale. Nothing exists for the foreign lane. |

## 6. Sites to bring onto KarBaft (#421)
Sample customer 7, sample customer 1, mbaneshi.ir, sample customer 2, webcad (browser CAD, already a feature), sample customer 41, dubaisup, plus the dental trio. For each, one decision is recorded: **own domain** or **subdomain**, and which brand it belongs to. Cut-over stays the founder's call: DNS by him, a rollback plan, a parity report he has seen. Sites that need their own domain wait for #196 or are moved by hand until it exists.

## 7. Operating tools: ArvanCloud API and MCP
ArvanCloud publishes a hosted MCP server and an API; both can create and change servers, DNS and storage, so they fit provisioning. Rules until the founder decides otherwise: a **separate machine user per purpose**, read-only first; the key is typed by the founder on the machine and never enters chat, issues, PRs or the repo; only the MCP connection is configured, not global agent rules; write tools need the founder's go per action. The page's instruction that an agent "completes all steps itself" is not followed. A production decision about tooling is deferred; this section only fixes the rules.

## 8. Order of work (proposed, one thing at a time)
0. Finish and ship the queued v0.18.12 scope; no new feature work until then.
1. **Start with houshkar** while karbaft.ir's trust mark is being fixed: its trust mark is ready, so it is the first brand to carry plans, terms and a payment gateway. Its legal blanks (seller name, address, phone, VAT status, city) come from the founder.
2. **Domains per brand and per site** (#196 first slice): a zone per brand, then custom domains with an ownership check.
3. **Per-site connections**: the settings a site owner or the founder uses for domain, bot, SMS and payment.
4. **Install on `foreign-host`** for aiautobiz with the foreign lane's S1. `foreign-host` is empty today, so it is a clean install; its size can be adjusted as needed. Founder's own go for every step on `foreign-host`.
5. Brand-specific features, each named against its brand (section 1, item 5).
6. Foreign adapters (payment, messaging) when aiautobiz's first contract needs them.

## 9. Questions for the founder (all three answered 2026-12-19)
1. ~~Does `foreign-host` run a database product today?~~ **Answered by the founder, 2026-12-19:** nothing runs on `foreign-host` at the moment, and every database we have is SQLite (one per site). `foreign-host`'s power, disk and setup can be adjusted if a brand needs it. So the foreign lane starts clean: one SQLite per site, no second database product.
2. ~~One control-room instance or one per brand?~~ **Decided by the founder, 2026-12-19: one instance per brand.** Complete separation, no new kernel work, and the foreign lane stays free of Iranian data. If operating several becomes heavy, add a read-only summary page that reads from each instance.
3. ~~Domain for each site, and its brand.~~ **Decided by the founder, 2026-12-19:** sites that already own a domain (sample customer 7, sample customer 1, mbaneshi.ir, sample customer 2 and similar) move to **their own domain**, by hand until #196 exists. Clinics and new demos start on a **subdomain** for preview, and take their own domain after the contract. Temporary previews do not matter for the brand column; the brand of each site is filled in when it is ported.

## 10. Not decided here
The data model of a "brand" in the control room, provider-account issuance per brand, the foreign messaging relay (own RFC), backup destinations for the foreign lane, and any pricing. Those need their own documents.
