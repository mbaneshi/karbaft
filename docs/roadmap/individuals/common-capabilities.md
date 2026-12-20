# Common capabilities (قابلیت‌های مشترک)

The registry has **63 reusable capabilities** ([`data/capabilities.csv`](data/capabilities.csv)). This page answers: which are universal, which are visible by default, which need consent, which need AI at all, what Karbaft already provides (code audit, `dev` @ 94df145d, release v0.18.13), and where each sits in the proposed waves. **Universal availability ≠ default visibility**: a capability can exist for everyone yet stay hidden until relevant (see [progressive-disclosure.md](progressive-disclosure.md)).

Legend — **kind**: ai (needs a model) · det (deterministic software suffices) · hybrid. **Karbaft today**: implemented · partial · proposed (design only) · absent. **Rank** = position in greedy coverage order ([capability-coverage-matrix.md](capability-coverage-matrix.md)). **Reach** = share of weighted need mass.

## Core AI

| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-001 | Conversational AI (گفتگوی هوشمند) | ai | partial | 64 | 23 | 40.6 | 2 | default | no | guarded | metered | M | low | W0 |
| CAP-002 | Streaming responses (پاسخ جریانی (streaming)) | det | absent | 2 | 22 | 1.5 | – | default | no | ok | free | M | low | W0 |
| CAP-003 | Cancel and resume generation (لغو و ادامهٔ پاسخ) | det | absent | 1 | 3 | 0.6 | – | default | no | ok | free | S | low | W0 |
| CAP-004 | Persian/English/mixed language handling (فارسی و انگلیسی و آمیخته) | hybrid | partial | 13 | 23 | 9.4 | 14 | default | no | ok | free | M | high | W0 |
| CAP-005 | Model choice and automatic routing (انتخاب مدل و مسیریابی خودکار) | hybrid | partial | 5 | 23 | 3.5 | – | manual | no | ok | metered | M | med | W1 |
| CAP-006 | Web search and research (جست‌وجوی وب و پژوهش) | hybrid | absent | 28 | 23 | 16.2 | 9 | contextual | no | guarded | metered | L | med | W2 |
| CAP-007 | Reasoning and problem solving (استدلال و حل مسئله) | ai | partial | 25 | 23 | 14.4 | 10 | contextual | no | ok | metered | S | low | W1 |
| CAP-008 | Translation (ترجمه) | ai | partial | 8 | 23 | 4.7 | 30 | default | no | ok | free | S | low | W0 |
| CAP-009 | Writing and rewriting (نوشتن و بازنویسی) | ai | partial | 32 | 23 | 17.5 | 6 | default | no | ok | free | S | med | W0 |
| CAP-010 | Summarisation (خلاصه‌سازی) | ai | partial | 33 | 23 | 21.0 | 5 | default | no | ok | free | S | low | W0 |

## Multimodal

| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-011 | Voice input (STT) (ورودی صوتی (تبدیل گفتار به متن)) | ai | absent | 12 | 23 | 5.2 | 29 | contextual | yes | guarded | metered | L | high | W2 |
| CAP-012 | Voice output (TTS) (خروجی صوتی (تبدیل متن به گفتار)) | ai | absent | 7 | 22 | 2.9 | – | contextual | no | ok | metered | L | high | W2 |
| CAP-013 | Natural voice conversation (گفتگوی صوتی طبیعی) | ai | absent | 4 | 7 | 1.6 | – | manual | yes | guarded | paid | XL | high | W3 |
| CAP-014 | Image understanding (درک تصویر) | ai | absent | 16 | 23 | 8.8 | 23 | contextual | yes | guarded | metered | L | med | W2 |
| CAP-015 | Image generation (تولید تصویر) | ai | absent | 1 | 9 | 0.7 | – | manual | no | guarded | paid | L | low | W4 |
| CAP-016 | Document understanding (درک سند و PDF) | ai | absent | 35 | 23 | 19.1 | 7 | contextual | yes | ok | metered | L | med | W1 |
| CAP-017 | Persian OCR and handwriting (OCR فارسی و دست‌خط) | ai | absent | 16 | 21 | 10.3 | 22 | contextual | yes | ok | metered | L | high | W2 |
| CAP-018 | Spreadsheet analysis (تحلیل صفحه‌گسترده) | hybrid | absent | 26 | 21 | 13.2 | 11 | contextual | yes | ok | metered | L | med | W3 |
| CAP-019 | Audio transcription (رونویسی صدا و فایل صوتی) | ai | absent | 5 | 21 | 2.6 | – | contextual | yes | ok | metered | M | high | W2 |
| CAP-020 | Video understanding (درک ویدیو) | ai | absent | 0 | 0 | 0.0 | – | manual | yes | guarded | paid | XL | low | W5 |
| CAP-021 | File generation (تولید فایل (PDF، Word، Excel)) | det | absent | 23 | 21 | 9.3 | 15 | contextual | no | ok | free | M | med | W2 |

## Personal organisation

| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-022 | Profile and preferences (پروفایل و ترجیحات) | det | partial | 6 | 23 | 3.7 | – | default | no | guarded | free | S | low | W0 |
| CAP-023 | Personal memory (inspectable, editable) (حافظهٔ شخصی (قابل دیدن و ویرایش)) | hybrid | proposed | 26 | 21 | 16.3 | 8 | onboarding | yes | guarded | free | L | high | W1 |
| CAP-024 | Conversation history (تاریخچهٔ گفتگو) | det | partial | 1 | 17 | 0.8 | – | default | no | ok | free | M | low | W0 |
| CAP-025 | Notes (یادداشت) | det | absent | 19 | 23 | 10.1 | 17 | default | no | ok | free | M | low | W1 |
| CAP-026 | Tasks and reminders (کارها و یادآورها) | det | partial | 83 | 23 | 44.6 | 1 | default | no | ok | free | M | low | W1 |
| CAP-027 | Calendar (Jalali) (تقویم جلالی) | det | partial | 20 | 23 | 11.8 | 13 | default | no | ok | free | M | med | W1 |
| CAP-028 | Goals and habits (اهداف و عادت‌ها) | hybrid | proposed | 13 | 23 | 7.4 | 25 | onboarding | no | ok | free | M | med | W2 |
| CAP-029 | Projects (پروژه‌ها) | hybrid | proposed | 11 | 22 | 7.2 | 26 | contextual | no | ok | free | M | med | W2 |
| CAP-030 | Bookmarks and library (نشانک‌ها و کتابخانه) | det | absent | 5 | 18 | 2.9 | – | contextual | no | ok | free | M | low | W2 |
| CAP-031 | Personal knowledge base (search) (پایگاه دانش شخصی (جست‌وجو)) | hybrid | partial | 15 | 23 | 9.7 | 18 | contextual | yes | ok | metered | L | high | W2 |
| CAP-032 | Personal file storage (ذخیرهٔ فایل شخصی) | det | implemented | 17 | 21 | 9.3 | 24 | contextual | no | ok | metered | S | low | W1 |
| CAP-056 | Deterministic calculators and ledgers (ماشین‌حساب‌ها و دفترهای قطعی (بودجه، بدهی، مالیات، سنوات)) | det | proposed | 8 | 18 | 4.2 | – | default | no | ok | free | M | high | W1 |
| CAP-060 | Iranian reference datasets (دادهٔ مرجع ایرانی (تعطیلات، مناسبت‌ها، اوقات شرعی، مواد غذایی)) | det | proposed | 9 | 23 | 5.3 | – | default | no | ok | free | M | high | W1 |
| CAP-061 | Offline utility toolbox (جعبه‌ابزار آفلاین (مبدل‌ها، اعتبارسنج‌ها، عدد به حروف)) | det | proposed | 5 | 17 | 3.2 | – | default | no | ok | free | M | high | W1 |
| CAP-063 | Document vault with masking and expiring links (گاوصندوق اسناد (ماسک فیلد، لینک منقضی‌شونده)) | det | proposed | 5 | 19 | 3.7 | – | contextual | yes | guarded | free | M | med | W2 |

## Personal intelligence

| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-033 | Personalised daily briefing (خلاصهٔ روزانهٔ شخصی) | hybrid | absent | 4 | 22 | 2.8 | – | onboarding | yes | ok | free | M | high | W3 |
| CAP-034 | Context-aware suggestions (پیشنهاد آگاه از زمینه) | ai | absent | 3 | 17 | 2.1 | – | contextual | yes | ok | free | L | high | W3 |
| CAP-035 | Background research (پژوهش پس‌زمینه) | ai | proposed | 2 | 6 | 0.8 | – | manual | yes | guarded | paid | L | med | W4 |
| CAP-036 | Recurring tasks (کارهای تکرارشونده) | det | partial | 17 | 23 | 10.2 | 20 | contextual | no | ok | free | M | low | W3 |
| CAP-037 | Personal agents with approval (عامل شخصی با تأیید) | ai | partial | 3 | 11 | 1.4 | – | manual | yes | no | paid | XL | high | W4 |
| CAP-038 | Activity history and audit (سابقهٔ فعالیت و حسابرسی) | det | implemented | 8 | 21 | 5.6 | 28 | contextual | no | ok | free | S | low | W1 |
| CAP-039 | Personal automations (اتوماسیون شخصی) | hybrid | absent | 2 | 6 | 0.6 | – | manual | yes | no | paid | L | med | W4 |
| CAP-053 | Obligation and deadline ledger (دفتر تعهدات و سررسیدها (قسط، چک، بیمه)) | det | proposed | 9 | 20 | 5.3 | – | default | no | ok | free | M | med | W1 |
| CAP-054 | Verified and dated playbook knowledge base (پایگاه راهنمای تأییدشده و به‌روز (درگاه‌ها، مسکن، کلاه‌برداری، مقررات)) | hybrid | proposed | 12 | 22 | 8.6 | 27 | default | no | ok | free | L | high | W1 |
| CAP-057 | Price and rate feed with alerts (خوراک قیمت و نرخ و هشدار) | det | proposed | 3 | 8 | 1.0 | – | contextual | no | ok | free | M | med | W2 |
| CAP-062 | Verified Persian poetry corpus (پیکرهٔ تأییدشدهٔ شعر فارسی با بازیابی) | hybrid | proposed | 2 | 8 | 1.0 | – | contextual | no | ok | free | M | med | W3 |

## Account and trust

| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-040 | Phone-based sign-in (ورود با شمارهٔ موبایل) | det | implemented | 1 | 12 | 0.7 | – | default | no | guarded | free | S | low | W0 |
| CAP-041 | Wallet and top-up (کیف پول و شارژ) | det | partial | 3 | 22 | 1.2 | – | default | no | guarded | metered | M | low | W0 |
| CAP-042 | Subscriptions and plans (اشتراک و طرح‌ها) | det | partial | 1 | 22 | 0.9 | – | manual | no | guarded | paid | M | low | W1 |
| CAP-043 | Usage visibility and cost controls (شفافیت هزینه و سقف مصرف) | det | partial | 5 | 22 | 2.8 | – | default | no | ok | free | M | high | W0 |
| CAP-044 | Privacy and memory management (مدیریت حریم خصوصی و حافظه) | det | proposed | 14 | 22 | 9.2 | 21 | default | no | ok | free | M | high | W1 |
| CAP-045 | Data export (خروجی گرفتن از داده) | det | partial | 3 | 19 | 2.1 | – | manual | no | ok | free | S | med | W1 |
| CAP-046 | Data deletion (حذف داده) | det | partial | 3 | 19 | 2.1 | – | manual | no | ok | free | S | med | W1 |
| CAP-047 | Permission management (مدیریت مجوزها) | det | proposed | 16 | 23 | 9.3 | 19 | contextual | yes | ok | free | M | high | W2 |
| CAP-048 | Device and session management (مدیریت دستگاه‌ها و نشست‌ها) | det | partial | 2 | 17 | 1.5 | – | manual | no | ok | free | S | low | W1 |
| CAP-049 | Redaction before model (پوشاندن دادهٔ شخصی پیش از مدل) | det | implemented | 22 | 22 | 14.0 | 12 | default | no | ok | free | M | high | W0 |
| CAP-050 | Teen-safe mode and parental controls (حالت امن برای نوجوانان و کنترل والدین) | hybrid | absent | 7 | 21 | 3.7 | – | onboarding | yes | ok | free | L | med | W3 |
| CAP-051 | Offline and low-bandwidth operation (کار آفلاین و کم‌پهنا) | det | absent | 15 | 23 | 10.3 | 16 | default | no | ok | free | L | high | W1 |
| CAP-052 | Notifications and channels (اعلان‌ها و کانال‌ها (بله، پیامک، ایتا)) | det | partial | 39 | 23 | 22.8 | 4 | onboarding | yes | ok | free | M | low | W1 |
| CAP-055 | Check-in timer and SOS (چک‌این و درخواست کمک (SOS)) | det | proposed | 3 | 16 | 1.9 | – | manual | yes | ok | free | M | med | W3 |
| CAP-058 | Scam and phishing pattern checker (بررسی الگوی کلاه‌برداری و فیشینگ) | hybrid | proposed | 6 | 21 | 4.2 | – | default | no | ok | free | M | high | W1 |
| CAP-059 | Safety layer: red flags, crisis, referral (لایهٔ ایمنی: هشدار خطر، بحران و ارجاع) | hybrid | proposed | 68 | 23 | 38.3 | 3 | default | no | guarded | free | L | high | W0 |

\* number of the 23 direct segments with at least one score ≥3 among the needs it serves.

## Reading the table

- **Universal set (hypothesis):** CAP-001 conversation, CAP-026 reminders/tasks, CAP-059 safety layer, CAP-052 notifications, CAP-010 summarisation, CAP-009 writing, CAP-023 memory (with CAP-044 control), CAP-049 redaction, CAP-040 sign-in, CAP-041/043 wallet and cost visibility. These are available to everyone.
- **Visible by default** only a few: chat, reminders, memory control, cost visibility. Everything else is *contextual* or *manual* to avoid overwhelming ordinary users.
- **Explicit consent** wherever data leaves the device or a person's own box (voice, images, documents, background agents, personal automation, check-in/location).
- **Minors:** `guarded` or `no` for anything with open web search, agents/automation, or image generation until CAP-050 (teen-safe mode) exists; **CAP-050 is absent today** and is a precondition for IND-01/02/23 as direct users.
- **Deterministic first:** many top-reach capabilities are `det` (reminders, calendar, notifications, storage, redaction, audit). The Karbaft kernel already has parts of these; the AI chat layer is the thin part (see audit rows in capabilities.csv).

## Open questions

- Which of the `proposed` capabilities (CAP-053…063) are worth a design spike before any commitment?
- Is a per-person wallet (CAP-041) a precondition for any consumer pilot, or can a pilot run on prepaid vouchers per site?

## Sources

Code audit in `karbaft_evidence`; coverage from [capability-coverage-matrix.md](capability-coverage-matrix.md); needs in [needs-catalog.md](needs-catalog.md).