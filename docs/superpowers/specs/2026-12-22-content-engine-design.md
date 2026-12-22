# Content engine: every site writes, publishes and learns from its own content

> **Status:** draft for the founder's approval. The direction was approved on 2026-12-15 as FD-49; that row was written on the branch of the first design (pull request #362, closed without merging) and is not on `dev`, so the approval of this file is what records it. The first design was written before the seven primitives; this is that design, rewritten on them and checked against the code on `dev`. Nothing is built on it until the approval is recorded here.
> **Tracking:** #361 (the content engine), its slices #387 to #391, and #802 (the starting brief with the studio). Work packages: L0 (this file), L1, L2 and L3 in `docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`. **Where the lane map's briefs for L1, L2 and L3 differ from this file, this file wins** (section 5 holds the slice definitions).
> **Box (FD-24):** engine and customer space. A site plans, writes and publishes its own content.

## Decisions for the founder

Approving this pull request approves the design. Five questions are open; each has a default the design is written for.

| # | Question | Default |
|---|---|---|
| a | May the agent read the text of published posts and FAQ answers | Yes, published rows only. This text goes to the model as the owner wrote it, apart from phone numbers, emails and card numbers |
| b | A draft the owner wants changed | In the first version the owner rejects it and asks again with a note. A draft is not edited in place. A draft waits 7 days |
| c | One approval for the site and the Bale channel together, or one each | One each |
| d | Who pays for a draft, and how it is bounded | The site's wallet pays; a monthly cap on drafts; the cost is shown on the draft's card |
| e | Bale, first version: a channel post cannot be taken back from here, and the card says so | Accepted |

Already settled, and kept: the site's own Bale bot posts to the channel, never the shared hub bot; nothing an agent wrote is published without a person's approval; the first real post goes out on Karbaft's own site and channel, only on the founder's go.

**Approval:** _not yet recorded._

## 1. Intent

Every business site, Karbaft's own first, becomes a content engine. It knows the business from the site's own records. It drafts content in the business's voice, shows the draft to the owner, publishes what the owner approves to the site and to the business's Bale channel, and measures what worked.

Content is how a small business is found, and the owner has no time to write it. The founder already runs this loop by hand for Karbaft; the product turns that routine into a feature of every site.

## 2. Goals and limits

- **Goals:** content grounded in the business's real records; one piece written once and adapted per channel; the owner's approval before anything goes out; publishing to the site and Bale with no copy and paste; cost visible in the wallet and capped; results measured per post and per channel.
- **Not now:** our own image or video models; social listening; advertising; replies on social channels; a general workflow builder.
- **Never:** text that could belong to any business; anything published without a person's approval; a foreign service on a site's critical path (FD-21, ADR 0029); personal data in a prompt, a post, an event or a log; a model's name written in code.

## 3. What the content engine stands on

The primitives are on `dev`. Each part of the design uses one of them as it is today; where the design needs more than the code gives, section 5 names the new work and its owner.

| Need | Primitive, as built | Record |
|---|---|---|
| Read the business without personal data | Read projection: a field marked `x-agent` gets generated `<type>.read` and `<type>.find` | ADR 0050 |
| Show a draft to the owner and act only on approval | Proposal and the inbox. A proposal pins a hash of its exact command and input, so it is approved or rejected as filed. It waits 24 hours by default | ADR 0037 |
| Make a draft for a named owner, within a budget | Run with an owner. A workflow is data: fixed command steps and at most one model step, which is the last step. It names the role it runs in | ADR 0051 |
| Start work when something happens | Subscription | ADR 0049 |
| Call a model | The AI gate: the site's setting, redaction of phone numbers, emails and card numbers, the wallet, failover, one telemetry row | ADR 0052 |
| Publish at a set time, once | Run-once job with a key; the outbox for a send, which delivers at least once | ADR 0042 |

A post is a record, not a versioned document (ADR 0043 covers pages and compositions), so a post keeps no version history in this design.

## 4. Design

### 4.1 The business as safe reads (slice 1, #387; package L1)

An agent reads the business through the read projection. The record types that describe the business and hold no personal data mark the fields an agent may read: FAQ items, the services a clinic books, shop products, and posts. A lead, a booking, a CRM contact and an end user are not marked beyond what is marked today. Every marked field is on the reviewed list `AGENT_READABLE`, so a new mark is a reviewed change. Decision (a) covers the free text among these fields.

The generated reads return every row of a type, published or not, and that stays: the owner's own assistant must keep answering "which of my products are not published yet?", and `published` is a marked field for exactly that. For the content engine, "published rows only" under decision (a) holds by construction: the reading is done by the workflow's fixed command steps, with the filter `published = true` written in the workflow file, and the writer's role is given no read tool of its own. Everything that workflow can see is therefore published. It needs only that `published` is a marked field on each type it reads, which is true for products; L1 marks it on posts and FAQ items.

The general rule is a separate slice and not part of this design: a type declares which of its rows are public, and a caller that does not act for an owner (an outside agent's key, a visitor-facing assistant) gets only those. It is a kernel change behind the founder's label.

`post` is a kernel type, so marking its fields is a kernel line and needs the founder's `core-change` label; the marks on module types (`faq_item`, `service`, `shop_product`) do not.

There are no general list and get commands. Two reads are added by hand because no single record gives them: `knowledge.search`, which exists, and `analytics.summary`, the top pages and sources of the last 30 days as counts with no visitor ids. The chat assistant is offered these reads; a read needs no approval.

### 4.2 Posts ready to share (slice 1, #387; package L1)

A post gains an excerpt, a cover (a stored file's id), tags, a category, an author name, and its own title and description for search. All are optional, so every stored post still loads. These are kernel fields and travel with the label above. The public page gains what the `seo` module does not already give: a link-preview card, a canonical address, article data for search engines, a feed at `/rss.xml` of published posts, and related posts by tag. A post's address and series follow `2026-12-20-long-form-content-series-and-addresses.md`.

### 4.3 Channels and publishing, by hand first (slice 2, #388; package L2)

A new module, `content`, holds a `channel_profile` record (channel, handle, voice, enabled) and one port, `Publisher`: publish one piece and get a receipt. Two adapters:

- **`site`:** the post becomes published, now or at a set time through a run-once job with a key. Taking it back is the ordinary edit that unpublishes the post.
- **`bale_channel`:** the text is sent through the outbox by the site's own Bale bot, which the owner adds to the channel as an admin.

The first version of the Bale adapter sends text only and does not take a post back. The messenger port today sends text and reads updates; it has no delete and no photo, and the outbox does not keep the provider's message id. Withdrawing a channel post, and a cover picture with the text as its caption, therefore need the port and the outbox to grow: a kernel change with the founder's label, listed in section 5 as its own later piece and built by nobody before that label is asked. Until then the publish screen and the approval card say that a channel post cannot be taken back from here (decision e).

The outbox delivers at least once: a send the provider accepted whose answer was lost is sent again. The same post can therefore appear twice in a channel on rare retries; the publish screen shows each send and its state.

Each publish is one command, so it is permissioned and logged. A person who holds the module's publish permission runs it directly. For anything that is not a person the command is `Ask`. A site with no Bale channel still publishes to the site. Channels outside Iran are the foreign lane's (slice 5, #391) and are not part of a site.

### 4.4 A drafted post (slice 3, #389; package L3)

The owner asks for a post about one of the business's real services.

**The start command** (`content.draft.start`, module `content`): takes the subject and an optional note from the owner. It answers at once, in words, when a draft cannot start: the site's AI setting is `off`, the workflow is not switched on, the month's cap on drafts is reached, or the wallet cannot cover one. This message belongs here because a run on a site with AI off does not start and says nothing by itself.

**The workflow** is data: a workflow file and a prompt file. They ship in the repository with the `content` module, and a person copies them into the site's engine folder and switches the workflow on, as with the lead follow-up; that person is its owner, and every run acts for them and never above them. The workflow names its role, `content_writer`, which the site's engine configuration defines: its one tool is the command below; it has no read tool, and the fixed steps do the reading, and its tier for that command makes every use of it a proposal. (`AGENT_PROPOSES` governs what the chat assistant may propose; a run proposes through its role's tools and tiers.)

1. **Read:** fixed command steps call the generated reads for the subject, each with the filter `published = true`.
2. **Draft and propose:** the one model step, last, writes the piece through the AI gate and files it as a proposal of one command. The draft names the reads it used.

Nothing runs after the model step, so one approval can do only what one command does. That command is new and belongs to package L3:

**`content.post.publish_new`** (module `content`, `Ask`, with a dry run; no kernel change): creates the post from the proposal's exact text and publishes it on the site, in one transaction. Its card in the inbox shows the full text, the line "approving this publishes the post on the site", and the cost of the run that wrote it.

The owner approves or rejects the card as filed. To change a draft, the owner rejects it and starts again with a note (decision b); editing a pending draft in place would need a new path in the proposal store and is not part of this design. Once published, the post is an ordinary post and the owner edits it as any other.

**The Bale channel** is a second act (decision c). In the first version the owner sends the published post to the channel from the post's screen with L2's publish command: one action by a person, with the note that it cannot be taken back. A proposal for the channel filed without being asked comes with slice 4, as a subscription on the post's publication.

**How long a draft waits.** A content draft waits 7 days. The engine's approval lifetime (`budgets.approval_ttl_hours`) is one value for the whole site today; L3 either sets it for a site that uses content or adds a lifetime per workflow in the engine crate (not the kernel), and says which in its plan.

**Money.** The site's wallet pays for each draft through the AI gate, whether the draft is approved, rejected or left to expire. `content.draft.start` enforces a monthly cap on drafts, a site setting. The run's journal records which prompt and which model made the draft.

### 4.5 Prompts and their evaluation (slice 3, #389)

One prompt per content type, with its rules (Persian, no invented facts, name the read each claim came from, no personal data), an output shape that is checked on return, and a small evaluation set. The first version is the prompt file in the workflow's folder, which ADR 0051 already gives. Prompt packs as data are the skills plan (H10, draft #785); this design points at it and does not repeat it. The Persian case set (#782) is the yardstick for choosing a model and for changing a prompt.

The returned shape is checked; the language and quality of the text are judged by the owner on the card, and by the case set when a prompt or a model changes. Prompts are Persian in the first version.

Model choice stays out of code: a content task names a class of model, and the site's configuration maps the class to providers, Iranian or local first.

### 4.6 Starting without being asked (slice 4, #390)

Later, a subscription starts the same run: for example, a new service with no post yet. A second subscription, on a post's publication, files the channel proposal of 4.4. Goals that plan content over weeks are stage 11 of the primitives program and come last in the founder's order.

### 4.7 Measure and learn (slice 4, #390)

Each published piece carries a campaign tag in its links, and the site's own analytics attribute visits, leads and sales to posts and channels. The next plan reads these numbers through `analytics.summary`. A regular summary to the owner is new work of this slice; no weekly digest exists today.

### 4.8 What the owner must be able to rely on

- **Approval means publication.** `content.post.publish_new` puts the post live at once, and its card says so. The plain `post.create` with `published: true` would also go live on approval; the `content_writer` role is not given `post.create`, so a draft can reach the site only through the command whose card states it.
- **What the model sees.** The gate hides phone numbers, emails and card numbers. Posts and FAQ answers are free text and may name a customer (a testimonial, a case). Under decision (a) that text reaches the model as written; only published rows are read.
- **What a draft costs.** A rejected or expired draft is paid for like an approved one. The card shows the cost, and the monthly cap bounds the total.
- **The channel.** A channel post cannot be taken back from the product in the first version, and a rare retry can post it twice.

## 5. Slices, in order

These definitions replace the lane map's briefs where they differ.

| # | Issue | Package | What a business owner gets | Kernel change | Model |
|---|---|---|---|---|---|
| 1a | #387 | L1, first piece | The assistant can be given the FAQ and the bookable services; a feed of published posts at `/rss.xml` | No | No |
| 1b | #387 | L1, second piece | The assistant answers from the business's real records, posts included; posts carry what a link preview needs; `analytics.summary` | Yes: the reads in the assistant's toolbox, the post's new fields and marks, the daily counts | No |
| 2 | #388 | L2 | One post, written by hand, goes to the site now or at a set time, and to the Bale channel as text, each by one action of a person | No | No |
| 2b | #388 | L2, later piece | A channel post can be taken back, and carries the post's cover | Yes: delete and photo on the messenger port, the provider's message id kept by the outbox | No |
| 3 | #389 | L3, H10 | A drafted post waits in the inbox for 7 days with its cost; one approval publishes it on the site; one more action sends it to the channel | No (`content.draft.start`, `content.post.publish_new`, the workflow, the prompt, the `content_writer` role; a lifetime per workflow in the engine crate if chosen) | Yes |
| 4 | #390 | later | Drafts and channel proposals start from events and goals; results are measured and summarised | To be planned | Yes |
| 5 | #391 | foreign lane | Channels outside Iran, from the foreign host | To be planned | Yes |

Differences from the lane map's briefs, in one place:

- **L1:** marking `post` and adding its fields is kernel work and needs the label; the brief's no-kernel part is piece 1a only.
- **L2:** the brief's "withdrawn from both", "the message id is stored" and the cover picture (L2-3, L2-4) move to piece 2b, behind the label. Piece 2 is text only, with no withdraw from the channel.
- **L3:** the brief's "the post is created, and L2 publishes it to the site and the Bale channel" from one approval, and "`post` opting in to proposals (`AGENT_PROPOSES`)", are replaced by section 4.4: one new command that creates and publishes on the site, a role with tiers, and the channel as a second act. Its test holds that nothing reaches the site before the approval and nothing reaches the messenger without a person's action.

## 6. Approaches considered

| Approach | Verdict |
|---|---|
| Content as runs, proposals and a publisher port, on the primitives as built (this file) | Chosen: one module, two new commands, no new mechanism |
| One approval that also sends to the channel | Needs a step after the model step, or one command that publishes to both; decision (c) keeps the two acts apart |
| Approval saves an unpublished post for the owner to edit and publish by hand | Gives editing for free, at the price of a second step before anything is live; open to the founder under decision (b) |
| Extend the chat assistant to write and post | A conversation is not a durable, scheduled, approved workflow |
| Run an outside social-media tool beside the site | Against FD-41, and it puts a foreign-facing service on the site's host |
