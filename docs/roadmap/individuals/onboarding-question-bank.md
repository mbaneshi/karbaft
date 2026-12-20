# Onboarding question bank (بانک پرسش‌های آشنایی)

Status: PROPOSAL. Nothing here is built. Companion to [onboarding.md](onboarding.md). Machine-readable source: [data/onboarding-questions.csv](data/onboarding-questions.csv) (50 questions, ONB-001..ONB-050). This file is a readable view of that CSV; if they differ, the CSV wins.

All Persian copy is draft UX text for founder and native-speaker review [HYPOTHESIS: tone untested with real users]. Option lists are in the CSV (`options` column, separated by `;`). Every question is skippable unless the "Req" column says otherwise.

## 1. Rules for the bank

1. Basic service (chat, a reminder, a calculator) never depends on an answer. Only ONB-004 (are you 18+) is a gate, and it gates sensitive packs and memory, not chat.
2. No medical, financial, religious or children's-data question appears without a contextual trigger from the user's own request (ONB-019, 020, 021, 022, 036, 037, 039). Basis: research-D section 1 reports E-Commerce Law Arts.58-59 treating religion, beliefs and physical/mental state as protected data [SECONDARY]; whether they bind an AI assistant needs an Iranian lawyer, so this is a conservative [INFERENCE].
3. Never ask for amounts (income, balance), national ID, exact address, birth date, children's names or health diagnoses.
4. Every question has a defined skip behaviour: skipping never degrades the service below plain chat, and is never read as "no" for a safety purpose (skip on ONB-004 means the cautious path).
5. At most 3 questions in the first visit; at most 1 per later session unless the user is configuring something (see onboarding.md).
6. Option text is user-facing; the mapping to roles, packs and capabilities lives in the CSV columns, never in the UI.
7. Answers are stored as "explicit" and only become "memory" after confirmation (see personalization.md).

## 2. The opening question (ONB-001): options mapped to packs

Opening copy: «دوست داری بیشتر تو چه زمینه‌هایی کمکت کنم؟» (multi-select, skippable). Selecting an option offers the listed packs; it never activates them by itself (see progressive-disclosure.md). Pack IDs resolve to data/feature-packs.csv.

| # | Option (user-facing) | Offers packs | Core capabilities it relies on |
|---|---|---|---|
| 1 | درس و یادگیری | PACK-01 School; PACK-02 Konkur; PACK-03 University; PACK-04 Research and thesis | CAP-016, CAP-026, CAP-028 |
| 2 | کار و کسب درآمد | PACK-06 Career; PACK-07 Office productivity; PACK-13 Freelancing; PACK-31 Small business bridge | CAP-009, CAP-021 |
| 3 | مدیریت پول و هزینه‌ها | PACK-14 Personal finance; PACK-15 Investment research (only after PACK-14) | CAP-056, CAP-053 |
| 4 | زندگی روزمره | PACK-16 Household; PACK-18 Cooking; PACK-19 Shopping; PACK-25 Government admin; PACK-34 Scam shield; PACK-36 Resilience kit | CAP-026, CAP-060, CAP-061 |
| 5 | خانواده و فرزندان | PACK-16 Household; PACK-17 Parenting; PACK-35 Elder care | CAP-050, CAP-026 |
| 6 | سلامتی و ورزش | PACK-20 Fitness and nutrition; PACK-21 Health organisation (explicit opt-in only) | CAP-059, CAP-044 |
| 7 | تولید محتوا | PACK-12 Content and social; PACK-11 Design | CAP-009, CAP-015 |
| 8 | برنامه‌نویسی | PACK-09 Programming; PACK-32 Personal app builder (advanced, wave W6) | CAP-007, CAP-005 |
| 9 | یادگیری زبان | PACK-05 Language learning | CAP-011, CAP-012 |
| 10 | رشد فردی | PACK-27 Personal development; PACK-28 Journaling; PACK-29 Reading | CAP-028, CAP-023 |
| 11 | برنامه‌ریزی و مدیریت زمان | No dedicated pack in the registry; served by core capabilities | CAP-026, CAP-027, CAP-028 |
| 12 | فعلاً فقط می‌خوام گفتگو کنم | None; plain chat, nothing offered until the user asks | CAP-001 |

Registry notes: (a) option 11 has no PACK because planning is a core capability, not a pack; proposal: make it the default Today view. (b) PACK-22 Travel, PACK-23 Migration, PACK-24 Legal documents, PACK-26 Property, PACK-30 Entertainment and PACK-33 Cultural/spiritual have no first-screen option; they surface through request triggers and a "More" list, which keeps the opening list at 12 (long lists hurt low-literacy users [INFERENCE]). PACK-10 Engineering is reached through role questions (ONB-012, ONB-016).

## First visit (the only questions allowed before the first useful answer)

| ID | Persian copy | Purpose | Req | Priv | Audience | Skip behaviour |
|---|---|---|---|:--:|---|---|
| ONB-001 | دوست داری بیشتر تو چه زمینه‌هایی کمکت کنم؟ | Seed the Home/Today and suggestions; choose which packs to offer (never auto-activate) | no | 1 | all | Skip = plain chat; interests inferred later only from explicit requests and offered, not assumed |
| ONB-002 | دوست داری صدات کنم چی؟ | Greeting and addressing; no legal name needed | no | 1 | all | Skip = no name; neutral greeting |
| ONB-003 | ترجیح می‌دی با هم رسمی‌تر حرف بزنیم یا خودمونی؟ | Persian register is a core UX choice; also tone for elders and teens | no | 1 | all | Skip = default to the register the user writes in; mirror it |
| ONB-004 | بالای ۱۸ سال هستی؟ | Route minors to the guarded path; coarse gate, no birth date | yes (gate only) | 2 | all | Skip = treat as unverified minor for sensitive packs and memory; basic chat still works |
| ONB-005 | چند سالته؟ (فقط برای اینکه مناسب سنت کمکت کنم) | Separate under-13 (parent-mediated) from 13-17 (safe default mode) | yes (if ONB-004 = no) | 2 | IND-23;IND-25;IND-01;IND-02 | Skip = most restrictive path (under-13 flow: ask a parent to continue) |
| ONB-007 | ترجیح می‌دی بیشتر بنویسی یا صحبت کنی؟ | Voice-first path for low literacy, elders, accessibility | no | 1 | all | Skip = text; voice offered contextually |
| ONB-008 | نوشته‌ها برات خوب دیده می‌شن یا بزرگ‌ترشون کنم؟ | Accessibility toggle shown live (preview), not a questionnaire | no | 1 | all | Skip = default size; setting stays one tap away in Settings |
| ONB-010 | اینترنتت محدود یا گرونه؟ اگه آره، حالت کم‌مصرف رو روشن کنم؟ | Low-bandwidth mode; also a prompt on repeated failures | no | 1 | all | Skip = standard mode; offer light mode automatically after slow loads |
| ONB-029 | می‌خوای چیزایی که بهم می‌گی رو یادم بمونه؟ | Memory consent; default is ask-before-saving, visible and editable | yes (default preselected: ask each time) | 3 | all | Skip = ask each time (never silent saving) |

## Day 1 (after the first useful outcome)

| ID | Persian copy | Purpose | Req | Priv | Audience | Skip behaviour |
|---|---|---|---|:--:|---|---|
| ONB-012 | الان بیشتر کدوم‌یکی از اینا به تو می‌خوره؟ | Map to IND segments; multi-role is normal | no | 1 | all | Skip = role inferred only from explicit statements and confirmed first |
| ONB-024 | الان مهم‌ترین چیزی که می‌خوای بهش برسی چیه؟ | Primary goal; free text first, chips second; creates a goal object (CAP-028) only after confirmation | no | 2 | all | Skip = no goals stored; ask again only after repeated related requests |
| ONB-025 | می‌خوای برای این هدف مهلت یا زمان‌بندی بذاریم؟ | Create dated milestones and reminders | no | 1 | all | Skip = no deadline; goal stays soft |
| ONB-030 | تاریخچهٔ گفتگوهات ذخیره بشه یا بعد از هر گفتگو پاک بشه؟ | History retention choice; guest mode always delete | no | 3 | all | Skip = platform default retention shown plainly |
| ONB-043 | این کار انجام شد، فایده داشت؟ | First-outcome check: measures success, trains suggestions; thumbs plus optional reason | no | 1 | all | Skip = silent; ask at most once per session |
| ONB-044 | کدوم قسمتش به دردت نخورد؟ | Collect failure reason (wrong, too long, too basic, wrong Persian) | no | 1 | all | Skip = none |
| ONB-045 | دیروز دربارهٔ موضوعی صحبت کردیم؛ می‌خوای ادامه بدیم یا یه یادآوری برات بذارم؟ | Day-two return hook based on explicit open tasks only | no | 1 | all | Skip = none; never nag more than once |

## First week

| ID | Persian copy | Purpose | Req | Priv | Audience | Skip behaviour |
|---|---|---|---|:--:|---|---|
| ONB-009 | جواب‌ها کوتاه و سرراست باشن یا مفصل و توضیح‌دار؟ | Answer length and style preference | no | 1 | all | Skip = medium; adapt from explicit feedback only |
| ONB-011 | به چه زبانی راحت‌تری؟ | Persian / English / mixed; non-Persian mother tongue noted for future support | no | 1 | all | Skip = detect from user messages |
| ONB-028 | هر صبح یه خلاصهٔ کوتاه از کارهای امروزت برات بفرستم؟ | Opt-in to the daily briefing; off by default | no | 2 | all | Skip = off |
| ONB-050 | اگه اینترنت بین‌الملل قطع شد، نسخهٔ آفلاین یادداشت‌ها و یادآورهات همیشه آماده باشه؟ | Opt-in resilience kit; explains what works offline | no | 1 | all | Skip = offer again at next outage |

## Contextual (asked only when the user's own request triggers them)

| ID | Persian copy | Purpose | Req | Priv | Audience | Skip behaviour |
|---|---|---|---|:--:|---|---|
| ONB-006 | برای اینکه کنارت باشم، کدوم روش یادآوری و پیام برات بهتره؟ | Pick notification channel; SMS costs money, Bale/Eitaa may be free | no | 2 | all | Skip = in-app only; no phone number used for marketing or reminders |
| ONB-013 | چه مقطعی درس می‌خونی؟ | Tailor study help to level | no | 1 | IND-01;IND-03;IND-04 | Skip = ask again only when a study request needs it |
| ONB-014 | رشته یا درس‌هایی که الان بیشتر درگیرشونی چیه؟ | Context for study help; no grades or ID | no | 1 | IND-01;IND-02;IND-03;IND-04 | Skip = none |
| ONB-015 | برای کنکور کدوم رشته رو می‌خونی و چند وقت دیگه امتحانه؟ | Konkur plan with deadline; sets seasonal reminders | no | 2 | IND-02;IND-23 | Skip = general study mode, no deadline |
| ONB-016 | کارت چیه؟ در حد یه جمله بگو. | Job context for writing, office, career help; no employer name needed | no | 1 | IND-06;IND-07;IND-08;IND-09;IND-10;IND-11;IND-12;IND-13;IND-14 | Skip = none |
| ONB-017 | درآمدت از کجا می‌آد؟ | Employee vs owner vs freelancer distinction drives pack offers (not income amount) | no | 3 | IND-06;IND-07;IND-08;IND-11;IND-12 | Skip = none; never ask amounts |
| ONB-018 | دنبال کار هستی؟ چه نوع کاری؟ | Offer CV and interview help | no | 1 | IND-06;IND-05 | Skip = none |
| ONB-019 | دوست داری بیشتر روی چی تمرکز کنیم: ثبت هزینه‌ها، پس‌انداز، یا قسط و بدهی؟ | Open the finance pack with the right starting view; only on the user's own finance request | no | 3 | IND-03;IND-07;IND-16;IND-21 | Skip = calculators only, nothing stored |
| ONB-020 | بچه‌ای هم هست که بخوای در موردش کمک بگیری؟ | Parent path; never collect child names or photos by default | no | 3 | IND-17;IND-16 | Skip = family pack without child profile |
| ONB-021 | بچه‌ها تقریباً چه سنی دارن؟ (فقط بازه، بدون اسم) | Age-appropriate parenting and school help; minimal data about minors | no | 3 | IND-17 | Skip = generic parenting help |
| ONB-022 | از سالمند یا بیماری در خانواده مراقبت می‌کنی؟ | Offer caregiver pack (reminders, schedules); no diagnoses collected | no | 4 | IND-19;IND-20 | Skip = none; never ask about the person's condition up front |
| ONB-023 | کدوم زبان رو یاد می‌گیری و هدفت چیه؟ | Language pack set-up: language, level, goal (exam, work, migration) | no | 1 | IND-03;IND-05;IND-06;IND-22 | Skip = general conversation practice |
| ONB-026 | روزی تقریباً چقدر وقت برای این کار داری؟ | Realistic plans instead of fantasy schedules | no | 1 | all | Skip = assume 30 minutes and say so |
| ONB-027 | چه ساعتی یادآوری نکنم؟ | Quiet hours; avoids notification fatigue | no | 1 | all | Skip = no night notifications (default 22:00 to 08:00) |
| ONB-031 | این گوشی رو بقیهٔ خانواده هم استفاده می‌کنن؟ | Offer a lock for private areas on shared devices | no | 2 | all | Skip = sensitive packs ask for confirmation before opening |
| ONB-032 | دوست داری وقتی کاری رو برات انجام می‌دم، قبلش ازت تأیید بگیرم؟ | Automation permission level; default is always ask | yes (when the first action arises) | 3 | all | Skip = always ask; nothing runs without approval |
| ONB-033 | برای هزینهٔ ماهانه سقف بذارم؟ | Cost control at the first paid action; no card data in chat | no | 2 | all | Skip = low default cap, user must confirm raising it |
| ONB-034 | اگه عکس یا فایل بفرستی، پیش از تحلیل، اطلاعات شخصی مثل شمارهٔ کارت و ایمیلش رو بپوشونم؟ | Redaction default on; user may see what was masked | no | 3 | all | Skip = masking stays on |
| ONB-035 | می‌خوای پیام‌ها و لینک‌های مشکوک رو برات بررسی کنم؟ | Offer the scam shield when a user pastes or forwards a suspicious message | no | 2 | all | Skip = shield available manually |
| ONB-036 | می‌خوای اطلاعات سلامتی رو برات نگه دارم یا فقط همین گفتگو؟ | Health data is opt-in per item; never asked unprompted | no | 4 | IND-19;IND-20;IND-16;IND-22 | Skip = not stored; safety layer still active |
| ONB-037 | هدفت از ورزش و تغذیه چیه؟ | Gentle goal for the fitness pack; no weight or body data by default | no | 3 | IND-22;IND-07 | Skip = general tips |
| ONB-038 | اینجا چه شهر یا استانی هستی؟ (فقط برای ساعت‌ها، قیمت‌ها و خدمات محلی) | Coarse location for local reference data; never GPS | no | 2 | all | Skip = Tehran time and national data |
| ONB-039 | می‌خوای مناسبت‌های مذهبی و اوقات شرعی رو نشونت بدم؟ | Cultural pack opt-in; off by default; no religious profile is inferred | no | 4 | all | Skip = pack stays off; no inference from questions |
| ONB-040 | محتوات بیشتر برای کجاست و دربارهٔ چیه؟ | Platform and niche for content planning and captions | no | 1 | IND-12;IND-11 | Skip = general writing help |
| ONB-041 | با چه زبان‌هایی کار می‌کنی و سطحت چطوره؟ | Level for code help | no | 1 | IND-09;IND-03 | Skip = infer from code shared |
| ONB-042 | کسب‌وکار داری که بخوای درباره‌اش هم کمک بگیری؟ | Bridge to business tooling without mixing personal and business data | no | 1 | IND-08;IND-12;IND-14 | Skip = none |

## Re-onboarding (circumstances changed)

| ID | Persian copy | Purpose | Req | Priv | Audience | Skip behaviour |
|---|---|---|---|:--:|---|---|
| ONB-046 | هنوز با نقش و هدف‌هایی که قبلاً گفتی جور هستی؟ | Periodic review of roles and goals (every 90 days or on trigger) | no | 1 | all | Skip = ask again in 90 days at most |
| ONB-047 | کدوم رو عوض کنیم؟ | Edit roles, goals, packs and memory in one place | no | 1 | all | Skip = none |
| ONB-048 | به هدفت «{هدف}» رسیدی؟ می‌خوای ببندیمش یا ادامه بدیم؟ | Close, pause or drop goals without guilt; no streak shaming | no | 1 | all | Skip = goal becomes paused after 60 days without notification |
| ONB-049 | چند وقت دیگه سفری یا شرایط خاصی (مثل امتحان) در پیش داری؟ برای اون مدت حالت موقت بذارم؟ | Time-boxed context (travel, exam week); auto-expires | no | 1 | all | Skip = none; temporary context expires on its own |

## 3. Must ask now vs defer

| Question | When | Why |
|---|---|---|
| ONB-001 interests | first visit, skippable | Seeds suggestions; the only question that changes the first screen |
| ONB-002 name, ONB-003 register | first visit, skippable | Persian address (شما / تو) is a core tone choice |
| ONB-004 age gate | first visit, but only blocks sensitive features | Minors must reach the guarded path (CAP-050) |
| ONB-029 memory consent | before the first save | Default is "ask each time", so skipping is safe |
| Everything else | defer | Asked from the user's own actions (contextual) or after value was delivered |

## 4. Minors: guarded path

- ONB-004 "no" leads to ONB-005. Under 13 (IND-25): the flow stops and asks a parent to continue; nothing about the child is collected beyond what the parent enters. Minors' data rules for Iran are NOT FOUND (research-D section 1), so this is a conservative [INFERENCE]; research-E notes Sana-style portals require 18+ for online registration [SECONDARY].
- 13 to 17 (IND-23): safe default mode (CAP-050); skip ONB-017, 019, 022, 036, 039; memory off by default; no personal-finance or health packs; safety layer CAP-059 active.
- Parents asking about their children (ONB-020, ONB-021) store age bands only, no names, no photos.

## 5. Sensitivity summary

privacy_sensitivity (1 to 4, same scale as needs.csv): level 1 = 28 questions, level 2 = 10, level 3 = 9, level 4 = 3. All level-4 questions (ONB-022 caregiving, ONB-036 health storage, ONB-039 religious content) are contextual-only and default to "do not store".

## Open questions

- Is a coarse age gate (ONB-004) legally and commercially enough, or must registration collect more? Needs an Iranian lawyer (research-D, item 4).
- Which register (formal vs friendly) is right for which age group? Needs copy tests with real users.
- Should ONB-012 (roles) be asked at all, or inferred from requests and confirmed? Needs a prototype A/B test.
- Do the 12 opening options match what users want? Option 11 has no pack; validate with 5 to 10 interviews.
- Should religious occasion content (ONB-039) stay off by default for everyone? Founder decision.
- Is "skip on the age gate means cautious path" acceptable for adults who simply decline?

## Sources

- data/needs.csv, feature-packs.csv, capabilities.csv, attributes.csv, segments.csv (registry).
- research-D-legal-trust.md sections 1, 3, 4 (E-Commerce Law Arts.58-60, trust, safety-sensitive domains).
- research-E-needs-evidence.md (what people ask AI, Sana portal failures); research-A-demographics.md AI-usage-by-age table.
