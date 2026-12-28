# Vision

An open-source system, built in Rust and Svelte on Iranian infrastructure, that helps make Iran digital, modern and transparent. The vision is big. The next step is always small and finishable.

## Horizon 1 (now): an Iranian WordPress in one binary

A content platform that replaces WordPress for Iranian sites. It covers pages and posts, Persian SEO, media, auth, analytics and logging, and it deploys with one command. Forms, SMS, a Bale bot, an assistant, booking and a shop run as modules on the same core; what is built and what is not is in the [README](README.md).

It is proved first on **a real small business**, a real surveying office in Shiraz, whose site and leads run on it. Our own sites follow as further proof consumers when their modules exist, starting with sample customer 7; their infra bill is cut separately, by moving servers ([ADR 0018](docs/adr/0018-own-infra-cost.md)). Later, importing straight from WordPress (WXR export files) gives other Iranian sites an easy way in.

**How we measure success:** real businesses running on it with customers arriving, and the RAM each site uses (small enough to run many sites on one cheap server).

## Horizon 2 (2–3 years): a business platform

The same core grows into a platform for small businesses: shops with online payments and Moadian e-invoicing, appointment booking, and an ERP that climbs through seven **archetypes** (A1–A7), grouped by how a business operates: professional services, then appointment-based businesses like clinics, up to distribution and manufacturing. Growth tools (leads, replies, content, follow-up) come before the back office, because small businesses pay for more customers before they pay for bookkeeping. It is hosted for customers, or runs on a machine in their own shop.

## Horizon 3 (10 years): public systems

Open, auditable software for government, the justice system and civic services. This is deliberately out of the build plan. The way there is to first become a credible open-source project with thousands of real users.

## Our moat: it runs in the shop, not only in the cloud

One binary and SQLite files mean every site and business system can run in two places, from the same build:

- **`cloud`**: hosted on ArvanCloud.
- **`onprem`**: on a cheap mini PC inside the business itself.

On-prem keeps working during internet cutoffs and keeps the data in the owner's hands. Heavyweight platforms can't do this cheaply. Every feature has to work in both modes.

## How we build

- One repo, one binary, a visible release every week.
- Build in **waves**. Wave 0 is the core CMS, proved by a real small business (a real surveying office in Shiraz) whose site and leads run on it. Each later wave completes one archetype and is done only when a real business of that kind is live. The order comes from a public need matrix ([`docs/roadmap/`](docs/roadmap/)), not from taste. The founder's recorded decisions (FD-42, FD-43 and later) set today's order of work and come before the wave numbers.
- Every cell of the matrix is a hypothesis until evidence (interviews, a manual run) backs it. Automate only what proved repetitive by hand.
- The kernel is extracted from real sites, not designed upfront. [`KERNEL.md`](KERNEL.md) records what was admitted and why.
- New ideas go to [`PARKING.md`](PARKING.md). They are recorded, not built.
