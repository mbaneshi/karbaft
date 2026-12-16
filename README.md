# KarBaft

**Websites and business tools for Iranian businesses, in one binary: Persian-first, cheap to run, and able to run on a small machine in your own office.**

> Status: early, and live. [karbaft.ir](https://karbaft.ir) runs on the engine (`karb`), where you can request a free sample site. Customer sites are in private preview. Releases are tagged `vX.Y.Z`; `main` is always the latest release. Join the conversation in [Discussions](https://github.com/mbaneshi/karbaft/discussions).

Website: https://mbaneshi.github.io/karbaft/

## What it is

A content and business platform written in Rust and Svelte. It starts where WordPress does and adds what a small business needs to get and keep customers.

It ships as **one binary** with SQLite. There's no Node, no separate database server, and no foreign CDN at runtime.

## What works today

- **Website and blog:** pages and posts, a rich-text editor that handles Persian, mixed English and the zero-width non-joiner (نیم‌فاصله), Persian SEO and Jalali dates
- **Customers:** contact forms, a lead inbox and a simple CRM, with alerts in Bale or by SMS
- **Booking and catalogue:** online appointment requests for clinics, and a product catalogue with a request form (no online payment yet)
- **Editing by conversation:** you describe the change, preview it, and approve it; nothing is published without approval
- **Industry packs:** starting setups for dental clinics, salons, restaurants, law offices, engineering firms, mobile shops, handicrafts and professional services
- **Operations:** users and roles, an audit log, self-hosted analytics without cookies, backups, and sign-in by SMS code

Some of this is new. Treat it as early software.

## Why

**Cost.** A typical small site needs a stack of services: a hosted database, a headless CMS, a Node frontend and an analytics server. Each one costs money and RAM. Here, one small process does the job. We measure success in monthly infrastructure cost and RAM per site.

**It runs where you are.** The same build is designed to run on ArvanCloud or on a mini PC inside a business, where the data stays with its owner and the site keeps working through international internet cutoffs.

## Roadmap

One thing at a time, finished and verified before the next:

| Order | Focus |
|---|---|
| Now | Stabilise, and make the path from visitor to running site reliable |
| Next | More industry packs, then automated site provisioning: our own demos first, self-serve sign-up later |
| After that | Deeper AI help for the business owner, with approval before anything changes |
| Later | Online payments, a full shop, Moadian e-invoicing, accounting and the rest of the back office |

The long-term direction is in [`VISION.md`](VISION.md). Ideas that are not being built are in [`PARKING.md`](PARKING.md).

## Built on Iranian infrastructure

| Need | Provider |
|---|---|
| Hosting and object storage | [ArvanCloud](https://www.arvancloud.ir), or your own machine |
| SMS | [Kavenegar](https://kavenegar.com), plus a second gateway |
| Online payments | [Zibal](https://zibal.ir) (adapter written, not yet activated) |
| AI, online | [AvalAI](https://avalai.ir) |
| AI, offline | A local model through the same interface (planned, not yet verified) |

Each provider sits behind a small adapter, so it can be swapped or doubled up. AvalAI routes to models hosted abroad and stops working during an international cutoff, which is why a local model matters.

## Stack

- **Server:** Rust (axum, SQLite via sqlx), with public pages rendered by minijinja templates
- **Dashboard and interactive widgets:** Svelte, compiled and embedded in the binary
- **Deploy:** Docker and Caddy on a VM, or a systemd service on a mini PC

Designs are in [`docs/superpowers/specs/`](docs/superpowers/specs/), and kernel decisions in [`KERNEL.md`](KERNEL.md).

## License

The kernel and server are licensed under [AGPL-3.0](LICENSE): anyone who runs a modified version as a service must publish their changes. The plugin SDK, plugin API and themes are intended to be Apache-2.0, so anyone can build commercial plugins and themes.

## Credit

Designed and developed by Mehdi Baneshi, [mbaneshi.ir](https://mbaneshi.ir). Every site shows a small credit link in its footer; the owner can hide it in the footer settings.

## Contributing

It's early. The most useful thing right now is telling us, in [Discussions](https://github.com/mbaneshi/karbaft/discussions), what your site or business runs on today, what it costs, and where your customers come from.

---

## به فارسی

کاربافت برای کسب‌وکارهای ایرانی سایت و ابزار کار می‌سازد، در قالب یک فایل اجرایی: ارزان در اجرا و فارسی از پایه. امروز سایت و وبلاگ، فرم تماس و فهرست مشتری‌ها، نوبت‌دهی، فهرست محصولات و ویرایش با گفت‌وگو را دارد. پرداخت آنلاین، فروشگاه کامل و حسابداری بعداً اضافه می‌شوند. برای دیدن نمونهٔ رایگان به [karbaft.ir](https://karbaft.ir) بروید و نظرتان را در [بخش گفتگوها](https://github.com/mbaneshi/karbaft/discussions) بنویسید.
