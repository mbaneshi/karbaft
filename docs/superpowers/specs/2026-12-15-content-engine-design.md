# Content engine: every site writes, publishes and learns from its own content

> **Status:** direction approved by the founder on 2026-12-15 (FD-49, which amends FD-37's deferral of social publishing). The design below is a **draft for approval**. Nothing is built from it until it is approved. Order of work: FD-42 (AI last), so slices 1 and 2 come first.
> **Tracking:** #361 (this design). It builds on #359 (AvalAI capabilities), #326 (goals, background agent, triggers), #297 (files and voice in chat), #293 (media pipeline), #333 (owner interview), #182 (approval UX) and #312 (WordPress AI gap).

## 1. Intent

Every business site, Karbaft's own first, becomes a content engine. It knows the business: profile, products, services, bookings, leads and visits. It proposes content, drafts it in the business's voice, gets the owner's approval, publishes to the site and the business's Bale channel, then measures what worked. Other channels (Instagram, Telegram, WhatsApp, X, LinkedIn) come later through an in-house publisher on the founder's server abroad (`ger`), never from the site itself.

**Why:** content is how a small business gets found (FD-43 puts "content before landing"), and the owner has no time to write it. The founder already hand-runs this loop for Karbaft (`karbaft-ops/content`, channel profiles as data), so the product version turns a proven manual routine into a feature every customer gets.

## 2. Goals, non-goals, anti-goals

- **Goals:** content grounded in the business's real data; one piece written once and rendered per channel; owner approval before anything goes out; publishing to the site and Bale with no copy-paste; cost visible and capped (wallet); results measured per post and per channel.
- **Non-goals (now):** our own image or video generation models; social listening; ad campaigns; a general workflow builder; auto-reply on social channels (the unified inbox, #324, is separate).
- **Anti-goals:** generic AI filler that could belong to any business; anything published without a human; a foreign API on the site's critical path (FD-21); personal data (patients, leads) in prompts or posts; model names hard-coded in code.

## 3. What exists (`dev` @ 9163794)

| Piece | State | Gap for content |
|---|---|---|
| Site assistant (`core::agent::turn`), dashboard + Bale | Live. Tools: `read__pages`, `read__page`, `read__brain`, and only the four page commands in `SIMULATED_COMMANDS`, each queued as a changeset for approval | **It can't read business data**: no products, posts, services, bookings, CRM or analytics. Entity CRUD commands are create/update/delete only (no list/get), and `knowledge.search` exists but is filtered out of the toolbox |
| Agent engine (`crates/engine`) | Built, idle: durable runs, roles in TOML, model classes routed AvalAI → local, budgets, risk tiers, approvals (ADR 0025), kill switches | No production roles; nothing starts runs (#326); role `skills` are "not enforced in phase A", so there's nowhere to keep prompts |
| `openai_compat` provider | Chat with tool calling; one model per `[[ai]]` entry | Text only; no structured-output mode, vision, image or embeddings (#359) |
| Bale provider | `sendMessage`, text only | No `sendPhoto`/`sendDocument`, no channel publishing |
| Posts | title, slug, Markdown body, published, published_at; sitemap | No excerpt, cover, tags/categories, author or series; no Open Graph, canonical, article JSON-LD or RSS (JSON-LD exists only on shop products) |
| Analytics (bazdid) | Own visitor analytics | Not tied to posts or channels (no campaign tags) |
| Channel profiles | Ops kit outside the product (`channels.json`, card renderer) | Not in karb |

## 4. Design

Six parts. Each is a seam with one job, and AI-heavy parts plug into seams that already exist (engine, approvals, wallet, provider gateway).

### 4.1 Business-context tools (read-only)
Generic read tools over entities: `entity.list` (filter, sort, limit, chosen fields) and `entity.get`. Add `knowledge.search`, `shop.catalogue.read`, and `analytics.summary` (top pages, sources, last 30 days) to the toolbox. Fields marked personal in the entity definition are redacted or left out unless the role declares `reads_sensitive` and the policy allows it (Rule of Two, already in engine config). Reads need no approval; writes stay changesets.
*This serves the assistant, CRM intelligence and the background agent too, not just content. It is not AI work, so it may land before FD-42's AI step.*

### 4.2 Model classes, not model names
Content tasks map to engine model classes: `writer` (long Persian text), `cheap` (classification, titles, tags), `vision` (alt text, image understanding), `embed` (related posts, dedup of ideas), later `image` (cover cards only, if measured to help). `routing.toml` maps each class to AvalAI first and the local model second. Model names live only in config, refreshed from AvalAI's `/v1/models` and priced through the existing cost model (`engine::credit`). The model for each class is chosen by the evaluation in 4.3, not by taste.

### 4.3 Prompts as versioned data, with evaluation
One **prompt pack** per content type: blog post, product description, service page, Bale post, Instagram caption, SMS. Each pack holds:
- a system prompt with rules (Persian, no invented facts, cite the tool result each claim came from, no personal data);
- the inputs it pulls: the brain (voice, audience, services), the channel profile, and the tool results;
- an **output JSON schema** (title, excerpt, body, tags, alt texts, call to action, sources), validated on return and retried once on failure;
- 2–3 few-shot examples per industry pack;
- a small **evaluation set** (inputs plus a rubric): factual grounding, voice match, Persian quality, length, SEO fields.

Prompt packs are files hashed like engine config (`ConfigHash`), so every draft records which prompt version and model made it. Industry packs ship their own examples. Changing a prompt means rerunning its evaluation set, and the owner's approve/edit/reject rate is the live metric.
*This is where the engine's unenforced `skills` field becomes real: a role names the prompt packs it may use.*

### 4.4 The pipeline as engine roles
A `content_writer` role on the engine, started by the owner ("write a post about …"), by a schedule, or by the background agent noticing "no post in 2 weeks" (#326):
1. **Plan:** read business context, propose 3–5 ideas tied to goals and real offerings.
2. **Draft:** the owner picks one; the role writes the canonical piece (structured, with sources).
3. **Adapt:** one variant per enabled channel profile: length, tone, hashtags, card.
4. **Approve:** one approval covers the piece and its variants (engine approvals; Bale one-tap link, #182). The owner can edit before approving.
5. **Publish** (4.5) at the chosen time.
Budgets cap each run in the wallet; the journal is the provenance record; kill switches already pause it.

### 4.5 Publishers: one port, three adapters
`Publisher` port: `publish(variant, when) -> receipt`, `withdraw(receipt)`.
- **`site`:** creates or updates a post with `published_at` (scheduling comes free). Needs the post fields from 4.6.
- **`bale_channel`:** posts to a Bale channel where the business's bot (or the shared hub bot) is an admin; needs `sendPhoto` with a caption and a stored message id for withdrawal. Karbaft's own channel first.
- **`relay` (later, RFC):** sends the approved variant to an in-house publisher on `ger` (a Postiz-like service we build, FD-41), which posts to foreign channels. The site keeps working if `ger` is unreachable: the variant waits in the outbox, and the critical path stays Iranian. This also serves aiautobiz outside Iran.
Each publish is a command (so it is permissioned, logged and approvable), and the outbox gives retries.

### 4.6 Content model and SEO basics (no AI)
Posts gain: excerpt, cover image (a storage media id), tags, category, author, series, and SEO fields (meta title, description). Public pages gain Open Graph and Twitter cards, canonical URLs, article JSON-LD, an RSS feed, and related posts (by tags now, by embeddings later). A channel profile becomes an entity: channel, handle, voice, card style (colours from the site theme), enabled.

### 4.7 Measure and learn
Each published variant gets a campaign tag (`?utm_source=bale&utm_campaign=<post>`), and bazdid attributes visits, leads and sales to posts and channels. The background agent reads this when it plans the next ideas, and the owner gets one line in the weekly digest.

## 5. Approaches considered

| Approach | Trade-off | Verdict |
|---|---|---|
| **A. Content as engine roles + prompt packs + publisher port** (this doc) | Reuses durable runs, approvals, budgets and provenance; more upfront structure | **Chosen**: the engine was built for exactly this, and it is idle |
| B. Extend the live chat assistant to write and post | Fastest demo | No durability, scheduling or multi-step approval; mixes a conversation with a production workflow |
| C. Run Postiz or another open-source tool next to karb | Many channels at once | Breaks FD-41 (build in-house) and puts a foreign-facing service on the site host; kept only as a reference for the `ger` publisher |

## 6. Slices, in order

1. **Business-context read tools** (4.1) + **post model and SEO** (4.6): no AI; every site benefits now.
2. **Channel profiles in the product** + **Bale channel publisher** + **`site` publisher** (4.5), with manual content: Karbaft dogfoods on its own Bale channel.
3. **Prompt packs and evaluation** (4.3) + **`content_writer` role** (4.4), started by the owner. Gated on #359's Persian accuracy check and redaction.
4. **Triggers from goals** (with #326) + **measurement** (4.7).
5. **`ger` relay publisher** (RFC first; the `ger` relay memo and #324 share its transport).

## 7. Left to the builder

Exact tool schemas and the redaction field list; the eval rubric wording; card rendering (server-side, per `docs/research/2026-12-13-render-and-browser-tools.md`); whether Bale posting uses each business's own bot or the hub bot (decide in slice 2 from Bale's admin rules).
