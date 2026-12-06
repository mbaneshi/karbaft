# svelte-rust-stack

**An ERP for small businesses in Iran, built from day one on Iranian infrastructure.**

> Status: early planning. Nothing here is ready to use yet. Join the conversation in [Discussions](https://github.com/mbaneshi/svelte-rust-stack/discussions).

Website: https://mbaneshi.github.io/svelte-rust-stack/

## Why

Small businesses in Iran (shops, clinics, workshops, restaurants, distributors) mostly run on paper ledgers, spreadsheets and a patchwork of single-purpose apps. Foreign ERPs don't fit:

- They depend on services that are sanctioned, filtered or unreliable from inside Iran.
- They don't speak the local rules: the Jalali calendar, Persian RTL interfaces, the national e-invoicing system (سامانه مودیان), VAT, and social-security payroll.
- They're priced and sized for companies much bigger than a five-person business.

The goal is one system that covers what a small business needs, made for Iran, and running entirely on Iranian infrastructure. It can also run on a small machine in the business itself, so the core keeps working when international connectivity doesn't.

## What it should cover

**Core modules**

- Sales and point of sale, with invoices that go to the national e-invoicing system (سامانه مودیان)
- Accounting: an Iranian chart of accounts, VAT, Jalali fiscal years
- Inventory and purchasing
- Customers (CRM), with SMS reminders and campaigns
- Online payments and payment links
- HR and payroll, including social-security insurance (تامین اجتماعی)
- AI assistance in Persian: drafting messages, reading invoices, answering "how did we do this month?"

**Every industry.** The modules above are shared across all industries. Each industry then gets a package with its own workflows: retail, restaurants and cafés, clinics and salons, workshops and light manufacturing, distribution, services and education.

## Built on Iranian infrastructure

| Need | Provider |
|---|---|
| AI models, online | [AvalAI](https://avalai.ir) |
| AI models, offline | A local model (llama.cpp), a first-class driver |
| Cloud hosting, CDN, object storage | [ArvanCloud](https://www.arvancloud.ir) |
| SMS (primary) | [Kavenegar](https://kavenegar.com) |
| SMS (secondary) | SMS gateway, provider to be confirmed |
| Online payments | [Zibal](https://zibal.ir) |

Each provider sits behind a small adapter, so a second provider can be added for failover. SMS is the first case.

AvalAI routes to models hosted abroad, so it stops working during an international internet cutoff. That's why the local model is a full driver, not an afterthought: AI features keep working offline, on smaller models.

## Stack

- **Frontend:** SvelteKit, Persian-first and RTL, with Jalali dates throughout
- **Backend:** Rust
- **Hosting:** ArvanCloud

The architecture isn't settled yet. It'll be decided in the open: proposals in [Discussions](https://github.com/mbaneshi/svelte-rust-stack/discussions), decisions recorded in the repo.

## License

The kernel and server are licensed under [AGPL-3.0](LICENSE): anyone who runs a modified version as a service must publish their changes. The plugin SDK, plugin API and themes will be licensed under Apache-2.0 when they exist, so anyone can build commercial plugins and themes.

## Contributing

It's early, so the most useful contribution right now is knowledge. If you run or work in a small Iranian business, tell us in [Discussions](https://github.com/mbaneshi/svelte-rust-stack/discussions) what you use today and what keeps breaking.

---

## به فارسی

یک سیستم ERP برای کسب‌وکارهای کوچک ایرانی، از روز اول روی زیرساخت داخلی: اول‌ای‌آی برای هوش مصنوعی، ابرآروان برای میزبانی، کاوه‌نگار برای پیامک و زیبال برای پرداخت. فروش و صندوق، حسابداری، انبار، مشتریان، حقوق و دستمزد و اتصال به سامانه مودیان در یک جا، برای همه صنف‌ها. پروژه در مرحله برنامه‌ریزی است و در [بخش گفتگوها](https://github.com/mbaneshi/svelte-rust-stack/discussions) منتظر نظر شما هستیم.
