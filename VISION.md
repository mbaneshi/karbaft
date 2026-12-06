# Vision

An open-source system, built in Rust and Svelte on Iranian infrastructure, that helps make Iran digital, modern and transparent. The vision is big. The next step is always small and finishable.

## Horizon 1 (now): an Iranian WordPress in one binary

A content platform that replaces WordPress for Iranian sites. It covers pages and posts, Persian SEO, media, auth and logging, and it deploys with one command. The page builder, forms, SMS, bots, AI and a shop come next, each as a plugin on the same core. It starts as the platform for our own sites, so every release runs in production from day one. Importing straight from WordPress (WXR export files) gives existing Iranian sites an easy migration path.

## Horizon 2 (2–3 years): a business platform

The same core grows into a platform for small businesses: shops with Zibal payments and Moadian e-invoicing, appointment booking, and an ERP that climbs from simple service businesses up to distribution and manufacturing. It is hosted for customers, or runs on a machine in their own shop.

## Horizon 3 (10 years): public systems

Open, auditable software for government, the justice system and civic services. This is deliberately out of the build plan. The way there is to first become a credible open-source project with thousands of real users.

## Our moat: it runs in the shop, not only in the cloud

One binary and SQLite files mean every site and business system can run in two places, from the same build:

- **`cloud`**: hosted on ArvanCloud.
- **`onprem`**: on a cheap mini PC inside the business itself.

On-prem keeps working during internet cutoffs and keeps the data in the owner's hands. Heavyweight platforms can't do this cheaply. Every feature has to work in both modes.

## How we build

- One repo, one binary, a visible release every week.
- Climb one rung at a time. A rung starts only when the previous rung's acceptance test passes.
- The kernel is extracted from real sites, not designed upfront. [`KERNEL.md`](KERNEL.md) records what was admitted and why.
- New ideas go to [`PARKING.md`](PARKING.md). They are recorded, not built.
