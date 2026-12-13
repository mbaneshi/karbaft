# Plain-language lessons for owners. Short design

**Status: approved by the founder on 2026-12-13 (FD-45). Nothing is built.**
**Box:** 3 (customer space: each site's `/admin/`). **Drives:** #202, the teaching part of layers 2 and 3. **Follows:** the owner's first-run checklist (`2026-12-13-owner-first-run-checklist-design.md`, FD-43).

## Intent

The checklist tells a new owner what to do first. It does not explain the ideas behind a site, and a clinic or shop owner has never had to know them: what a domain is, who they pay for it, where the money goes when a customer pays online, what an SMS costs, what the AI does with their data. Today they would have to call us. The lessons explain each idea once, in everyday words, inside the dashboard they already use.

**Done when:** an owner can read, in their own dashboard and with no call to us, how a website works, what a domain is and how to buy one, and how payment, SMS and the AI work on their site.

## Goals, non-goals, anti-goals

- **Goal:** five short lessons on a «راهنما» page in the dashboard, each with the same shape, readable in two minutes on a phone.
- **Goal:** the founder can add a picture or a short screen recording to any lesson later without anything else changing.
- **Goal:** each lesson says truthfully what this product does; no general internet tutorial.
- **Non-goals:** the academy on karbaft.ir (later, from the same lesson files); help on every menu item (#177); lessons the owner can edit; search; progress, quizzes or certificates; lessons per industry; interactive "live preview" widgets.
- **Anti-goals:** jargon explained with more jargon; a lesson that promises something the product does not do; media that makes every site's binary heavy; anything loaded from another host.

## What the owner sees

A new menu item, «راهنما», opens a page of five cards:

```
راهنما
چیزهایی که خوب است دربارهٔ سایتتان بدانید. هر کدام دو دقیقه.

┌ سایت چطور کار می‌کند؟ ───────────────┐  ┌ دامنه چیست و چطور خریده می‌شود؟ ────┐
│ سایت شما چند صفحه است که روی یک      │  │ دامنه نشانی سایت شماست؛ مثل پلاک      │
│ رایانهٔ همیشه‌روشن نگه داشته می‌شود.  │  │ مغازه. سالانه اجاره می‌شود.            │
└──────────────────────────────────────┘  └──────────────────────────────────────┘
┌ پرداخت آنلاین چطور کار می‌کند؟ ──────┐  ┌ پیامک چطور کار می‌کند؟ ───────────────┐
┌ دستیار هوشمند چطور کار می‌کند؟ ──────┐
```

A card opens its lesson. Every lesson has the same parts, in this order:

1. **The question** as the title, and **the answer in one sentence**.
2. **An everyday comparison** (a shop's street number, a card reader on the counter, a post office).
3. **How it goes, step by step:** three to five short steps.
4. **Your part / our part:** two short lists, what the owner does and what Karbaft does for them.
5. **Words you will hear:** two to four terms, each with one plain line (DNS, درگاه, سرشماره, …).
6. **A picture or a short recording**, only when the founder has given one. With none, nothing is drawn: no empty frame.
7. **A link to the screen** where the thing is set up, when there is one.

The settings screens for the site, notifications and the assistant, and the wallet page, each get one small link, «این چیست؟», to their lesson. The first-run checklist card gets one line linking to the guide.

## The five lessons

| id | Title | Linked from |
|---|---|---|
| `website` | سایت چطور کار می‌کند؟ | Settings → Site; the checklist card |
| `domain` | دامنه چیست و چطور خریده می‌شود؟ | Settings → Site |
| `payment` | پرداخت آنلاین چطور کار می‌کند؟ | Wallet |
| `sms` | پیامک چطور کار می‌کند؟ | Settings → Notifications |
| `ai` | دستیار هوشمند چطور کار می‌کند؟ | Settings → Assistant |

The texts are written in the build and are ours, the same on every site. They are our voice to customers, so the founder reads the five texts once in the build PR. Every "our part" line must be true of the product on the day it ships (who the payment provider is, what the wallet is charged for, what SMS is and is not sent, what the AI sees). A sixth lesson is one more file.

## Approaches

The founder chose where lessons live: **inside every site's dashboard**, not as pages on karbaft.ir (2026-12-13). Lessons then ship with the product, work on a mini PC with no internet, and depend on nothing outside the site. The cost, accepted: new media reaches sites with a release, placed by us, not uploaded by the founder in a dashboard.

How they are stored, my call:

1. **One data file per lesson in the dashboard's source, one component that draws any lesson (chosen).** A lesson is a typed object with the seven parts above. No new dependency, no server change, no kernel change. The fixed shape keeps every lesson short and alike, and a new lesson is a new file.
2. **Markdown files rendered in the dashboard.** Freer to write, but the dashboard has no Markdown renderer, so it needs a new dependency or a build step, and free-form text drifts away from one shape.
3. **Lessons as pages the starter pack seeds into each site.** Wrong owner: they would be the customer's content, editable and deletable, and `pack apply` only adds what is missing, so we could never correct a lesson.

## Constraints

- No kernel file changes and no server change: the lessons are part of the dashboard.
- No new dependencies. Nothing is loaded from another host.
- Persian, right to left, usable at phone width; the lesson view is a catalog entry (FD-27).
- **Media ships inside the binary of every site**, so it has a budget: at most 400 KB per lesson and 2 MB in total, checked by a test. The founder can hand over any format (a GIF, a screen recording); it is converted to a small image or a short muted video before it is placed. A moving picture does not start on its own for someone who asked their device for reduced motion.
- "Live preview" pieces are not built. The lesson's link to the real screen stands in for them; the shape leaves room for one later.
- The lessons are the same for every role that can open the dashboard; they show no data of the site.

## Left to the builder

- The five texts, in plain Persian, each checked against the product.
- Where «راهنما» sits in the menu.
- The exact place of «این چیست؟» on each screen.

## Acceptance

1. The menu shows «راهنما»; the page lists the five lessons; each opens.
2. Every lesson shows the question, the one-sentence answer, the comparison, the steps, the two lists and the words.
3. A lesson with no media draws no frame for it; with a file in place it shows it, with a text alternative.
4. The four screens and the checklist card link to the right lesson.
5. With the network limited to the site itself, every lesson and its media load.
6. Phone width and desktop, light and dark: readable, and clean under the accessibility check.
7. A test fails when the lessons' media passes the budget.

## After this

The academy on karbaft.ir is made from the same lesson files, so nothing is written twice. Help on every menu item is #177.
