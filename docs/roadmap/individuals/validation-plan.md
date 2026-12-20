# Validation plan (برنامهٔ اعتبارسنجی)

**Status: PROPOSAL. Every threshold below is a proposed starting point, not a target the founder has approved and not a forecast.** The matrix is built from desk research and drafting judgement: of 171 needs only 6 have confidence A, 41 B, 77 C and 47 D (`analysis_summary.md`), and all segment scores are hypotheses. This plan says how to turn them into evidence before engineering money is committed. The hold on #380 (personal assistant that becomes your software), #381 (personal OS vision) and #344 (personal-assistant proposal) stands; interviews and surveys are research, not product work, but running them with real people needs the founder's go (see Open questions).

Machine-readable assumptions: [`data/validation-plan.csv`](data/validation-plan.csv) (VAL-01 to VAL-30; columns `id, assumption, why_it_could_kill_the_product, method, sample, metric, success_threshold_proposal, cost_effort, owner_role, linked_needs, linked_segments`). This file holds the instruments (guides, survey, templates) and the rules; the CSV holds the assumption list. Do not duplicate numbers between them: thresholds live in the CSV, metric definitions here.

Method continuity with Karbaft's roadmap (`docs/roadmap/README.md`): every cell is a hypothesis with an `evidence` record; **manual before automatic** (do the job by hand for a handful of people before building it); interviews run in parallel with desk work, about five real people per archetype (here: per segment, 5 to 8 proposed).

## 1. The central test: "80 percent with a small set of shared capabilities"

Computed claim (`analysis_summary.md`): 24 capabilities cover about 81 percent of need-weight with partial credit; full coverage of 80 percent is not reached within 30 capabilities. **That is a model output built on assigned capability lists and hypothesis scores, with circularity risk.** To validate (VAL-03):

1. Ask participants to name their last 10 times they wanted help (diary or interview), without prompting the capability list.
2. Code each event to the registry needs (blind second coder).
3. Compute the share of real events whose needed capabilities fall within the proposed 24 to 30 capabilities.
4. Compare to the model's 81 percent. A large gap (proposed: more than 15 points lower) means the registry misses real needs or mis-assigns capabilities.

## 2. Phased sequence (proposal)

| Phase | What | Output | Gate to next |
|---|---|---|---|
| P0 desk | Already done: registry, research A to E | matrix v0 | founder reads gaps |
| P1 interviews | 5 to 8 per segment for IND-12, IND-05, IND-17, IND-08, IND-03, IND-02; 3 to 5 each for stress cases IND-20, IND-14 | confirmed or killed top needs; updated confidence | at least 4 of the top 10 needs reach confidence B in two segments |
| P2 survey | Short consumer survey (section 5) through channels the segments already use | rough frequency and WTP bands | sample reported with its bias |
| P3 concierge and prototype | Human-assisted service for 10 to 20 volunteers, then click prototype tests | task success, first-useful-result time | success thresholds in CSV |
| P4 pricing | Van Westendorp and price ladders; wallet behaviour | WTP ranges per segment | no price decided from one method alone |
| P5 pilot | Small private cohort with real metrics (section 8) | retention, cost per active user | founder go for build |

Do not start the later phase on the strength of the earlier one if the gate is not met.

## 3. Interview guide, general (راهنمای مصاحبهٔ عمومی)

Format: 40 to 50 minutes, voice or video, recorded only with explicit consent. Interviewer asks about **past behaviour, not opinions about our idea**. Do not mention the product until the last section.

**Opening (۵ دقیقه)**

> سلام، ممنون که وقت گذاشتید. من دارم درباره این‌که آدم‌ها کارهای روزمره‌شون رو چطور پیش می‌برن تحقیق می‌کنم. این‌جا جواب درست و غلط نداره و چیزی هم قرار نیست بهتون بفروشم. اگه اجازه بدید صدا ضبط می‌شه فقط برای یادداشت‌برداری خودم؛ هر وقت خواستید می‌تونم قطعش کنم یا هر بخشی رو حذف کنم. اسم شما هم جایی نمی‌آید.

**1. زمینه (۵ دقیقه)**
- بگید چه کار می‌کنید و یه روز معمولی‌تون چه شکلیه؟
- کدوم بخش‌های روزتون بیشترین وقت یا انرژی رو می‌گیره؟

**2. آخرین باری که گیر کردید (۱۰ تا ۱۵ دقیقه)** (جریان رویداد، نه نظر)
- آخرین باری رو یادتون میاد که یه کار ساده زندگی‌تون بیشتر از انتظار طول کشید یا گیر کرد؟ از اول تعریف کنید.
- چی باعث شد شروعش کنید؟ چه کار کردید؟ از کی کمک گرفتید؟ چه ابزاری؟ آخرش چی شد؟
- کجاش اذیت‌کننده بود؟ چقدر وقت یا پول رفت؟
- اگه دوباره پیش بیاد، چه کار متفاوتی می‌کنید؟

**3. ابزارها و هوش مصنوعی (۱۰ دقیقه)**
- برای کارهای روزمره چه برنامه‌ها یا سرویس‌هایی استفاده می‌کنید؟ (پیام‌رسان، یادداشت، تقویم، بانک…)
- تا حالا از ChatGPT، هوش مصنوعی بله، گپ‌جی‌پی‌تی یا چیز مشابه استفاده کردید؟ آخرین بار برای چی؟ نتیجه چطور بود؟ دقیق‌ترین مثال را بگویید.
- چی باعث می‌شه دوباره استفاده نکنید؟ (قیمت، فیلتر، کیفیت فارسی، اعتماد، فراموش کردن)
- اگه قطعی اینترنت بین‌الملل پیش بیاد چه می‌کنید؟

**4. اعتماد و اطلاعات شخصی (۷ دقیقه)**
- چه نوع اطلاعاتی رو به هیچ برنامه‌ای نمی‌دید؟ چرا؟
- اگه قرار باشه چیزی درباره شما یادش بمونه، چی دوست دارید یادش بمونه و چی نه؟
- چه چیزی باعث می‌شه به یه برنامه ایرانی اعتماد کنید یا نکنید؟

**5. پول (۵ دقیقه)** (فقط درباره رفتار فعلی)
- الان ماهانه برای چه اشتراک‌ها یا برنامه‌هایی پول می‌دید؟ نحوه پرداخت؟
- آخرین باری که برای حل یه مشکل کوچک پول دادید یادتون میاد؟

**6. معرفی کوتاه و واکنش (۵ دقیقه)**
- (توضیح یک جمله‌ای) اگه دستیاری بود که این کارها رو با فارسی روان و یادآوری و پیگیری انجام بده، اولین کاری که ازش می‌خواستید چی بود؟ آخرین کاری که هیچ‌وقت نمی‌سپردید؟

**بستن**
- کس دیگه‌ای هست که فکر می‌کنید باید باهاش صحبت کنم؟ (کانال معرفی)
- می‌شه یک هفته یادداشت روزانه کوتاه بنویسید؟ (دعوت به مطالعهٔ دفترچه)

**Coding notes:** map each story to NEED ids; record the exact Persian wording (feeds `need-prompts.csv`); note the tools named (feeds integrations); mark each statement as behaviour (B), opinion (O) or hypothetical (H). Only B counts toward confidence B or A.

## 4. Segment-specific modules (ماژول‌های ویژه)

Add 10 to 15 minutes from these to the general guide. Segments come from `data/prioritization-segments.csv` (rank 1 to 6) plus two stress cases.

### IND-12 تولیدکننده محتوا و فروشنده آنلاین
- یک سفارش اخیر را از لحظهٔ اولین پیام تا تحویل تعریف کنید. پیام‌ها کجا بودند (اینستاگرام، بله، تلگرام، واتساپ)؟
- چند پیام در روز بی‌جواب می‌ماند؟ آخرین مشتری‌ای که از دست دادید چرا رفت؟
- کپشن و عکس محصول را چطور درست می‌کنید؟ چقدر طول می‌کشد؟
- حساب‌وکتاب سفارش‌ها و موجودی کجاست؟ اگه سایت یا فروشگاه داشتید چه چیزی را اول می‌خواستید؟
- (پل به کاربافت بیزنس) چه چیزی مانع داشتن فروشگاه جدا شده است؟

### IND-05 متقاضی مهاجرت و تحصیل خارج
- مراحل پرونده‌تان را به ترتیب بگویید؛ کدام مرحله بیشتر زمان یا پول گرفت؟
- مدارک (ترجمه، تأیید، رزومه، انگیزه‌نامه) را کجا نگه می‌دارید و چطور فرستادید؟
- از چه کمک‌های پولی استفاده کردید (مشاور، ترجمه)؟ چقدر پرداخت شد؟
- مهلت‌ها را چطور یادتان می‌ماند؟ آخرین بار کدام را نزدیک بود از دست بدهید؟
- پرداخت به دانشگاه یا آزمون خارجی چطور بود؟

### IND-17 والدین
- یک هفته مدرسهٔ فرزندتان را تعریف کنید؛ اطلاعیه‌ها از چه راهی می‌رسند؟
- آخرین بار که تکلیف، آزمون یا نوبت دکتر را فراموش کردید چه شد؟
- اطلاعات فرزندتان را به چه برنامه‌ای می‌سپارید و به چه برنامه‌ای هرگز؟
- چه کسی در خانه مسئول هماهنگی است؟ دستگاه مشترک دارید؟

### IND-08 مدیر و صاحب کسب‌وکار کوچک
- امروز صبح کدام تصمیم یا پیگیری را عقب انداختید؟
- بین کار شخصی و کار کسب‌وکار، پول و وقت چطور جدا می‌شود؟
- چه چیزی را الان با دفتر، اکسل یا پیام‌رسان نگه می‌دارید و دوست ندارید؟
- از چه سرویس‌های کسب‌وکاری استفاده می‌کنید و چقدر می‌دهید؟ (پل شخصی-کاری)

### IND-03 دانشجوی کارشناسی
- یک ترم را تعریف کنید: کی فشار بیشتر است؟ تکالیف و جزوه را کجا نگه می‌دارید؟
- از هوش مصنوعی برای تکلیف یا درس استفاده می‌کنید؟ کجا کمک کرد و کجا اشتباه کرد؟
- بودجه ماهانه برای اینترنت و برنامه‌ها چقدر است (بازهٔ تقریبی)؟

### IND-02 داوطلب کنکور (با رضایت والد برای زیر ۱۸ سال)
- یک روز مطالعه را تعریف کنید؛ برنامه را کی و چطور می‌ریزید؟
- از چه سرویس آزمون یا کلاس استفاده می‌کنید؟ چه کسی پولش را می‌دهد؟
- بعد از آزمون آزمایشی چه می‌کنید؟ ضعف‌ها را چطور پیدا می‌کنید؟
- Safety: no medical or mental-health probing; if distress appears, stop and offer a referral (CAP-059 principle).

### IND-20 بازنشسته و سالمند (مورد تنشی: صدامحور)
- Prefer a family member present with consent. Ask about phone use today: voice messages? who helps? 
- آخرین بار که برای یک کار اداری، دارو یا نوبت دکتر مشکل داشتید چه شد؟
- اگر می‌توانستید فقط حرف بزنید و جواب بشنوید، به چه کاری اول می‌گفتید؟
- Skip pricing questions; ask who would pay (usually adult child).

### IND-14 اهل حرفه و خدمات میدانی (مورد تنشی: صدامحور و نقدی)
- آخرین کاری که برآورد قیمت دادید را از تماس مشتری تا پرداخت بگویید.
- مشتری‌ها چطور پیدا می‌شوند؟ پیگیری پول و یادآوری را چطور انجام می‌دهید؟
- روی گوشی چه کارهایی را با صدا انجام می‌دهید؟ نوشتن چقدر سخت است؟

## 5. Short consumer survey (نظرسنجی کوتاه، ۱۵ پرسش)

Estimated time 5 minutes. Run only after P1. Screener first (age band, city size, whether they used any AI assistant in the last 30 days). Report the sampling channel and its bias (online, phone-owning, VPN-capable people are over-represented; research A, E).

1. چه سنی دارید؟ (۱۸–۲۴، ۲۵–۳۴، ۳۵–۴۴، ۴۵–۵۴، ۵۵+)
2. کدام جمله به شما نزدیک‌تر است؟ (دانشجو یا دانش‌آموز، شاغل، صاحب کسب‌وکار، فریلنسر یا فروشنده آنلاین، خانه‌دار، والدین، بازنشسته، سایر)
3. در ماه گذشته از کدام ابزارها برای کارهای روزمره استفاده کردید؟ (پیام‌رسان‌ها، یادداشت، تقویم، اکسل، هوش مصنوعی؛ چندگزینه‌ای)
4. در ماه گذشته چند بار از هوش مصنوعی استفاده کردید؟ (هرگز، ۱–۳، ۴–۱۰، بیش از ۱۰)
5. آخرین بار برای چه کاری؟ (متن باز)
6. کدام ابزار هوش مصنوعی؟ (ChatGPT، بله، گپ‌جی‌پی‌تی، آوال، سایر، نمی‌دانم)
7. از ۱ تا ۵، کیفیت فارسی آن چقدر خوب بود؟
8. از این کارها، سه تا را که بیشتر وقتتان را می‌گیرد انتخاب کنید. (فهرست ۱۵ گزینه از دامنه‌ها: یادآوری و برنامه، پول و قسط، مدارک، درس، کار و نامه، خرید، سلامت و نوبت، خانواده، فروش آنلاین…)
9. از ۱ تا ۵، برای هر کار مهم، چقدر اذیت‌تان می‌کند؟ (سه کار انتخابی)
10. چه نوع اطلاعاتی را حاضرید به یک دستیار ایرانی بدهید؟ (چندگزینه‌ای: نام، شغل، برنامه روزانه، مدارک، پول، سلامت، فرزندان، هیچ‌کدام)
11. کدام مورد اعتماد شما را بیشتر می‌کند؟ (حذف کامل داده، دیدن آنچه می‌داند، اجرا روی سرور ایران، ضبط نشدن، شناخته‌شدگی برند)
12. ترجیح می‌دهید دستیار کجا باشد؟ (داخل بله، برنامه جدا، وب‌سایت، پیامک، صدا)
13. اگر سه ماه آزمایش کنید چه چیزی شما را نگه می‌دارد؟ (یادآوری، صرفه‌جویی زمان، کیفیت جواب، قیمت، ایمنی)
14. برای هوش مصنوعی یا برنامهٔ مشابه الان ماهانه پرداخت می‌کنید؟ (خیر، بله؛ بازه پرداخت)
15. اگر پرداخت لازم باشد چه شکلی را ترجیح می‌دهید؟ (اشتراک ماهانه، شارژ کیف پول و مصرف، خرید بسته یک‌باره، فقط رایگان)

## 6. Diary study template (دفترچه یادداشت روزانه)

Length: 7 days (14 for IND-05 and IND-02). Channel: a Bale or Telegram message or a form; one entry takes under 2 minutes; small compensation set by the founder.

| Field | Prompt (Persian) |
|---|---|
| زمان | چه ساعتی؟ |
| موقعیت | کجا بودید و چه می‌کردید؟ |
| نیاز | امروز کجا دلتان می‌خواست کسی کمک کند؟ |
| کار | چه کاری بود؟ (جمله خودتان) |
| چه کردید | با چه ابزاری یا از چه کسی کمک گرفتید؟ |
| نتیجه | حل شد؟ چقدر طول کشید؟ |
| احساس | ۱ تا ۵ (خسته‌کننده تا راحت) |
| اطلاعات | اطلاعات شخصی لازم بود؟ چه نوع؟ (بدون ذکر جزئیات حساس) |
| دستیار | اگر دستیار بود، چه می‌خواستید بگویید؟ (جمله دقیق) |

Analysis: each entry becomes an event (feeds VAL-03 coding) and a prompt example for `need-prompts.csv` if consent allows. Never ask for IDs, card numbers or health detail.

## 7. Prototype test scenarios (سناریوهای آزمون نمونه)

Use Wizard-of-Oz (a human operates) before any build. No real third-party actions without consent. Task success = the participant says the outcome is usable and an observer agrees.

| ID | Scenario (task given) | Measures | Segments |
|---|---|---|---|
| PT-1 | "یادآور بساز: قسط اول ماه، سررسید چک، قرار دکتر" in spoken or typed Persian, with Jalali dates | time to done, date errors | IND-17, IND-08, IND-03 |
| PT-2 | Upload a photo of an official letter or contract page; ask "این یعنی چی؟" | comprehension, trust in answer, OCR errors | IND-05, IND-17, IND-12 |
| PT-3 | Write a product caption and reply to a customer DM | edit distance, would-send rate | IND-12 |
| PT-4 | Build a 30-day Konkur or language study plan | adherence at day 7 | IND-02, IND-03, IND-05 |
| PT-5 | "Show what you know about me" and delete one item | understanding, trust change | all |
| PT-6 | Onboarding: answer 5 questions and receive a first useful result | seconds to first result, completion | all |
| PT-7 | Voice-only reminder and note, no typing | success rate, repetition | IND-20, IND-14 |
| PT-8 | Personal request sent to a clinic or shop (bridge, S1 and S7 in `business-personal-bridge.md`) | consent understanding, willingness | IND-17, IND-12 |
| PT-9 | Outage mode: national network only; same tasks | task success with local model | IND-03, IND-07 |

## 8. Experiments

### 8.1 Willingness to pay (methods only, no prices proposed)
- **Van Westendorp price sensitivity (VAL-16):** four questions per participant for a described bundle: too cheap (doubt quality), cheap (bargain), expensive (hesitate), too expensive (no way). Persian wording example: «در چه قیمتی فکر می‌کنید این سرویس آن‌قدر ارزان است که کیفیتش را زیر سؤال ببرید؟» Intersections give acceptable range. Run per segment and per payer (self vs parent).
- **Price ladder / Gabor-Granger (VAL-17):** show ascending toman levels in randomised order and ask purchase intent; the levels should be derived from cost data (`monetization.md`) and reseller anchors, not invented. Report as ranges with sample size.
- **Payer and structure tests (VAL-18, VAL-19):** compare wallet, subscription, one-off pack preference; ask how much they would top up in one go.
- **Behavioural check (preferred over stated):** concierge participants receive a real payment link for continued service (limited by the Zibal cap and the plan model); a payment counts, a "yes" does not.

### 8.2 Onboarding experiments (VAL-05)
Variants: (A) zero questions, start chatting; (B) five questions (role, city, goals, devices, language register); (C) pick-a-pack first; (D) import from a message or document. Metrics: seconds to first useful result, completion, day-1 return. Questions are catalogued as ONB-xx in the onboarding document, not here.

### 8.3 Feature prioritisation (VAL-23)
MaxDiff or best-worst over 12 to 16 capabilities per respondent, drawn from `data/prioritization-capabilities.csv`; compare with the computed priority index. Also a "fake door" menu inside the concierge (which pack do they open first) with no promise of delivery.

### 8.4 Retention experiments (VAL-08, VAL-12)
Test one hook at a time: daily briefing (CAP-033), reminders (CAP-026), weekly summary, a follow-up that the assistant sends, versus none. Cohorts of 20 or more per arm are unlikely at pilot size; report effect as direction with confidence interval, never as significance claims on tiny samples.

## 9. Metrics (معیارها) and proposed thresholds

All thresholds are **proposals**. #380 (personal assistant that becomes your software) states its own proposed measures: registration to first useful result under 60 seconds, onboarding success above 80 percent, day-7 retention above 25 percent, paid operations with receipts 100 percent, zero cross-person data exposure, zero operations over authorised limits, zero duplicate external effects, zero unapproved sensitive actions. These are reused here as starting points, not endorsed.

| Metric | Definition | Proposed threshold | Source of threshold |
|---|---|---|---|
| Time to first useful outcome (TTFV) | seconds from sign-up to a result the user marks useful | median < 60 s | #380 proposal |
| Onboarding completion | share finishing onboarding | > 80 percent | #380 proposal |
| First-day activation | share completing one useful task on day 0 | to be set after P3 baseline | none; do not invent |
| D7 retention | share active on day 7 | > 25 percent | #380 proposal |
| D30 retention | share active on day 30 | to be set after D7 baseline | none |
| Weekly useful tasks | tasks per active user per week marked useful | north-star candidate: weekly users completing a useful personal task (#380) | #380 |
| Pack activation | share of users who use a pack at least twice in 14 days | to be set after P3 | none |
| Repeat workflow usage | same workflow done again within 30 days | to be set | none |
| Paid conversion | share of active users paying within 30 days | compare to break-even in `monetization.md` section 5.4 | derived from cost data, not external benchmark |
| Cost per active user | `k * M * c + S * s` per month (monetization 5.1) | below contribution margin at tested price | cost data |
| Trust | share who say they would share sensitive data; "what you know about me" usage | measured in survey Q10 and PT-5; no target before baseline | none |
| Task success | observer-confirmed success in prototype tests | to be set per task after pilot; an interim bar of 80 percent for simple tasks is a proposal | proposal |
| Safety events | harmful answers, leaks, unapproved actions per 1,000 sessions | 0 for leaks and unapproved actions | #380 proposal |

## 10. Assumptions that could invalidate the product

Full list with methods and thresholds is in the CSV. The ones most likely to be fatal:

1. People already satisfied with ChatGPT through VPN, Bale AI or GapGPT see no reason to switch (VAL-01, VAL-10). Bale has 17.5M monthly AI users company-reported (research B), so the incumbent is strong.
2. Persian quality or local-model quality is not good enough at an affordable cost, especially for Iranian legal, cultural and official-process tasks (VAL-02, VAL-30; research B section 4).
3. Willingness to pay is too low for the inference cost per active user (VAL-16, VAL-17, VAL-22).
4. Users do not trust a domestic provider with sensitive data (research D section 3) or will not fill memory (VAL-06, VAL-09).
5. The 80 percent claim is a modelling artifact (VAL-03).
6. Legal or licensing duties for consumer AI services are heavier than assumed (VAL-29; research D "Needs a qualified Iranian lawyer").
7. Free tier abuse and SMS cost make acquisition unprofitable (VAL-20).
8. Businesses do not want personal-side requests, killing the bridge (VAL-24, VAL-25).

## 11. How evidence updates the matrix (قواعد به‌روزرسانی)

Confidence grades as used in `needs.csv`: A named source with a number in the research files; B reported qualitatively by a credible source; C reasoned inference from related evidence; D pure hypothesis.

| Change | Rule (proposal) |
|---|---|
| D to C | A cited desk source or one structured interview supports the need |
| C to B | Behavioural evidence (type B in coding, not opinion) from at least 3 independent participants in at least 2 segments, or one credible quantified source |
| B to A | A quantified measurement (survey with stated sample, pilot metric, or official statistic) with source and date |
| Downgrade | Contradicting behavioural evidence from 3 or more participants, or a source found wrong. Record why. Never delete a row; mark `status` |
| Segment score (0 to 4) | Move by at most 1 per evidence round; move by 2 only with a quantified source. Record `rationale_short` |
| "?" scores | Replace only with evidence; do not fill with the row average |
| Priority | Recompute after each round with the same scripts; if a rank flips with one input moving by 1, treat as a tie (roadmap rule) |
| Capability monetisation and complexity | Update from pilot cost data (`k`, `M`, `c`) |
| New need or capability | Mint the next ID; add the source (interview code or survey) |

Versioning: matrix releases are tagged `individuals-matrix vN.M` with a date and a short changelog in the matrix README; N increments after each phase gate (P1 to P5), M after smaller evidence batches. Raw interview notes stay outside the repo; the repo gets only coded, de-identified findings. Each changed row cites a VAL id and a date.

## Open questions

- Does the founder approve interviews with real people while #380 and #381 are on hold? Recruitment channel and compensation also need a go.
- Recruitment for minors (IND-02, IND-23) and for IND-20 needs a parental or family consent protocol; who writes it, and should a lawyer review (research D minors gap)?
- Who runs the concierge test (founder, an agent, a contractor) and with which tools, given Iranian-provider-only and no personal data on foreign services?
- Is a pilot cohort of 20 to 50 people enough given the wide segment set, or should the pilot be limited to IND-12 and IND-05 first (the two most robust under sensitivity analysis, still hypotheses)?
- Which data may be stored from interviews (voice, text) and for how long? Needs a retention rule consistent with the repo's personal-data rules.
- Should VAL results feed a public roadmap page or stay internal?

## Sources

- `docs/roadmap/README.md` (method: manual before automatic, five interviews per archetype, hypothesis cells).
- `analysis_summary.md` (coverage and ranking, with caveats), `data/prioritization-segments.csv`, `data/prioritization-capabilities.csv`, `data/needs.csv`, `data/segments.csv`.
- #380 (personal assistant that becomes your software), section 13 "Measures from day one (proposed targets)".
- Research A (demographics), B (competitors and tech, Bale AI report), D (legal, trust, minors gap, OWASP), E (needs evidence).
- `monetization.md` and `business-personal-bridge.md` in this folder.
