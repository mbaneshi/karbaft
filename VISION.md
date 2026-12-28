# Vision

> **Draft of 28 December 2026.** The wording below was written by session F and has not yet had the founder's yes; it is not merged until the founder has seen the final text.

<div dir="rtl">

کاربافت یک سیستم‌عامل متن‌باز برای کسب‌وکار است: یک برنامه که سایت، کارِ پشتِ سایت و عامل‌های هوش مصنوعیِ هر کسب‌وکار را اداره می‌کند؛ برای هر صنف، هر زبان و هر کشور.

سه پایهٔ آن جهانی است و به هیچ صنف، زبان یا کشوری بسته نیست:

- **هسته:** یازده جزء پایه (فرمان، دفتر رویدادها، صف ارسال، زمان، درگاه بیرونی، توانایی‌ها، چه کسی، رکورد، اختیار، رزرو منبع، تغییر شکل). هر قاعدهٔ کسب‌وکار روی همین‌ها ساخته می‌شود.
- **موتور رابط:** هر صفحه، داشبورد یا سایت، به‌شکل داده توصیف می‌شود؛ با هر طراحی، حرکت و تعامل، و وصل به داده و فرمان.
- **هوش مصنوعی:** عامل‌ها با همان فرمان‌ها و همان اجازه‌ها کار می‌کنند: هدف می‌گیرند، می‌بینند، پیشنهاد می‌دهند، با تأیید مالک اقدام می‌کنند و نتیجه را می‌سنجند.

هر چیزِ خاص بیرون از این سه پایه است و به‌شکل ماژول یا داده می‌آید:

- **صنف:** ماژول و بستهٔ صنف (مطب، فروشگاه، دفتر وکالت…).
- **زبان و خط:** داده؛ راست‌به‌چپ و چپ‌به‌راست هم‌ارز.
- **کشور:** «خط» (تقویم، پول، مالیات، سرویس‌های پیامک و پرداخت و میزبانی).

یک برنامه، دو جا: روی ابر، یا روی یک دستگاه کوچک در خودِ کسب‌وکار؛ با قطعِ اینترنت هم کار می‌کند.

از کجا شروع می‌کنیم: خطِ ایران (فارسی، جلالی، سرویس‌های ایرانی) و خودِ کاربافت به‌عنوان اولین کسب‌وکاری که با آن اداره می‌شود. ایران اولین خط است، نه تعریفِ محصول.

</div>

In English:

Karbaft is an open-source operating system for business: one program that runs the site, the work behind the site and the AI agents of any business, for every trade, every language and every country.

Its three foundations are universal and tied to no trade, language or country:

- **Kernel:** eleven base parts (command, event ledger, outbound queue, time, outside port, abilities, who, record, authority, claim on a resource, change of shape). Every business rule is built on these.
- **Interface engine:** every page, dashboard or site is described as data, with any design, motion and interaction, and connected to data and commands.
- **AI:** agents work with the same commands and the same permissions: they take a goal, look, propose, act with the owner's approval, and measure the result.

Everything specific lies outside these three and arrives as a module or as data:

- **Trade:** a module and a pack per trade (clinic, shop, law office…).
- **Language and script:** data; right-to-left and left-to-right are equal.
- **Country:** a "line" (calendar, money, tax, and the SMS, payment and hosting services).

One program, two places: in the cloud, or on a small device in the business itself; it also keeps working when the internet is cut.

Where we start: the Iran line (Persian, Jalali, Iranian services), and Karbaft itself as the first business run on it. Iran is the first line, not the definition of the product.

**Aim and what exists today.** The definition above says what Karbaft is for. Some of it is built and some is the aim; read this table before you take a sentence of it as a fact.

| The definition says | Today (28 December 2026) |
|---|---|
| Eleven kernel parts | Named in [`KERNEL.md`](KERNEL.md), each with its "today" column: command, event ledger, outbound queue, time, port and abilities work; "who", record and authority are half; change of shape does not exist yet; the claim on a resource exists twice and is joined nowhere. |
| Interface engine: any design, motion and interaction, as data | An aim. Today pages are blocks with templates, a theme and a catalogue of parts. The engine's reference is [`docs/architecture/UI_ENGINE.md`](docs/architecture/UI_ENGINE.md); the founder lifted the old refusals on 28 December (FD-80) and allowed the work with a measure (FD-84). |
| AI agents: take a goal, look, propose, act with approval, measure the result | Partly. The assistant, the durable runs with approvals and budgets (`crates/engine`) and the same commands and permissions for agents exist. Agents that set their own goals and measure results are an aim; "goal as a primitive" is open in `KERNEL.md`. |
| Every trade, every language, every country | One country line exists: Iran. One foreign-lane site type is accepted ([ADR 0029](docs/adr/0029-foreign-lane.md)). Trade packs exist for several trades. A second country line is not built. |
| Right-to-left and left-to-right equal | Persian-first today; the dashboard has English parts. Equal standing is an aim. |
| Cloud or a small device; works with the internet cut | Both targets exist (`cloud`, `onprem`). Working through a cutoff has limits: the online AI service stops, and a tested local model is a target, not yet verified (H1). |

The vision is big. The next step is always small and finishable.

## Horizon 1 (now): the Iran line, an Iranian WordPress in one binary

The Iran line is where we start, not the definition of the product (above). Here it is a content platform that replaces WordPress for Iranian sites. It covers pages and posts, Persian SEO, media, auth, analytics and logging, and it deploys with one command. Forms, SMS, a Bale bot, an assistant, booking and a shop run as modules on the same core; what is built and what is not is in the [README](README.md).

It is proved first on **a real small business**, a real surveying office in Shiraz, whose site and leads run on it. Our own sites follow as further proof consumers when their modules exist, starting with rah-andaz; their infra bill is cut separately, by moving servers ([ADR 0018](docs/adr/0018-own-infra-cost.md)). Later, importing straight from WordPress (WXR export files) gives other Iranian sites an easy way in.

**How we measure success:** real businesses running on it with customers arriving, and the RAM each site uses (small enough to run many sites on one cheap server).

## Horizon 2 (2–3 years): a business platform

The same core grows into a platform for small businesses: shops with online payments and Moadian e-invoicing, appointment booking, and an ERP that climbs through seven **archetypes** (A1–A7), grouped by how a business operates: professional services, then appointment-based businesses like clinics, up to distribution and manufacturing. Growth tools (leads, replies, content, follow-up) come before the back office, because small businesses pay for more customers before they pay for bookkeeping. It is hosted for customers, or runs on a machine in their own shop.

## Horizon 3 (10 years): public systems

*Written for Iran, as the first line; the definition above is not limited to it.*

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
