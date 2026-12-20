# Individual taxonomy (طبقه‌بندی افراد)

Individuals are not classified by occupation alone. A person holds **several overlapping identities** and changes them over time (student → employee → parent), so the model separates two things:

1. **Canonical need-based segments** (`IND-xx`) — a small set of situations whose *needs differ meaningfully*, analogous to the business matrix's archetypes (A1–A7: grouped by how they operate, not by trade name). A person has one *primary* segment at a time and any number of *overlays* (see [personalization.md](personalization.md)).
2. **Reusable attributes** (`ATT-xx`) — modifiers that change *how* the product behaves, not *what* is needed (life stage, digital capability, accessibility, connectivity, device, income pattern, region/language, goals). Attributes are **not** multiplied into segments: that would create the Cartesian product the brief warns against.

```mermaid
flowchart LR
  P[Person] --> S1[Primary segment IND-xx]
  P --> S2[Overlay segments]
  P --> A[Attributes ATT-xx]
  S1 --> N[Needs NEED-xxx]
  S2 --> N
  A --> B[Product behaviour: tone, defaults, offline, voice, safety]
  N --> C[Capabilities CAP-xxx]
```

## Why not by occupation only

- The business roadmap already groups by operating pattern (revenue model, interaction, inventory…). Individuals are grouped the same way: by *recurring problem pattern* (exam cycle, job-search loop, household run, caregiving, project-based freelance…).
- Occupation lists in the brief (software developer, surveyor, accountant…) collapse into a few patterns: IND-09 technical professionals, IND-10 licensed professionals, IND-11 freelancers, IND-14 field workers. Profession-specific needs live in **feature packs** (PACK-xx), not in more segments.
- Every dimension in the brief (A life stage, B education, C employment, D family roles, E financial circumstances, F interests, G goals/transitions, H digital capability/accessibility) is covered: A, H, E → attributes; B, C, D → segments; F → PACK-xx interest packs and IND-22; G → ATT-GOAL-xx overlays.

## Canonical segments (25)

| ID | Persian | English | Group | Operating pattern |
|---|---|---|---|---|
| IND-01 | دانش‌آموز متوسطه | Secondary school student | learning | Daily homework + exam cycles; parent-supervised |
| IND-02 | داوطلب کنکور | Konkur candidate | learning | Months-long structured exam prep; test-heavy |
| IND-03 | دانشجوی کارشناسی | Undergraduate student | learning | Semester cycles; assignments, exams, dorm life |
| IND-04 | دانشجوی تحصیلات تکمیلی و پژوهشگر | Graduate student and researcher | learning | Long projects: thesis, papers, citations |
| IND-05 | متقاضی مهاجرت و تحصیل خارج | Migration and study-abroad applicant | transition | Multi-month application pipeline; documents, tests, deadlines |
| IND-06 | کارجو و تازه‌فارغ‌التحصیل | Job seeker and new graduate | work | Search-apply-interview loops |
| IND-07 | کارمند | Salaried employee | work | Routine office work; meetings, email, reports |
| IND-08 | مدیر و صاحب کسب‌وکار کوچک | Manager and small-business owner | work | Runs people and money; bridge to Karbaft Business |
| IND-09 | متخصص فنی (برنامه‌نویس، مهندس) | Technical professional (developer, engineer) | work | Project-based technical work; documentation and code |
| IND-10 | متخصص دارای مجوز (پزشک، وکیل، حسابدار، معمار…) | Licensed professional (doctor, lawyer, accountant, architect) | work | Client/patient work + continuing learning + admin |
| IND-11 | فریلنسر و دورکار | Freelancer and remote worker | work | Variable income, multiple clients, often foreign |
| IND-12 | تولیدکنندهٔ محتوا و فروشندهٔ آنلاین | Content creator and online seller | work | Daily posting, replies, orders via social/messengers |
| IND-13 | معلم و مدرس | Teacher and tutor | work | Lesson prep, grading, parent contact |
| IND-14 | اهل حرفه و خدمات میدانی | Tradesperson and field worker | work | Jobs on site; estimates, scheduling, cash payments |
| IND-15 | کشاورز و ساکن روستا | Farmer and rural resident | work | Seasonal cycles; weather, prices, intermittent connectivity |
| IND-16 | مدیر خانه و خانوار | Household manager | home | Daily household: meals, shopping, bills, schedules |
| IND-17 | والدین | Parents of children and teens | family | Child schooling, health, activities, safety |
| IND-18 | در آستانهٔ ازدواج و زوج جدید | Couples preparing marriage and newlyweds | transition | Planning, budgeting, family coordination |
| IND-19 | مراقب خانوادگی از سالمند یا بیمار | Family caregiver | family | Appointments, medication, paperwork for a relative |
| IND-20 | بازنشسته و سالمند | Retired and older adult | life stage | Slow routine; health, family, pension, devotion |
| IND-21 | پس‌انداز و سرمایه‌گذار خرد | Saver and retail investor | money | Watching prices; buying gold/currency/stock |
| IND-22 | علاقه‌مند به سبک زندگی و سرگرمی | Lifestyle and hobby enthusiast | interest | Self-chosen activities: fitness, cooking, travel, reading, gaming |
| IND-23 | نوجوان | Teenager (13-17) | life stage | School + social + entertainment |
| IND-24 | فرد با نیاز دسترس‌پذیری | Person with accessibility needs | capability | Same life, different interaction channel |
| IND-25 | کودک زیر ۱۳ سال (از طریق والد) | Child under 13 (via parent) | life stage | Parent-mediated only |

Segments IND-24 (accessibility) and IND-25 (child under 13, parent-mediated) are **cross-cutting / guarded**: IND-24 is also an attribute (ATT-ACC); IND-25 is not offered a direct account until legal review (see [privacy-and-safety.md](privacy-and-safety.md)). They are scored in the matrix but excluded from need weights.

### Mapping from the brief's categories

| Brief dimension | Where it lives |
|---|---|
| Life stage | ATT-LS-01..07 (+ IND-23 teen, IND-25 child, IND-20 older adult) |
| Education (primary → PhD, Konkur, language learners, teachers) | IND-01, 02, 03, 04, 13 + PACK-01..05 |
| Employment & professional identity | IND-06..IND-15 (+ packs for professions) |
| Family & social roles | IND-16..IND-19 |
| Financial circumstances | ATT-INC-01..04, IND-21 |
| Interests & lifestyle | IND-22 + interest packs (PACK-18, 20, 22, 29, 30, 33) |
| Goals & transitions | ATT-GOAL-01..14 (overlays), IND-05 migration, IND-18 marriage |
| Digital capability & accessibility | ATT-DIG-01..05, ATT-ACC-01..04, ATT-NET, ATT-DEV, IND-24 |

## Attributes (45)

| ID | Dimension | Persian | English | Effect on product |
|---|---|---|---|---|
| ATT-LS-01 | life_stage | کودک | Child 0-12 | Parent-mediated only |
| ATT-LS-02 | life_stage | نوجوان | Teen 13-17 | Safe default mode, parent policy |
| ATT-LS-03 | life_stage | جوان تحصیل‌کرده | Young adult 18-25 | Fast onboarding, study + job |
| ATT-LS-04 | life_stage | بزرگسال جوان / آغاز شغل | Adult 26-35 | Career, marriage, housing |
| ATT-LS-05 | life_stage | میانسال | Adult 36-55 | Family, mortgage-like pressure, peak work |
| ATT-LS-06 | life_stage | نزدیک بازنشستگی | Pre-retirement 56-64 | Pension, health |
| ATT-LS-07 | life_stage | بازنشسته و سالمند | Retired 65+ | Voice-first, large type, simple flow |
| ATT-DIG-01 | digital_capability | اولین گوشی هوشمند | First-time smartphone user | Voice, minimal UI, guided steps |
| ATT-DIG-02 | digital_capability | سواد دیجیتال پایین | Low digital literacy | No jargon, fewer choices |
| ATT-DIG-03 | digital_capability | کاربر معمولی | Ordinary user | Default experience |
| ATT-DIG-04 | digital_capability | کاربر پیشرفته | Advanced user | Shortcuts, model choice, export |
| ATT-DIG-05 | digital_capability | کاربر فنی | Technical power user | API, automation, custom apps |
| ATT-ACC-01 | accessibility | صدا-محور | Voice-first | Voice in/out as primary |
| ATT-ACC-02 | accessibility | کم‌بینا/نابینا | Visual impairment | Screen-reader, large text, audio |
| ATT-ACC-03 | accessibility | ناشنوا/کم‌شنوا | Hearing impairment | Text/visual alternatives |
| ATT-ACC-04 | accessibility | حرکتی/شناختی | Motor or cognitive | Large targets, simple language, patience |
| ATT-NET-01 | connectivity | اینترنت پایدار | Stable connection | Full features |
| ATT-NET-02 | connectivity | اینترنت ضعیف/گران | Poor or expensive data | Light mode, text-first, resumable |
| ATT-NET-03 | connectivity | اینترنت بین‌الملل قطع (اینترنت ملی) | International cut, national network only | Domestic-only path, queue and degrade |
| ATT-NET-04 | connectivity | آفلاین مقطعی | Intermittent offline | Offline notes/reminders, sync later |
| ATT-DEV-01 | device | گوشی ارزان / کم‌حافظه | Low-end phone | PWA light, small downloads |
| ATT-DEV-02 | device | گوشی میان‌رده یا بالا | Mid/high phone | Full PWA/app |
| ATT-DEV-03 | device | رایانه / لپ‌تاپ | Laptop or desktop | Large-screen workflows |
| ATT-DEV-04 | device | دستگاه مشترک خانواده | Shared family device | Profile lock, privacy |
| ATT-INC-01 | income | درآمد ثابت ماهانه | Fixed monthly income | Budget-by-month |
| ATT-INC-02 | income | درآمد متغیر | Variable income | Cashflow smoothing |
| ATT-INC-03 | income | بدون درآمد / وابسته | No income / dependent | Free tier, family plan |
| ATT-INC-04 | income | درآمد ارزی یا دورکار خارجی | Foreign-currency or foreign-client income | Payments friction |
| ATT-REG-01 | region | شهر بزرگ | Large city | Services richer |
| ATT-REG-02 | region | شهر کوچک/روستا | Small town/rural | Fewer services, connectivity |
| ATT-REG-03 | region | زبان یا گویش محلی غیرفارسی | Non-Persian mother tongue | Azeri, Kurdish, Arabic, Luri, Baluchi etc. |
| ATT-GOAL-01 | goal | آمادگی امتحان | Preparing exam | Study plan |
| ATT-GOAL-02 | goal | یافتن شغل | Finding a job | CV, interview |
| ATT-GOAL-03 | goal | تغییر مسیر شغلی | Career change | Skill map |
| ATT-GOAL-04 | goal | یادگیری زبان | Learning a language | Practice loop |
| ATT-GOAL-05 | goal | یادگیری مهارت | Learning a skill | Curriculum |
| ATT-GOAL-06 | goal | شروع کسب‌وکار | Starting a business | Business bridge |
| ATT-GOAL-07 | goal | پس‌انداز / خرید بزرگ | Saving / major purchase | Budget |
| ATT-GOAL-08 | goal | ازدواج | Getting married | Planning |
| ATT-GOAL-09 | goal | فرزندآوری | Becoming a parent | Parenting |
| ATT-GOAL-10 | goal | جابه‌جایی منزل | Moving home | Checklist, rent |
| ATT-GOAL-11 | goal | مهاجرت | Migration | Pipeline |
| ATT-GOAL-12 | goal | بازنشستگی | Retirement | Planning |
| ATT-GOAL-13 | goal | بهبود سلامت و عادت‌ها | Health habits | Habits |
| ATT-GOAL-14 | goal | افزایش بهره‌وری | Productivity | Tasks, planning |

## Evidence status

Segment definitions are **hypotheses** informed by research A (demographics) and E (needs evidence). Verified population facts that bear on segments: AI use by age (15–29: 54.2%, 30–49: 31.2%, 50+: 16.1%), education (graduates >50%, below diploma 11.3%) and place (provincial centres 43.7%, villages 12.4%) from the ISPA phone survey of Sept 2025 [SECONDARY via Zoomit] — see [research/A-demographics.md](research/A-demographics.md). No segment size is claimed beyond what that file records; most sizes are **NOT FOUND**.

## Open questions

- Is IND-07 (salaried employee) too broad? Split by government vs private after validation.
- Should IND-22 (lifestyle enthusiast) be dissolved into interest packs only?
- Which segment is the child-safe path for IND-23 (teen): parent-linked account or school partnership?

## Sources

[research/A-demographics.md](research/A-demographics.md), [research/E-needs-evidence.md](research/E-needs-evidence.md); existing method: [../README.md](../README.md).