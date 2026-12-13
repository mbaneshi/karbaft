# Owner's first-run checklist. Short design

**Status: approved by the founder on 2026-12-13 (FD-43), with two changes: what the starter pack seeded does not tick a step, and the pack ships a privacy draft. Nothing is built.**
**Box:** 3 (customer space: each site's `/admin/`). **Drives:** #202, first layer only. **Why now:** FD-42 says no preview link goes to a customer before owner onboarding exists, so this is the gate before the first handover.

## Intent

A new owner opens `/admin/` for the first time. Today the first page is the operator's status page: health checks, migrations, backup age, provider spend. It tells a non-technical owner nothing about what to do. The checklist tells them the few things to do first and takes them to each one.

**Done when** (from #202): a new owner reaches a published edit and a first post with no call to us.

## Goals, non-goals, anti-goals

- **Goal:** six steps, each one click from the place it is done, each ticking itself when done.
- **Goal:** the same list is readable from outside the site through its API, so the future customer portal can show progress without a second implementation.
- **Non-goals:** the academy; help on every menu item (#177); a tour or overlay; steps contributed by modules; any change to what owners can do.
- **Anti-goals:** a checklist the owner must maintain by hand; a step that can never be ticked on a site that does not need it; nagging after it is finished.

## What the owner sees

At the top of the dashboard's first page, above the status cards, for the owner only:

```
شروع کار با سایت شما                                    ۲ از ۶ انجام شد
─────────────────────────────────────────────────────────────────────
✓  نام و شعار سایت را بنویسید
✓  راه‌های تماس را در سایت بگذارید
○  نشان (لوگو) خودتان را بگذارید                              [انجام]
○  متن حریم خصوصی را بخوانید و منتشر کنید                    [انجام]
○  گفتگوی بله را وصل کنید تا درخواست‌ها به شما برسد            [انجام]
○  اولین نوشتهٔ وبلاگ را منتشر کنید          [انجام]  [لازم ندارم]
─────────────────────────────────────────────────────────────────────
                                                          [بعداً]
```

- Each open step has one button that opens the exact screen for it.
- A step ticks itself from the site's real state; there is no checkbox to click.
- What the starter pack seeded is not the owner's work and never ticks a step (approved change 1).
- The blog step can be skipped («لازم ندارم»), because some sites have no blog.
- When every step is done or skipped, the card shows one line of congratulations and then stops appearing. «بعداً» hides it for this browser session; it comes back on the next visit until finished.

## The six steps and how each is judged

| Step | Done when | Opens |
|---|---|---|
| Name and tagline | `site.name` differs from the built-in default | Settings → Site |
| Contact details | a published page has a `contact` block with a phone or an address | that page in the editor (the home page if none has the block) |
| Logo | `site.logo_file` is set | Settings → Site |
| Privacy notice | the page `privacy` is published | that page in the editor |
| Bale | `notify.bale_chat_id` is set. A site without its own Bale bot (no `[bale]` in its config) has no Bale step at all: the notifications screen has nothing to set up there, so the step could never be ticked, and the list is five steps long | Settings → Notifications |
| First post | at least one published post was written by a person, or the owner skipped the step | new post |

"First edit" in #202 is covered by the rows an owner must do themselves: publishing the privacy notice is a published edit, and so are the name and the contact details when the site was not prepared for them.

**Approved change 1: seeded content does not count.** The starter pack publishes a welcome post, so "at least one post is published" was true on every new site before the owner had done anything. `pack apply` writes as the system actor (`crates/server/src/pack.rs`), and pages and posts record who created and last changed them, so the first-post step counts only a published post whose author is not the system actor. The other five rows need no such rule today: the built-in name is the only placeholder name, there is no default logo, the pack's contact page carries a form and no phone or address, and the privacy draft below is unpublished. If a pack later seeds a phone or an address, the contact row takes the same rule. A site we prepared for a customer through the dashboard, as a person, shows those rows ticked, which is right: the data is real.

**Approved change 2: the pack ships a privacy draft.** The starter pack creates `home`, `about` and `contact` and no `privacy` page, so the step had nothing to open. The footer links the notice on every page, so until it is published that link shows the not-found page. The pack gets an unpublished `privacy` page with a plain-language draft; the step opens it, and the owner reads it and publishes it. `pack apply` adds only what is missing, so sites that already have the page are untouched. The draft is public legal text: the founder reads it once in the build PR before it reaches a customer site.

## Approaches

1. **In the dashboard only.** The page works the steps out from calls it can already make (site settings, notification settings, page and post lists). No server change. Cheapest, but the rules live in the browser, cost five requests per visit, and the customer portal would have to repeat them.
2. **One read endpoint on the site (chosen).** `GET /v1/onboarding` in the server crate answers `{steps: [{key, done, href, skippable}], done, total}`, worked out from existing tables (the skip lives in the browser, so the answer says which step may be skipped and the dashboard merges its own skips; pages and posts open at `/e/page/<id>` and `/e/post/new`); the dashboard only draws it. One place for the rules, tested in Rust, and the control room can read it through the site's API, which is the only way it may talk to a site (FD-24).
3. **A kernel primitive with steps contributed by modules** (booking adds "set your working hours", and so on). The right shape later, but it has one consumer today, so by the kernel rule (two consumers to enter) it waits. It would also need a `core-change`.

Chosen: **2**. It is my call, on the founder's "do what you recommend"; the founder can overrule it here.

## Constraints

- No kernel file changes (`crates/core/src`, migrations): the endpoint reads existing tables and settings.
- The skip is the only thing stored. It goes in the browser (`localStorage`), not on the server, so no new table or settings group is needed. Cost: a skip made on one device is not known on another. Accepted for v1.
- The endpoint needs the same permission as the status page (`site:status`, owner only) and returns no personal data: the Bale step is a yes/no, never the chat id.
- Persian, right to left, usable at phone width. The card is built from dashboard-kit parts and gets a catalog entry (FD-27).

## Left to the builder

- The exact Persian wording, checked for tone.
- Whether the "opens" target for contact details scrolls to the block.
- The dashboard e2e screenshots for the card (all open, some done, finished).

## Acceptance

1. On a site freshly built from the starter pack the owner sees six open steps: the pack's welcome post does not tick the blog step.
2. Doing a step in its own screen ticks it on the next visit, with no action in the card.
3. Skipping the blog step counts it as done on that browser.
4. With all six done or skipped, the card no longer appears.
5. A user without the owner's permission never sees the card, and `GET /v1/onboarding` answers 403 for them.
6. `GET /v1/onboarding` contains no chat id, phone number or address.
7. The privacy step opens the pack's draft; publishing it ticks the step. A post published by the owner ticks the blog step.

## After this

Guidance in place (#177) and the academy are the second and third layers of #202. Steps contributed by modules come when a second consumer needs them.

**Plain-language lessons (founder, 2026-12-13).** Owners also need the concepts explained simply, not only the first steps: how a website works, what a domain is and how buying one works, how online payment works, how SMS works, how the AI works. The founder will add media to them later (GIFs, live previews). This is the next piece of this lane and gets its own short design; it is not part of this build.
