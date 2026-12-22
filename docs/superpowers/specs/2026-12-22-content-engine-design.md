# Content engine: every site writes, publishes and learns from its own content

> **Status:** draft for the founder's approval. The direction was approved on 2026-12-15 (FD-49). The first design (pull request #362) was closed without merging and was written before the seven primitives; this is that design, rewritten on them. Nothing is built on it until the approval is recorded here.
> **Tracking:** #361 (the content engine), its slices #387 to #391, and #802 (the starting brief with the studio). Work packages: L0 (this file), L1, L2 and L3 in `docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`.
> **Box (FD-24):** engine and customer space. A site plans, writes and publishes its own content.

## 1. Intent

Every business site, Karbaft's own first, becomes a content engine. It knows the business from the site's own records. It drafts content in the business's voice, shows the draft to the owner, publishes what the owner approves to the site and to the business's Bale channel, and measures what worked.

Content is how a small business is found, and the owner has no time to write it. The founder already runs this loop by hand for Karbaft; the product turns that routine into a feature of every site.

## 2. Goals and limits

- **Goals:** content grounded in the business's real records; one piece written once and adapted per channel; the owner's approval before anything goes out; publishing to the site and Bale with no copy and paste; cost visible in the wallet and capped; results measured per post and per channel.
- **Not now:** our own image or video models; social listening; advertising; replies on social channels; a general workflow builder.
- **Never:** text that could belong to any business; anything published without a person's approval; a foreign service on a site's critical path (FD-21, ADR 0029); personal data in a prompt, a post, an event or a log; a model's name written in code.

## 3. What the content engine stands on

The seven primitives are on `dev`. Each part of the design uses one of them and adds no second mechanism.

| Need | Primitive | Record |
|---|---|---|
| Read the business without personal data | Read projection: a field marked `x-agent` gets generated `<type>.read` and `<type>.find` | ADR 0050 |
| Show a draft to the owner and act only on approval | Proposal and the inbox; `submit` with a dry run | ADR 0037 |
| Make a draft in steps, for a named owner, within a budget | Run with an owner; a workflow is data | ADR 0051 |
| Start work when something happens | Subscription | ADR 0049 |
| Call a model | The AI gate: the site's setting, redaction, the wallet, failover, one telemetry row | ADR 0052 |
| Publish at a set time, once | Run-once job with a key; the outbox for a send | ADR 0042 |
| Keep the versions of a piece | Versioned documents | ADR 0043 |

## 4. Design

### 4.1 The business as safe reads (slice 1, #387; package L1)

An agent reads the business through the read projection. The record types that describe the business and hold no personal data mark the fields an agent may read: posts, FAQ items, the services a clinic books, shop products and what else is of that kind. A lead, a booking, a CRM contact and an end user are not marked beyond what is marked today. Every marked field is on the reviewed list `AGENT_READABLE`, so a new mark is a reviewed change.

There are no general list and get commands. Two reads are added by hand because no single record gives them: `knowledge.search`, which exists, and `analytics.summary`, the top pages and sources of the last 30 days as counts with no visitor ids. The chat assistant is offered these reads; a read needs no approval.

### 4.2 Posts ready to share (slice 1, #387; package L1)

A post gains an excerpt, a cover (a stored file's id), tags, a category, an author name, and its own title and description for search. All are optional, so every stored post still loads. The public page gains what the `seo` module does not already give of: a link-preview card, a canonical address, article data for search engines, a feed at `/rss.xml` of published posts, and related posts by tag. A post's address and series follow `2026-12-20-long-form-content-series-and-addresses.md`.

### 4.3 Channels and publishing, by hand first (slice 2, #388; package L2)

A new module, `content`, holds a `channel_profile` record (channel, handle, voice, enabled) and one port, `Publisher`: publish a piece at a time and get a receipt; withdraw by that receipt. Two adapters:

- **`site`:** the post becomes published at its time, by a run-once job.
- **`bale_channel`:** the message is sent through the outbox by the site's own Bale bot, which the owner adds to the channel as an admin. The message id is kept so the post can be withdrawn.

Each publish is one command, so it is permissioned, logged, retried and can be held. For an agent the command is `Ask`: it can only become a proposal. A site with no Bale channel still publishes to the site. Channels outside Iran are the foreign lane's (slice 5, #391) and are not part of a site.

### 4.4 A drafted post (slice 3, #389; package L3)

The owner asks for a post about one of the business's real services. That starts a run of a workflow shipped with the `content` module, for that owner:

1. **Read:** fixed steps call the generated reads.
2. **Draft:** one model step, through the AI gate, writes the piece from a prompt file. The draft names the reads it used.
3. **Propose:** the run files the post as a proposal. The owner sees the full text in the inbox, may edit it, and approves or rejects.
4. **Publish:** on approval the post is created and section 4.3 publishes it.

Nothing reaches the site or a channel without that approval. A site whose AI setting is `off` drafts nothing and says why. The run's cost shows in the wallet, and the run's journal records which prompt and which model made the draft.

### 4.5 Prompts and their evaluation (slice 3, #389)

One prompt per content type, with its rules (Persian, no invented facts, name the read each claim came from, no personal data), an output shape that is checked on return, and a small evaluation set. The first version is a prompt file in the workflow's folder, which ADR 0051 already gives. Prompt packs as data are the skills plan (H10, draft #785); this design points at it and does not repeat it. The Persian case set (#782) is the yardstick for choosing a model and for changing a prompt.

Model choice stays out of code: a content task names a class of model, and the site's configuration maps the class to providers, Iranian or local first.

### 4.6 Starting without being asked (slice 4, #390)

Later, a subscription starts the same run: for example, a new service with no post yet. Goals that plan content over weeks are stage 11 of the primitives program and come last in the founder's order.

### 4.7 Measure and learn (slice 4, #390)

Each published piece carries a campaign tag in its links, and the site's own analytics attribute visits, leads and sales to posts and channels. The owner gets one line in the weekly digest, and the next plan reads these numbers through `analytics.summary`.

## 5. Slices, in order

| # | Issue | Package | What a business owner gets | Model |
|---|---|---|---|---|
| 1 | #387 | L1 | The assistant answers from the business's real records; posts carry what a link preview and a feed need | No |
| 2 | #388 | L2 | One post, written by hand, goes to the site and the Bale channel at a set time, and can be withdrawn | No |
| 3 | #389 | L3, H10 | A drafted post waits in the inbox; one approval publishes it | Yes |
| 4 | #390 | later | Drafts start from events and goals; results are measured | Yes |
| 5 | #391 | foreign lane | Channels outside Iran, from the foreign host | Yes |

## 6. Approaches considered

| Approach | Verdict |
|---|---|
| Content as runs, proposals and a publisher port, on the primitives (this file) | Chosen: it adds one module and no new mechanism |
| Extend the chat assistant to write and post | A conversation is not a durable, scheduled, approved workflow |
| Run an outside social-media tool beside the site | Against FD-41, and it puts a foreign-facing service on the site's host |

## 7. Decisions for the founder

| # | Question | Default |
|---|---|---|
| C1 | Approve this design | Yes, with amendments noted on the pull request |
| C2 | Which records an agent may read in slice 1 | Posts, FAQ items, bookable services and shop products; nothing about a person |
| C3 | Which bot posts to a business's Bale channel | The site's own bot, added by the owner as an admin; the shared hub bot never posts to channels |
| C4 | May a post ever be published without a person's approval | No. Every publish by an agent is a proposal |
| C5 | Where the first real post is published | Karbaft's own site and Bale channel, only on the founder's go |

**Approval:** _not yet recorded._
