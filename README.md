# karbaft

**An Iranian CMS in one binary: cheap to run, Persian-first, and able to run on a small machine in your own office.**

> Status: early, and live. [karbaft.ir](https://karbaft.ir) runs on the engine (`karb`), and the first customer sites are in private preview. Releases are tagged `vX.Y.Z`; `main` is always the latest release. Join the conversation in [Discussions](https://github.com/mbaneshi/karbaft/discussions).

Website: https://mbaneshi.github.io/karbaft/

## What it is

A content platform in the spirit of WordPress, written in Rust and Svelte:

- pages and posts, with a rich-text editor that handles Persian, mixed English and the zero-width non-joiner (نیم‌فاصله) correctly
- Persian SEO: Persian slugs, Jalali dates, sitemap, structured data, Open Graph
- a dashboard where everything is configured, with changes applied live and no restart
- media, users and roles, an audit log of who changed what, structured logs
- self-hosted analytics, with no cookies and no foreign scripts

It ships as **one binary** with SQLite. There's no Node, no separate database server, and no foreign CDN at runtime.

## Why

**Cost.** A typical small site today needs a stack of services: a hosted database, a headless CMS, a Node frontend and an analytics server. Each one costs money and RAM. Here, one small process does the job. We measure success in monthly infrastructure cost and RAM per site, before and after.

**It runs where you are.** The same build runs on ArvanCloud or on a cheap mini PC inside a business, which keeps working through international internet cutoffs and keeps the data with its owner.

## What comes next

We build in **waves**. Wave 0 is the core CMS, proved by a real small business: a real surveying office in Shiraz, whose site and leads run on it. After that, each wave completes one kind of business, and it counts as done only when a real business of that kind runs on it:

| Wave | Adds | For |
|---|---|---|
| 0 | Core CMS: content, media, lead intake | A real surveying office in Shiraz: site live, leads arriving |
| 1 | Lead inbox, auto-reply, content engine, follow-up, SMS, payment links | Professional services (A1), e.g. a surveying office |
| 2+ | Booking, Moadian e-invoicing, shop, POS, inventory, accounting… | Clinics, shops, distributors, workshops |

What goes into each wave is decided by a public need matrix, not by taste: see [`docs/roadmap/`](docs/roadmap/). Small businesses pay for more customers before they pay for bookkeeping, so growth tools come before the back office.

## Built on Iranian infrastructure

| Need | Provider |
|---|---|
| Hosting, CDN, object storage | [ArvanCloud](https://www.arvancloud.ir), or your own machine |
| SMS | [Kavenegar](https://kavenegar.com), plus a second gateway for failover |
| Online payments | [Zibal](https://zibal.ir) |
| AI, online | [AvalAI](https://avalai.ir) |
| AI, offline | A local model (llama.cpp) |

Each provider sits behind a small adapter, so it can be swapped or doubled up. AvalAI routes to models hosted abroad and stops working during an international cutoff, which is why the local model is a first-class driver.

## Stack

- **Server:** Rust (axum, SQLite via sqlx), with public pages rendered by minijinja templates
- **Dashboard and interactive widgets:** Svelte, compiled and embedded in the binary
- **Deploy:** Docker and Caddy on a VM, or a systemd service on a mini PC

Designs are in [`docs/superpowers/specs/`](docs/superpowers/specs/), and kernel decisions in [`KERNEL.md`](KERNEL.md).

## License

The kernel and server are licensed under [AGPL-3.0](LICENSE): anyone who runs a modified version as a service must publish their changes. The plugin SDK, plugin API and themes will be licensed under Apache-2.0 when they exist, so anyone can build commercial plugins and themes.

## Credit

Designed and developed by Mehdi Baneshi, [mbaneshi.ir](https://mbaneshi.ir). Every site shows a small credit link in its footer; the owner can hide it in the footer settings.

## Contributing

It's early. The most useful thing right now is telling us, in [Discussions](https://github.com/mbaneshi/karbaft/discussions), what your site or business runs on today, what it costs, and where your customers come from.

---

## به فارسی

یک سیستم مدیریت محتوای ایرانی، در قالب یک فایل اجرایی: ارزان در اجرا، فارسی از پایه، و قابل اجرا روی ابرآروان یا یک کامپیوتر کوچک در دفتر خودتان، که با قطعی اینترنت بین‌الملل هم کار می‌کند. صفحه و پست، سئوی فارسی، داشبوردی که همه‌چیز را بدون ری‌استارت اعمال می‌کند، و آمار بازدید بدون اسکریپت خارجی. بعد از آن، موج‌به‌موج ابزارهای جذب مشتری، پیامک، پرداخت، و در ادامه فروشگاه و حسابداری اضافه می‌شوند. نظرتان را در [بخش گفتگوها](https://github.com/mbaneshi/karbaft/discussions) بنویسید.
