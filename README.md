# karbaft

**One program that runs a business's website and the work behind it: Persian-first, on Iranian services, in the cloud or on a small machine in your own office.**

> Status (2026-12-25): live and early. [karbaft.ir](https://karbaft.ir) runs on the engine (`karb`); the first customer sites are private previews. Releases are tagged `vX.Y.Z`, `main` is always the latest release, and what each one changed is in [`docs/releases/`](docs/releases/). The repository is private at the moment.

## What it does today

**The site**

- Pages and posts built from blocks, with an editor that handles Persian, mixed English and the zero-width non-joiner (نیم‌فاصله).
- Persian addresses, Jalali dates, sitemap, structured data and link previews; old addresses keep working after a move.
- Starting packs per trade (clinic, restaurant, salon, law office, engineering office, mobile shop, handicrafts and more), each with its own look.
- Visitor statistics with no cookies and no foreign scripts.

**The work behind it** (modules, switched on per site)

| Module | What it gives |
|---|---|
| Leads and customers | forms, an inbox, follow-up, sales opportunities |
| Booking | working hours, free times, an SMS code, a reminder and whether it arrived |
| Shop | products, cart, order, delivery methods, payment on delivery or card to card, tracking code |
| Colleagues | people with a role who see only their own part |
| Questions, knowledge, licences, journeys | reference content and staged guides |
| Assistant | reads and proposes; a person approves before anything that matters changes |

**Underneath:** every change is one typed command, checked against permissions and written to a history that is never edited. The generated list of modules and commands is [`docs/architecture/SYSTEM_MAP.md`](docs/architecture/SYSTEM_MAP.md).

It ships as **one binary** with SQLite: no Node, no separate database server and no foreign CDN at runtime.

## Not built yet

- Importing a WordPress site.
- E-invoicing with the national tax system (سامانه مودیان).
- An offline AI model: it is meant to work through the same adapter as the online one, but no local server has been tested end to end.
- Paying a shop order online: an order is paid on delivery or card to card. The payment gateway serves wallet top-ups and plans a site sells to its users.
- Accounting, stock and point of sale.

## Why

**Cost.** A typical small site today needs a hosted database, a headless CMS, a Node frontend and an analytics server. Each costs money and memory. Here one small process does the job. The measured memory per site is in [`docs/metrics.md`](docs/metrics.md).

**It runs where you are.** The same build runs on ArvanCloud or on a cheap mini PC inside a business, which keeps working through international internet cutoffs and keeps the data with its owner.

## Services it can use

Each sits behind a small adapter, so it can be swapped or doubled up. An adapter in the code does not mean a site is connected to it: that needs the site's own account.

| Need | Adapters |
|---|---|
| Hosting, CDN, object storage | [ArvanCloud](https://www.arvancloud.ir) (any S3-compatible storage), or your own machine |
| SMS | [Kavenegar](https://kavenegar.com), Melli Payamak, or your own phone as a gateway |
| Online payments (wallet, plans) | [Zibal](https://zibal.ir), ZarinPal |
| Messenger | Bale |
| AI, online | [AvalAI](https://avalai.ir), or any service that speaks the same API |

AvalAI routes to models hosted abroad and stops working during an international cutoff.

Sites outside Iran follow their own rules for services and page scripts: [ADR 0029](docs/adr/0029-foreign-lane.md).

## Stack

- **Server:** Rust (axum, SQLite through sqlx), public pages rendered with minijinja templates.
- **Dashboard and interactive widgets:** Svelte 5, compiled and embedded in the binary.
- **Deploy:** a static binary under systemd, on a server or a mini PC.

## Where to read what

| You want | Read |
|---|---|
| Where this is going | [`VISION.md`](VISION.md) |
| The rules every part follows | [`PRINCIPLES.md`](PRINCIPLES.md) |
| How the system is built | [`docs/architecture/README.md`](docs/architecture/README.md), which says which document is current |
| Why a decision was made | [`docs/adr/`](docs/adr/README.md) |
| What the kernel holds and why | [`KERNEL.md`](KERNEL.md) |
| How to make a new site or pack | [`docs/guides/`](docs/guides/) |
| Ideas recorded, not being built | [`PARKING.md`](PARKING.md) |

To run it locally: `just serve` builds the dashboard and starts the program with `dev.toml`; `just check` runs the checks.

## License

The kernel and server are under [AGPL-3.0](LICENSE): anyone who runs a modified version as a service must publish their changes. The plugin SDK, plugin API and themes are to be Apache-2.0.

## Credit

Designed and developed by Mehdi Baneshi, [mbaneshi.ir](https://mbaneshi.ir). Every site shows a small credit link in its footer; the owner can hide it in the footer settings.

---

## به فارسی

کاربافت یک برنامه است که سایت یک کسب‌وکار و کارهای پشت آن را با هم می‌گرداند: فارسی از پایه، با سرویس‌های ایرانی، روی ابر یا روی یک کامپیوتر کوچک در دفتر خودتان.

**امروز چه دارد:** صفحه و نوشته، قالب آماده برای چند صنف، سئوی فارسی، آمار بازدید بدون اسکریپت خارجی، فرم و پیگیری مشتری، نوبت‌دهی با پیامک، فروشگاه از سبد تا کد رهگیری، همکار با دسترسی محدود، و دستیاری که پیشنهاد می‌دهد و تأییدش با شماست.

**هنوز ندارد:** انتقال خودکار از وردپرس، سامانهٔ مودیان، پرداخت آنلاین سفارش فروشگاه (فعلاً پرداخت در محل یا کارت به کارت)، مدل هوش مصنوعی آفلاینِ آزموده‌شده، حسابداری و انبار.

**وضعیت:** karbaft.ir روی همین برنامه کار می‌کند و سایت اولین مشتری‌ها در پیش‌نمایش خصوصی است.
