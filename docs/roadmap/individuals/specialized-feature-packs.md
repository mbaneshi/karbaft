# Specialized feature packs (بسته‌های تخصصی)

A **pack** is a bundle of needs, capabilities, data structures and tuned prompts that a person activates by role, interest or goal (36 packs in [`data/feature-packs.csv`](data/feature-packs.csv); membership in `pack-needs.csv` and `pack-capabilities.csv`). Packs share capabilities: a reminder engine (CAP-026) serves students, employees, parents, patients and freelancers without being rebuilt per pack. All packs are **hypotheses/proposals**; none is implemented.

## Summary

| Pack | Persian | English | Wave | Needs | Top priority | Max safety | Caps | Missing in Karbaft* |
|---|---|---|---|---|---|---|---|---|
| PACK-01 | درس و مدرسه | School | W2 | 5 | P1 | 3 | 15 | 6 |
| PACK-02 | کنکور | Konkur | W2 | 4 | P0 | 3 | 12 | 5 |
| PACK-03 | دانشگاه | University | W2 | 8 | P1 | 2 | 17 | 9 |
| PACK-04 | پژوهش و پایان‌نامه | Research and thesis | W3 | 2 | P2 | 2 | 10 | 7 |
| PACK-05 | یادگیری زبان | Language learning | W2 | 7 | P0 | 3 | 17 | 8 |
| PACK-06 | شغل و رزومه | Career and job search | W2 | 8 | P0 | 3 | 19 | 9 |
| PACK-07 | بهره‌وری اداری | Office productivity | W2 | 8 | P0 | 3 | 18 | 8 |
| PACK-08 | مدیریت و رهبری | Management | W3 | 1 | P0 | 1 | 7 | 4 |
| PACK-09 | برنامه‌نویسی | Programming | W3 | 1 | P2 | 1 | 4 | 1 |
| PACK-10 | مهندسی و نقشه‌برداری | Engineering and surveying | W4 | 4 | P2 | 4 | 13 | 5 |
| PACK-11 | طراحی | Design | W4 | 1 | P2 | 2 | 4 | 3 |
| PACK-12 | تولید محتوا و شبکه‌های اجتماعی | Content creation and social media | W3 | 9 | P1 | 2 | 23 | 10 |
| PACK-13 | فریلنسینگ | Freelancing | W3 | 8 | P1 | 4 | 18 | 9 |
| PACK-14 | مالی شخصی | Personal finance | W2 | 26 | P0 | 4 | 34 | 20 |
| PACK-15 | سرمایه‌گذاری و بازار | Investment research | W4 | 3 | P1 | 4 | 12 | 7 |
| PACK-16 | خانه و خانواده | Household and family | W2 | 24 | P0 | 3 | 28 | 17 |
| PACK-17 | فرزندپروری | Parenting | W3 | 5 | P1 | 4 | 16 | 7 |
| PACK-18 | آشپزی و برنامهٔ غذایی | Cooking and meal planning | W2 | 4 | P1 | 3 | 11 | 6 |
| PACK-19 | خرید و مقایسه | Shopping and comparison | W3 | 9 | P0 | 3 | 23 | 12 |
| PACK-20 | ورزش و تغذیه | Fitness and nutrition | W3 | 5 | P1 | 4 | 14 | 9 |
| PACK-21 | سوابق سلامت | Health organisation | W4 | 12 | P0 | 4 | 28 | 17 |
| PACK-22 | سفر | Travel | W3 | 6 | P1 | 3 | 17 | 10 |
| PACK-23 | مهاجرت و تحصیل خارج | Migration and study abroad | W3 | 7 | P1 | 3 | 16 | 7 |
| PACK-24 | اسناد حقوقی و قرارداد | Legal documents | W3 | 16 | P1 | 4 | 20 | 12 |
| PACK-25 | امور اداری و دولتی | Government administration | W4 | 13 | P1 | 4 | 30 | 18 |
| PACK-26 | مسکن و املاک | Property and housing | W3 | 10 | P1 | 3 | 15 | 9 |
| PACK-27 | رشد فردی | Personal development | W3 | 17 | P0 | 4 | 27 | 11 |
| PACK-28 | دفتر خاطرات | Journaling | W3 | 6 | P0 | 4 | 13 | 8 |
| PACK-29 | مطالعه و کتاب | Reading | W4 | 3 | P2 | 1 | 10 | 4 |
| PACK-30 | سرگرمی | Entertainment | W4 | 4 | P0 | 3 | 13 | 9 |
| PACK-31 | کسب‌وکار کوچک (پل به کاربرپات بیزنس) | Small business bridge | W5 | 8 | P1 | 3 | 20 | 12 |
| PACK-32 | ساخت اپ شخصی | Personal application builder | W6 | 4 | P2 | 3 | 14 | 7 |
| PACK-33 | معنوی و فرهنگی | Cultural and spiritual | W2 | 14 | P0 | 4 | 21 | 11 |
| PACK-34 | ایمنی دیجیتال و کلاه‌برداری | Digital safety and scam shield | W3 | 17 | P0 | 4 | 28 | 12 |
| PACK-35 | مراقبت از سالمند | Elder and patient care | W4 | 11 | P1 | 4 | 24 | 13 |
| PACK-36 | کیت تاب‌آوری و آفلاین | Resilience and offline kit | W1 | 18 | P0 | 4 | 33 | 19 |

\* capabilities whose Karbaft status is `absent` or `proposed`.

## PACK-01 — School (درس و مدرسه)

- **Target segments:** IND-01, IND-23, IND-17  ·  **Domains:** DOM-04  ·  **Proposed wave:** W2
- **Supported needs (5):** NEED-103 Coordinating with school and supporting my child's homework [P1]; NEED-013 Understand a school lesson or homework step by step, with ex [P1]; NEED-014 Konkur preparation: a realistic study plan, tracking weak to [P1]; NEED-203 Plan study or work time around fixed constraints (exam dates [P2]; NEED-019 Teacher workload: lesson plans, exam questions, grading help [P2]
- **Shared capabilities (15):** CAP-001, CAP-007, CAP-009, CAP-010, CAP-014, CAP-016, CAP-021, CAP-026, CAP-027, CAP-028, CAP-031, CAP-036, CAP-050, CAP-052 …
- **Missing in Karbaft today:** CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-021 File generation (absent), CAP-028 Goals and habits (proposed), CAP-050 Teen-safe mode and parental  (absent), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-001, CAP-016, CAP-026, CAP-050
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale bot (official_api yes) for nudges, Shad/Madreseh (official_api unverified, Shad/Madreseh have no known open API (C: unverified, Shad/Madreseh unverified, assume no), assume none), calendar internal, none (Sanjesh/Qalamchi/Gaj have no known open API: unverified
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «پسرم کلاس پنجمه، کسر رو چطوری بهش یاد بدم که حفظ نکنه؟»
  - «مساله شیمی صفحه ۴۲ رو قدم‌به‌قدم توضیح بده، فقط جواب نخوام»
  - «۱۰ ماه تا کنکور مونده، رشته تجربی، روزی ۸ ساعت وقت دارم، برنامه بده»

## PACK-02 — Konkur (کنکور)

- **Target segments:** IND-02, IND-23  ·  **Domains:** DOM-04, DOM-18  ·  **Proposed wave:** W2
- **Supported needs (4):** NEED-200 Do not forget what I must do (reminders and tasks) [P0]; NEED-014 Konkur preparation: a realistic study plan, tracking weak to [P1]; NEED-015 Practise with exam-style questions and learn from errors (qu [P2]; NEED-203 Plan study or work time around fixed constraints (exam dates [P2]
- **Shared capabilities (12):** CAP-004, CAP-007, CAP-014, CAP-016, CAP-017, CAP-026, CAP-027, CAP-028, CAP-031, CAP-036, CAP-052, CAP-059
- **Missing in Karbaft today:** CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-028 Goals and habits (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-016, CAP-017, CAP-026, CAP-028, CAP-031
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale bot (official_api yes) for nudges, E/C read), Eitaa unverified, INT-bale-bot (official_api yes, INT-kavenegar-sms (official_api yes), assume no), calendar internal, none (Sanjesh/Qalamchi/Gaj have no known open API: unverified
- **Safety/privacy:** max safety 3/4, max privacy 3/4
- **Sample Persian requests:**
  - «فردا ساعت ۵ عصر یادم بنداز وقت دکتر دارم»
  - «۱۰ ماه تا کنکور مونده، رشته تجربی، روزی ۸ ساعت وقت دارم، برنامه بده»
  - «از جزوه‌ام ۲۰ تا سوال چهارگزینه‌ای بساز»

## PACK-03 — University (دانشگاه)

- **Target segments:** IND-03, IND-04  ·  **Domains:** DOM-04, DOM-05  ·  **Proposed wave:** W2
- **Supported needs (8):** NEED-215 Capture notes and ideas and find them later [P1]; NEED-016 University coursework: summarise lectures and slides, organi [P1]; NEED-021 Capture meetings and calls: transcript, minutes, decisions a [P2]; NEED-017 Academic research and writing: finding sources, structuring  [P2]; NEED-019 Teacher workload: lesson plans, exam questions, grading help [P2]; NEED-203 Plan study or work time around fixed constraints (exam dates [P2]; NEED-015 Practise with exam-style questions and learn from errors (qu [P2]; NEED-216 Save and organise links, articles and files that arrive in m [P2]
- **Shared capabilities (17):** CAP-006, CAP-007, CAP-009, CAP-010, CAP-011, CAP-016, CAP-019, CAP-021, CAP-025, CAP-026, CAP-027, CAP-028, CAP-030, CAP-031 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-011 Voice input (STT) (absent), CAP-016 Document understanding (absent), CAP-019 Audio transcription (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-030 Bookmarks and library (absent)
- **Declared dependencies:** CAP-016, CAP-031, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): INT-bale-bot (yes), Iranian scholarly databases unverified, STT provider via AvalAI (unverified accuracy), Shad/Madreseh unverified, assume no), calendar internal, no vendor API needed otherwise, no vendor APIs for Instagram content (unverified)
- **Safety/privacy:** max safety 2/4, max privacy 4/4
- **Sample Persian requests:**
  - «یادداشت کن: فردا از ماست‌فروشی خرید کنم»
  - «این اسلایدهای ۶۰ صفحه‌ای درس شبکه رو خلاصه کن و بگو چی ممکنه تو امتحان بیاد»
  - «ضبط جلسه رو متن کن و بگو کی چی قول داد»

## PACK-04 — Research and thesis (پژوهش و پایان‌نامه)

- **Target segments:** IND-04  ·  **Domains:** DOM-03, DOM-04  ·  **Proposed wave:** W3
- **Supported needs (2):** NEED-240 Move a personal long-running project forward (thesis, book,  [P2]; NEED-017 Academic research and writing: finding sources, structuring  [P2]
- **Shared capabilities (10):** CAP-001, CAP-006, CAP-009, CAP-016, CAP-021, CAP-025, CAP-028, CAP-029, CAP-030, CAP-031
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-016 Document understanding (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed), CAP-030 Bookmarks and library (absent)
- **Declared dependencies:** CAP-006, CAP-016, CAP-031, CAP-021
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Iranian scholarly databases unverified, scholar APIs (Crossref/OpenAlex unverified here)
- **Safety/privacy:** max safety 2/4, max privacy 4/4
- **Sample Persian requests:**
  - «می‌خوام کتاب بنویسم؛ برنامه هفتگی بده»
  - «ساختار پیشنهادی برای فصل دوم پایان‌نامه‌م با موضوع بتن خودتراکم بده»

## PACK-05 — Language learning (یادگیری زبان)

- **Target segments:** IND-03, IND-05, IND-06, IND-22  ·  **Domains:** DOM-04  ·  **Proposed wave:** W2
- **Supported needs (7):** NEED-003 Be understood and answered in my own register: colloquial Pe [P0]; NEED-032 Manage a migration or study-abroad pipeline: programs, docum [P1]; NEED-009 Translate and communicate across languages (English, Arabic, [P1]; NEED-018 Learn and practise a foreign language: conversation partner, [P1]; NEED-139 Transcripts, subtitles and text from voice and video content [P2]; NEED-029 Practise job and admission interviews, including voice mock  [P2]; NEED-015 Practise with exam-style questions and learn from errors (qu [P2]
- **Shared capabilities (17):** CAP-004, CAP-007, CAP-008, CAP-009, CAP-010, CAP-011, CAP-012, CAP-016, CAP-019, CAP-021, CAP-022, CAP-023, CAP-026, CAP-028 …
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-016 Document understanding (absent), CAP-019 Audio transcription (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-028 Goals and habits (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-011, CAP-012, CAP-028, CAP-023
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): STT provider (AvalAI STT proposed #359, embassy/portals not API-integrable (assume no), none (internal), test-registration portals unverified, unverified accuracy)
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «این پیامو بنویس مثل آدم عادی، نه مثل کتاب»
  - «برای اپلای ارشد در آلمان لیست مدارک و مهلت‌ها رو بساز»
  - «این ایمیل از استاد دانشگاه آلمانه، ترجمه کن و پیشنهاد جواب بده»

## PACK-06 — Career and job search (شغل و رزومه)

- **Target segments:** IND-06, IND-05, IND-07  ·  **Domains:** DOM-06  ·  **Proposed wave:** W2
- **Supported needs (8):** NEED-005 Write the right message in the right tone: formal letters, r [P0]; NEED-027 Build and tailor a CV and cover letter (Persian and English) [P1]; NEED-031 Plan a career path and learn the next skill: skill gaps, cur [P2]; NEED-213 Keep education and work credentials ready for applications [P2]; NEED-028 Search for suitable jobs and track applications, follow-ups  [P2]; NEED-030 Understand my employment contract, labour-law rights, benefi [P2]; NEED-029 Practise job and admission interviews, including voice mock  [P2]; NEED-208 Know what to learn next for my skills and career [P3]
- **Shared capabilities (19):** CAP-001, CAP-004, CAP-006, CAP-007, CAP-008, CAP-009, CAP-010, CAP-011, CAP-012, CAP-016, CAP-021, CAP-022, CAP-023, CAP-026 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-016 Document understanding (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-028 Goals and habits (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-021, CAP-009, CAP-016
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Divar Kenar partial (docs archived 2026-11-09), Eitaa unverified), INT-maktabkhooneh unverified/no API found, Iranian course platforms API unverified, Jobvision/Jobinja API unverified, Tamin APIs listed in community index unverified/provider-facing, bale-bot/eitaa share links (Bale official_api yes, jobvision/jobinja/divar-kenar: official_api unverified
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «یه نامه اداری برای مرخصی استحقاقی ۵ روزه بنویس برای مدیرم»
  - «رزومه‌م رو برای این آگهی کارشناس بازاریابی تنظیم کن»
  - «برای تغییر مسیر از حسابداری به تحلیل داده، ۶ ماه برنامه یادگیری بده»

## PACK-07 — Office productivity (بهره‌وری اداری)

- **Target segments:** IND-07, IND-08  ·  **Domains:** DOM-05  ·  **Proposed wave:** W2
- **Supported needs (8):** NEED-022 Turn chaotic inputs (messages, voice notes, emails, promises [P0]; NEED-005 Write the right message in the right tone: formal letters, r [P0]; NEED-020 Draft, edit and format work documents: reports, proposals, m [P0]; NEED-127 Drafting official letters and formal requests [P1]; NEED-012 Understand a complicated document in plain words: contracts, [P1]; NEED-021 Capture meetings and calls: transcript, minutes, decisions a [P2]; NEED-006 Cope with message overload: summarise long chats, groups and [P2]; NEED-023 Spreadsheet help: formulas, cleaning messy data, summarising [P2]
- **Shared capabilities (18):** CAP-004, CAP-007, CAP-009, CAP-010, CAP-011, CAP-016, CAP-017, CAP-018, CAP-019, CAP-021, CAP-022, CAP-025, CAP-026, CAP-027 …
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-019 Audio transcription (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-009, CAP-010, CAP-016, CAP-021
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Eitaa unverified), Google/Outlook calendar unverified for Iran, OCR provider (#359 lists candidates, STT provider via AvalAI (unverified accuracy), accuracy unmeasured), bale-bot (official_api yes, bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders, bale-bot/eitaa share links (Bale official_api yes
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «هر چی کار دارم رو با اولویت بنویس: تحویل پروژه شنبه، قسط، دندون‌پزشکی»
  - «یه نامه اداری برای مرخصی استحقاقی ۵ روزه بنویس برای مدیرم»
  - «از این یادداشت‌های پراکنده یه گزارش ماهانه رسمی بساز»

## PACK-08 — Management (مدیریت و رهبری)

- **Target segments:** IND-08  ·  **Domains:** DOM-05, DOM-27  ·  **Proposed wave:** W3
- **Supported needs (1):** NEED-020 Draft, edit and format work documents: reports, proposals, m [P0]
- **Shared capabilities (7):** CAP-009, CAP-010, CAP-016, CAP-021, CAP-026, CAP-028, CAP-029
- **Missing in Karbaft today:** CAP-016 Document understanding (absent), CAP-021 File generation (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed)
- **Declared dependencies:** CAP-026, CAP-028, CAP-029
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): none required
- **Safety/privacy:** max safety 1/4, max privacy 3/4
- **Sample Persian requests:**
  - «از این یادداشت‌های پراکنده یه گزارش ماهانه رسمی بساز»

## PACK-09 — Programming (برنامه‌نویسی)

- **Target segments:** IND-09, IND-03  ·  **Domains:** DOM-05, DOM-30  ·  **Proposed wave:** W3
- **Supported needs (1):** NEED-024 Technical work help: code writing and debugging, engineering [P2]
- **Shared capabilities (4):** CAP-001, CAP-005, CAP-007, CAP-021
- **Missing in Karbaft today:** CAP-021 File generation (absent)
- **Declared dependencies:** CAP-001, CAP-005, CAP-007
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): GitHub API unverified for Iranian access
- **Safety/privacy:** max safety 1/4, max privacy 3/4
- **Sample Persian requests:**
  - «این خطای Rust رو توضیح بده و درستش کن»

## PACK-10 — Engineering and surveying (مهندسی و نقشه‌برداری)

- **Target segments:** IND-09, IND-10  ·  **Domains:** DOM-05  ·  **Proposed wave:** W4
- **Supported needs (4):** NEED-023 Spreadsheet help: formulas, cleaning messy data, summarising [P2]; NEED-024 Technical work help: code writing and debugging, engineering [P2]; NEED-025 Licensed professionals: client/patient notes, drafts, resear [later]; NEED-026 Field workers: voice-based quoting, job records, customer sc [later]
- **Shared capabilities (13):** CAP-001, CAP-005, CAP-007, CAP-009, CAP-011, CAP-016, CAP-018, CAP-021, CAP-026, CAP-041, CAP-049, CAP-052, CAP-059
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-016 Document understanding (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-018, CAP-016
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): GitHub API unverified for Iranian access, SMS (Kavenegar yes), bale-bot, official_api read), practice-management systems unverified, zibal payment (in use
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «فرمولی بده که جمع فروش هر ماه جلالی رو از این ستون تاریخ در بیاره»
  - «این خطای Rust رو توضیح بده و درستش کن»
  - «از یادداشت‌های ویزیت یه خلاصه رسمی برای پرونده بنویس»

## PACK-11 — Design (طراحی)

- **Target segments:** IND-12, IND-09  ·  **Domains:** DOM-16  ·  **Proposed wave:** W4
- **Supported needs (1):** NEED-136 Editing and creating images and designs (posters, invitation [P2]
- **Shared capabilities (4):** CAP-014, CAP-015, CAP-021, CAP-032
- **Missing in Karbaft today:** CAP-014 Image understanding (absent), CAP-015 Image generation (absent), CAP-021 File generation (absent)
- **Declared dependencies:** CAP-014, CAP-015
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Image model via AvalAI (availability tier-dependent, unverified)
- **Safety/privacy:** max safety 2/4, max privacy 3/4
- **Sample Persian requests:**
  - «یه کارت دعوت عروسی با طرح گل و نوشته فارسی طراحی کن»

## PACK-12 — Content creation and social media (تولید محتوا و شبکه‌های اجتماعی)

- **Target segments:** IND-12, IND-11  ·  **Domains:** DOM-16, DOM-27  ·  **Proposed wave:** W3
- **Supported needs (9):** NEED-300 Find clients and write winning proposals / bids [P1]; NEED-322 Customise assistant behaviour: tone, templates, shortcuts, p [P1]; NEED-304 Sell products or services via social channels (listings, cap [P1]; NEED-135 Writing Persian social posts, captions and hashtags [P1]; NEED-137 Creative writing: poems, greetings, toasts, speeches and sto [P2]; NEED-139 Transcripts, subtitles and text from voice and video content [P2]; NEED-138 Product listings and catalogue text for small online sellers [P2]; NEED-136 Editing and creating images and designs (posters, invitation [P2] …
- **Shared capabilities (23):** CAP-001, CAP-004, CAP-005, CAP-008, CAP-009, CAP-010, CAP-011, CAP-014, CAP-015, CAP-019, CAP-021, CAP-022, CAP-023, CAP-025 …
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-014 Image understanding (absent), CAP-015 Image generation (absent), CAP-019 Audio transcription (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-029 Projects (proposed)
- **Declared dependencies:** CAP-009, CAP-015, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale bot (yes), Bale bot API: yes (read), Basalam API (docs community-listed, Eitaa (unverified), Image model via AvalAI (availability tier-dependent, Instagram Graph: unverified, Instagram only via relay (blocked inside Iran), Ponisha/Karlancer APIs unverified
- **Safety/privacy:** max safety 2/4, max privacy 3/4
- **Sample Persian requests:**
  - «یه پیشنهاد حرفه‌ای برای این پروژهٔ طراحی سایت در پونیشا بنویس، بودجه‌شون ۳۰ میلیون تومنه»
  - «همیشه با من صمیمی و محترمانه حرف بزن، ولی کوتاه جواب بده»
  - «برای این مانتوی کتان یه کپشن جذاب اینستاگرام بنویس، قیمت ۸۹۰ هزار تومان»

## PACK-13 — Freelancing (فریلنسینگ)

- **Target segments:** IND-11  ·  **Domains:** DOM-27, DOM-07  ·  **Proposed wave:** W3
- **Supported needs (8):** NEED-300 Find clients and write winning proposals / bids [P1]; NEED-302 Issue invoices and keep tax/e-invoice obligations in order [P1]; NEED-301 Receive foreign-client payments despite sanctions friction [P2]; NEED-303 Price my work and renew rates under high inflation [P2]; NEED-307 Remember and prepare personal tax and licence deadlines [P2]; NEED-126 Personal tax declaration, deadlines and rental tax [P2]; NEED-305 Discover and evaluate a realistic side-income option [P2]; NEED-040 Receive and manage foreign-currency or foreign-client income [later]
- **Shared capabilities (18):** CAP-001, CAP-006, CAP-007, CAP-008, CAP-009, CAP-010, CAP-018, CAP-021, CAP-023, CAP-026, CAP-027, CAP-028, CAP-032, CAP-041 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-028 Goals and habits (proposed), CAP-053 Obligation and deadline ledg (proposed), CAP-056 Deterministic calculators an (proposed), CAP-057 Price and rate feed with ale (proposed)
- **Declared dependencies:** CAP-021, CAP-026, CAP-041
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Moodian: yes in practice, Nobitex API exists per C but exchange risk not assessed), Ponisha/Karlancer APIs unverified, TGJU/NetArz/BrsAPI rates unverified, Tax portal / Moodian (certificate-based, exchange APIs (Nobitex yes read) carry regulatory risk, my.tax.gov.ir: no API, my.tax.gov.ir: no API (unverified)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «یه پیشنهاد حرفه‌ای برای این پروژهٔ طراحی سایت در پونیشا بنویس، بودجه‌شون ۳۰ میلیون تومنه»
  - «یه فاکتور رسمی برای این کار بساز، شمارهٔ فاکتور رو از ۱۰۲ شروع کن»
  - «مشتری آلمانی‌ام می‌خواد پول بده، چه راه‌هایی برای دریافتش دارم و ریسک هر کدوم چیه؟»

## PACK-14 — Personal finance (مالی شخصی)

- **Target segments:** IND-07, IND-16, IND-21, IND-03  ·  **Domains:** DOM-07  ·  **Proposed wave:** W2
- **Supported needs (26):** NEED-334 Transparent costs and spending caps in toman [P0]; NEED-323 Quick exact conversions: Jalali/Gregorian/Hijri dates, units [P0]; NEED-111 Tracking utility bills and recurring household payments [P1]; NEED-113 Price comparison and 'buy now or wait' under inflation [P1]; NEED-033 Make the monthly budget work under high inflation: plan, tra [P1]; NEED-117 Instalment (BNPL) purchases: affordable or a debt trap? [P1]; NEED-036 Track gold, currency and coin prices and get alerts at chose [P1]; NEED-325 Validate and format IDs and amounts: national ID, IBAN/Sheba [P1] …
- **Shared capabilities (34):** CAP-001, CAP-004, CAP-005, CAP-006, CAP-007, CAP-010, CAP-014, CAP-016, CAP-017, CAP-018, CAP-021, CAP-023, CAP-025, CAP-026 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent)
- **Declared dependencies:** CAP-017, CAP-018, CAP-026, CAP-049
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): BNPL apps (official_api unverified, Bale invoices only for Karbaft's own payments, Bank/Tamin portals (official_api unverified or provider-facing), Digikala (unverified), Digikala/Torob have no verified consumer API (C: unverified), Emalls (unverified): user pastes links, Moodian certificate-based (not read), Moodian: yes in practice
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «این مکالمه چقدر خرجم کرد؟»
  - «۲ میلیارد و ۳۰۰ میلیون ریال چند تومانه؟»
  - «قبض برق این ماه ۸۷۰ هزار تومن اومده، عادیه؟ مهلتش کیه؟»

## PACK-15 — Investment research (سرمایه‌گذاری و بازار)

- **Target segments:** IND-21  ·  **Domains:** DOM-07  ·  **Proposed wave:** W4
- **Supported needs (3):** NEED-036 Track gold, currency and coin prices and get alerts at chose [P1]; NEED-317 Watch things for me and alert on change (price, ad, slot, re [P3]; NEED-038 Understand investing basics and market claims safely; avoid  [later]
- **Shared capabilities (12):** CAP-001, CAP-006, CAP-007, CAP-018, CAP-026, CAP-033, CAP-035, CAP-036, CAP-052, CAP-057, CAP-058, CAP-059
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-018 Spreadsheet analysis (absent), CAP-033 Personalised daily briefing (absent), CAP-035 Background research (proposed), CAP-057 Price and rate feed with ale (proposed), CAP-058 Scam and phishing pattern ch (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-006, CAP-018
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): RSS unverified, Sajam unverified, TGJU/NetArz unverified, TSETMC/bourse official unverified, cache + multiple sources, mostly NO official API (C), nobitex (official_api yes read), tgju/bonbast/netarz/brsapi: official_api unverified (scrape fragility)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «وقتی دلار آزاد رسید به ۱۰۰ هزار تومن بهم خبر بده»
  - «وقتی نتایج کنکور اعلام شد خبرم کن»
  - «صندوق درآمد ثابت یعنی چی و ریسکش چقدره؟»

## PACK-16 — Household and family (خانه و خانواده)

- **Target segments:** IND-16, IND-17  ·  **Domains:** DOM-10, DOM-11  ·  **Proposed wave:** W2
- **Supported needs (24):** NEED-315 Automate recurring daily/weekly routines [P0]; NEED-200 Do not forget what I must do (reminders and tasks) [P0]; NEED-323 Quick exact conversions: Jalali/Gregorian/Hijri dates, units [P0]; NEED-309 Jalali calendar with official holidays and religious/nationa [P0]; NEED-111 Tracking utility bills and recurring household payments [P1]; NEED-103 Coordinating with school and supporting my child's homework [P1]; NEED-007 Remember people, dates and obligations: birthdays, favours o [P1]; NEED-201 One view of my day and week with Jalali calendar and Iranian [P1] …
- **Shared capabilities (28):** CAP-001, CAP-004, CAP-006, CAP-007, CAP-009, CAP-010, CAP-014, CAP-016, CAP-017, CAP-018, CAP-023, CAP-025, CAP-026, CAP-027 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-029 Projects (proposed)
- **Declared dependencies:** CAP-026, CAP-025, CAP-027
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale (yes), Bale bot (yes), Bale invoices only for Karbaft's own payments, Bale/SMS delivery optional, Digikala/Torob have no verified consumer API (C: unverified), Divar Kenar (official_api partial, Divar services/Digikala: no API verified, E/C read)
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «هر صبح ساعت ۷ خلاصهٔ کارهای امروزم رو برام بفرست»
  - «فردا ساعت ۵ عصر یادم بنداز وقت دکتر دارم»
  - «۲ میلیارد و ۳۰۰ میلیون ریال چند تومانه؟»

## PACK-17 — Parenting (فرزندپروری)

- **Target segments:** IND-17  ·  **Domains:** DOM-10, DOM-04  ·  **Proposed wave:** W3
- **Supported needs (5):** NEED-103 Coordinating with school and supporting my child's homework [P1]; NEED-013 Understand a school lesson or homework step by step, with ex [P1]; NEED-230 Get help when harassed or blackmailed online [P2]; NEED-107 Keeping my children safe online and managing screen time [P2]; NEED-104 Child health record: vaccines, doctor visits and growth [P2]
- **Shared capabilities (16):** CAP-001, CAP-007, CAP-010, CAP-014, CAP-016, CAP-017, CAP-025, CAP-026, CAP-027, CAP-032, CAP-038, CAP-044, CAP-049, CAP-050 …
- **Missing in Karbaft today:** CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-025 Notes (absent), CAP-044 Privacy and memory managemen (proposed), CAP-050 Teen-safe mode and parental  (absent), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-050, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale bot for alerts (yes), OS-level controls (outside Karbaft), Paziresh24 (community-listed API, Shad/Madreseh (official_api unverified, Shad/Madreseh have no known open API (C: unverified, assume no), assume none), none else
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «پسرم کلاس پنجمه، کسر رو چطوری بهش یاد بدم که حفظ نکنه؟»
  - «مساله شیمی صفحه ۴۲ رو قدم‌به‌قدم توضیح بده، فقط جواب نخوام»
  - «یه نفر عکس‌های من رو تهدید کرده منتشر کنه، چی کار کنم؟»

## PACK-18 — Cooking and meal planning (آشپزی و برنامهٔ غذایی)

- **Target segments:** IND-16, IND-22  ·  **Domains:** DOM-11, DOM-09  ·  **Proposed wave:** W2
- **Supported needs (4):** NEED-110 Meal planning from what I have, plus a shared grocery list [P1]; NEED-109 Planning hosting, family occasions and seasonal household cy [P2]; NEED-101 Healthy eating and weight management on a tight budget with  [P2]; NEED-313 Plan seasonal rituals and gatherings (Nowruz, Yalda, Ramadan [P2]
- **Shared capabilities (11):** CAP-001, CAP-009, CAP-014, CAP-018, CAP-023, CAP-025, CAP-026, CAP-027, CAP-036, CAP-059, CAP-060
- **Missing in Karbaft today:** CAP-014 Image understanding (absent), CAP-018 Spreadsheet analysis (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-059 Safety layer: red flags, cri (proposed), CAP-060 Iranian reference datasets (proposed)
- **Declared dependencies:** CAP-014, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Snappfood/Digikala (official_api unverified, Snappfood/Digikala deep links unverified, none required, optional price feed (unverified), use deep links)
- **Safety/privacy:** max safety 3/4, max privacy 3/4
- **Sample Persian requests:**
  - «تو یخچال مرغ، سیب‌زمینی، پیاز و رب دارم؛ شام چی بپزم؟»
  - «شب یلدا ۱۵ نفر مهمون داریم، لیست خرید و برنامه پذیرایی بده با بودجه ۳ میلیون»
  - «با ماهی ۵۰۰ هزار تومن برای گوشت و مرغ، یه برنامه غذایی هفتگی که پروتئین کافی داشته باشه بده»

## PACK-19 — Shopping and comparison (خرید و مقایسه)

- **Target segments:** IND-16, IND-07  ·  **Domains:** DOM-12  ·  **Proposed wave:** W3
- **Supported needs (9):** NEED-010 Get a trustworthy, current, sourced answer to an everyday qu [P0]; NEED-326 Quick everyday facts with a stated source and date [P1]; NEED-113 Price comparison and 'buy now or wait' under inflation [P1]; NEED-117 Instalment (BNPL) purchases: affordable or a debt trap? [P1]; NEED-035 Decide on a major purchase under volatile prices: buy now or [P2]; NEED-114 Choosing a product: specs, reviews and a recommendation with [P2]; NEED-116 Tracking warranties, receipts and return windows [P2]; NEED-115 Buying and selling second-hand safely (Divar-style marketpla [P2] …
- **Shared capabilities (23):** CAP-001, CAP-002, CAP-005, CAP-006, CAP-007, CAP-009, CAP-010, CAP-014, CAP-016, CAP-017, CAP-018, CAP-026, CAP-030, CAP-031 …
- **Missing in Karbaft today:** CAP-002 Streaming responses (absent), CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-030 Bookmarks and library (absent), CAP-035 Background research (proposed)
- **Declared dependencies:** CAP-006
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): BNPL apps (official_api unverified, CAP-006 absent), Digikala (unverified), Divar Kenar (partial, Emalls (unverified): user pastes links, Iranian provider or metered extra (FD-21), RSS unverified, TGJU/NetArz unverified
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «بهترین راه برای تمدید گواهینامه چیه و چقدر هزینه داره؟»
  - «کی رئیس‌جمهور شد و از چه تاریخی؟ با منبع بگو»
  - «الان بخرم لپ‌تاپ یا صبر کنم؟ دلار هر هفته بالا میره»

## PACK-20 — Fitness and nutrition (ورزش و تغذیه)

- **Target segments:** IND-22, IND-07  ·  **Domains:** DOM-09  ·  **Proposed wave:** W3
- **Supported needs (5):** NEED-321 Personal trackers shaped to me (expenses, habits, study, hea [P1]; NEED-100 A realistic weekly workout plan I can stick to [P2]; NEED-101 Healthy eating and weight management on a tight budget with  [P2]; NEED-102 Checking diet, supplement and fitness claims before I try th [P3]; NEED-205 Build and keep habits (sleep, exercise, reading, study) [P3]
- **Shared capabilities (14):** CAP-001, CAP-006, CAP-010, CAP-014, CAP-018, CAP-023, CAP-025, CAP-026, CAP-028, CAP-029, CAP-036, CAP-052, CAP-059, CAP-060
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-018 Spreadsheet analysis (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-028, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): INT-bale-bot (official_api yes), SMS import (own, TTAC/IFDA drug DB (official_api unverified), banks: no API, none required, optional price feed (unverified), with consent)
- **Safety/privacy:** max safety 4/4, max privacy 3/4
- **Sample Persian requests:**
  - «هزینه‌های روزانه‌ام رو ثبت کن و آخر هفته بگو کجا زیاد خرج کردم»
  - «یه برنامه ورزشی سه‌روز در هفته برام بچین، فقط با دمبل و بدون باشگاه»
  - «با ماهی ۵۰۰ هزار تومن برای گوشت و مرغ، یه برنامه غذایی هفتگی که پروتئین کافی داشته باشه بده»

## PACK-21 — Health organisation (سوابق سلامت)

- **Target segments:** IND-19, IND-20, IND-16  ·  **Domains:** DOM-08, DOM-20  ·  **Proposed wave:** W4
- **Supported needs (12):** NEED-337 Honest uncertainty: hallucination warnings, sources, and "I  [P0]; NEED-209 Find any personal document fast [P1]; NEED-212 Understand an official, legal or medical document in plain l [P1]; NEED-328 Offline emergency kit: contacts, documents, medication, note [P1]; NEED-105 Managing an elderly parent's medicines and appointments [P1]; NEED-044 Take medication on time: reminders, refill tracking, caregiv [P1]; NEED-041 Understand a symptom or health worry and decide when and whi [P1]; NEED-319 Bulk processing: sort files, extract data from receipts, mes [P2] …
- **Shared capabilities (28):** CAP-001, CAP-006, CAP-007, CAP-009, CAP-010, CAP-012, CAP-014, CAP-016, CAP-017, CAP-018, CAP-021, CAP-023, CAP-025, CAP-026 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-012 Voice output (TTS) (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed)
- **Declared dependencies:** CAP-016, CAP-026, CAP-049
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): #211, 115 phone link, Bale bot (yes) / SMS Kavenegar (yes) for delivery, Karbaft clinic booking (internal module, Neshan offline unverified, Paziresh24 (community-listed API, SMS Kavenegar (yes), bale-bot (yes)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «این جواب رو از کجا آوردی؟ منبعش رو بده»
  - «کپی کارت ملی و شناسنامه‌ام رو پیدا کن»
  - «این اظهارنامه دادگاه یعنی چی؟ تا کی باید جواب بدم؟»

## PACK-22 — Travel (سفر)

- **Target segments:** IND-22, IND-07  ·  **Domains:** DOM-13  ·  **Proposed wave:** W3
- **Supported needs (6):** NEED-120 Vehicle paperwork reminders: insurance, inspection, tax, fin [P1]; NEED-118 Planning my daily route and commute [P2]; NEED-119 Planning domestic trips: itinerary, lodging, budget [P2]; NEED-142 Planning outings, events and weekends within budget [P3]; NEED-121 Car maintenance schedule and fault understanding [P3]; NEED-122 Changing/cancelling tickets, refunds and travel documents [P3]
- **Shared capabilities (17):** CAP-001, CAP-006, CAP-008, CAP-009, CAP-016, CAP-017, CAP-025, CAP-026, CAP-029, CAP-032, CAP-034, CAP-036, CAP-047, CAP-049 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-025 Notes (absent), CAP-029 Projects (proposed), CAP-034 Context-aware suggestions (absent), CAP-047 Permission management (proposed), CAP-051 Offline and low-bandwidth op (absent)
- **Declared dependencies:** CAP-006, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Alibaba events (unverified), Alibaba/Flightio/Iran Air/Raja (official_api unverified), Alibaba/Flightio/Safarmarket (official_api unverified, Neshan API (official_api yes, Neshan places (official_api yes, Police+10, Snapp/Tapsi deep links (no official API found), assume partner-only
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «بیمه شخص ثالث ماشینم ۱۵ آبان تموم میشه، یک هفته قبلش یادم بنداز»
  - «فردا ساعت ۸ باید برم ونک از ستارخان، چه ساعتی راه بیفتم؟»
  - «سفر ۴ روزه نوروزی با دو بچه به شیراز، بودجه ۲۰ میلیون، برنامه بده»

## PACK-23 — Migration and study abroad (مهاجرت و تحصیل خارج)

- **Target segments:** IND-05  ·  **Domains:** DOM-06, DOM-14  ·  **Proposed wave:** W3
- **Supported needs (7):** NEED-032 Manage a migration or study-abroad pipeline: programs, docum [P1]; NEED-009 Translate and communicate across languages (English, Arabic, [P1]; NEED-027 Build and tailor a CV and cover letter (Persian and English) [P1]; NEED-213 Keep education and work credentials ready for applications [P2]; NEED-207 Think through big life decisions (migrate or stay, change jo [P2]; NEED-029 Practise job and admission interviews, including voice mock  [P2]; NEED-122 Changing/cancelling tickets, refunds and travel documents [P3]
- **Shared capabilities (16):** CAP-001, CAP-004, CAP-007, CAP-008, CAP-009, CAP-010, CAP-011, CAP-012, CAP-016, CAP-021, CAP-022, CAP-023, CAP-026, CAP-032 …
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-016 Document understanding (absent), CAP-021 File generation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-059 Safety layer: red flags, cri (proposed), CAP-063 Document vault with masking  (proposed)
- **Declared dependencies:** CAP-016, CAP-021, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Alibaba/Flightio/Iran Air/Raja (official_api unverified), Jobvision/Jobinja API unverified, embassy/portals not API-integrable (assume no), none (internal), none required
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «برای اپلای ارشد در آلمان لیست مدارک و مهلت‌ها رو بساز»
  - «این ایمیل از استاد دانشگاه آلمانه، ترجمه کن و پیشنهاد جواب بده»
  - «رزومه‌م رو برای این آگهی کارشناس بازاریابی تنظیم کن»

## PACK-24 — Legal documents (اسناد حقوقی و قرارداد)

- **Target segments:** IND-16, IND-18, IND-07  ·  **Domains:** DOM-15, DOM-25  ·  **Proposed wave:** W3
- **Supported needs (16):** NEED-209 Find any personal document fast [P1]; NEED-212 Understand an official, legal or medical document in plain l [P1]; NEED-130 Rental agreement and tracking code (tenant and landlord) [P1]; NEED-012 Understand a complicated document in plain words: contracts, [P1]; NEED-232 Complete the rental contract and tracking-code process witho [P1]; NEED-133 Filing and escalating a complaint (consumer, bank, operator) [P2]; NEED-234 Manage my tenancy: dates, rent increases and deposit [P2]; NEED-129 Understanding a contract in plain language before signing [P2] …
- **Shared capabilities (20):** CAP-001, CAP-006, CAP-007, CAP-009, CAP-010, CAP-016, CAP-017, CAP-018, CAP-021, CAP-025, CAP-026, CAP-029, CAP-031, CAP-032 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-029 Projects (proposed), CAP-053 Obligation and deadline ledg (proposed)
- **Declared dependencies:** CAP-016, CAP-010
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Khodnevis/Katib (official_api unverified, Moodian certificate-based (not read), OCR provider (#359 lists candidates, Sayad (official_api unverified), Tamin APIs listed in community index unverified/provider-facing, accuracy unmeasured), assistant guides, none (Sana/notary offices manual)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «کپی کارت ملی و شناسنامه‌ام رو پیدا کن»
  - «این اظهارنامه دادگاه یعنی چی؟ تا کی باید جواب بدم؟»
  - «صاحبخونه کد رهگیری اجاره‌نامه رو نمیده، چیکار کنم که وام ودیعه بگیرم؟»

## PACK-25 — Government administration (امور اداری و دولتی)

- **Target segments:** all  ·  **Domains:** DOM-14  ·  **Proposed wave:** W4
- **Supported needs (13):** NEED-120 Vehicle paperwork reminders: insurance, inspection, tax, fin [P1]; NEED-209 Find any personal document fast [P1]; NEED-210 Track expiry and renewal of IDs and cards (passport, licence [P1]; NEED-219 Get unstuck when SMS codes, logins or e-government portals f [P1]; NEED-127 Drafting official letters and formal requests [P1]; NEED-123 Step-by-step guidance through government e-services [P1]; NEED-128 Loans and state benefits: am I eligible and how to apply [P2]; NEED-133 Filing and escalating a complaint (consumer, bank, operator) [P2] …
- **Shared capabilities (30):** CAP-001, CAP-004, CAP-006, CAP-009, CAP-010, CAP-011, CAP-012, CAP-014, CAP-016, CAP-017, CAP-018, CAP-020, CAP-021, CAP-022 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-018 Spreadsheet analysis (absent), CAP-020 Video understanding (absent)
- **Declared dependencies:** CAP-026, CAP-020
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bank/Tamin portals (official_api unverified or provider-facing), Police+10, Tax portal / Moodian (certificate-based, assistant guides, bimeh.com (official_api unverified, no government APIs verified, none confirmed: no official third-party API for gov portals (C:government, official docs not read
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «بیمه شخص ثالث ماشینم ۱۵ آبان تموم میشه، یک هفته قبلش یادم بنداز»
  - «کپی کارت ملی و شناسنامه‌ام رو پیدا کن»
  - «اعتبار گواهینامه و گذرنامه‌ام کی تموم می‌شه؟»

## PACK-26 — Property and housing (مسکن و املاک)

- **Target segments:** IND-07, IND-18  ·  **Domains:** DOM-25  ·  **Proposed wave:** W3
- **Supported needs (10):** NEED-130 Rental agreement and tracking code (tenant and landlord) [P1]; NEED-232 Complete the rental contract and tracking-code process witho [P1]; NEED-234 Manage my tenancy: dates, rent increases and deposit [P2]; NEED-035 Decide on a major purchase under volatile prices: buy now or [P2]; NEED-237 Handle home repairs and shared building costs (شارژ ساختمان) [P3]; NEED-112 Home and appliance repair: first troubleshooting and finding [P3]; NEED-233 Find and compare homes to rent or buy [P3]; NEED-239 Manage a home renovation or construction project [P3] …
- **Shared capabilities (15):** CAP-001, CAP-006, CAP-007, CAP-009, CAP-010, CAP-014, CAP-016, CAP-018, CAP-021, CAP-025, CAP-026, CAP-029, CAP-032, CAP-054 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-029 Projects (proposed), CAP-054 Verified and dated playbook  (proposed)
- **Declared dependencies:** CAP-016, CAP-018
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Divar Kenar (official_api partial, Divar services/Digikala: no API verified, INT-divar-kenar (partial, INT-neshan (yes), Khodnevis/Katib (official_api unverified, capabilities unverified), consumer search unverified), divar kenar partial
- **Safety/privacy:** max safety 3/4, max privacy 4/4
- **Sample Persian requests:**
  - «صاحبخونه کد رهگیری اجاره‌نامه رو نمیده، چیکار کنم که وام ودیعه بگیرم؟»
  - «کد رهگیری اجاره‌نامه رو چطوری از سامانه کاتب بگیرم؟»
  - «قرارداد من اردیبهشت تموم می‌شه، چی کار باید بکنم؟»

## PACK-27 — Personal development (رشد فردی)

- **Target segments:** IND-22, IND-06  ·  **Domains:** DOM-19  ·  **Proposed wave:** W3
- **Supported needs (17):** NEED-001 Be known without re-explaining: persistent personal context  [P0]; NEED-333 See, edit and delete what the assistant remembers about me [P0]; NEED-338 Natural Persian register: formal, colloquial, mixed English, [P0]; NEED-218 See and control what the assistant knows and remembers about [P0]; NEED-045 Emotional support and wellbeing: someone to talk to, anxiety [P1]; NEED-217 Ask my own life memory: what did I say, decide or promise, a [P1]; NEED-321 Personal trackers shaped to me (expenses, habits, study, hea [P1]; NEED-322 Customise assistant behaviour: tone, templates, shortcuts, p [P1] …
- **Shared capabilities (27):** CAP-001, CAP-004, CAP-005, CAP-006, CAP-007, CAP-008, CAP-009, CAP-010, CAP-018, CAP-022, CAP-023, CAP-024, CAP-025, CAP-026 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-018 Spreadsheet analysis (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed), CAP-033 Personalised daily briefing (absent), CAP-044 Privacy and memory managemen (proposed)
- **Declared dependencies:** CAP-028, CAP-023
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): INT-maktabkhooneh unverified/no API found, Iranian course platforms API unverified, SMS import (own, banks: no API, helpline directory is static data (needs verified numbers), hotline numbers (e.g. Behzisti 1480 / Emergency 115) must be verified before shipping, none (internal), not verified here
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «من دانشجوی ارشد عمران هستم و پایان‌نامه‌م درباره بتن خودتراکمه، همینو یادت بمونه برای همه سوال‌های بعدی»
  - «چی از من یادته؟ همه‌اش رو نشون بده»
  - «محاوره‌ای جواب بده، رسمی نه»

## PACK-28 — Journaling (دفتر خاطرات)

- **Target segments:** IND-22  ·  **Domains:** DOM-19, DOM-21  ·  **Proposed wave:** W3
- **Supported needs (6):** NEED-001 Be known without re-explaining: persistent personal context  [P0]; NEED-045 Emotional support and wellbeing: someone to talk to, anxiety [P1]; NEED-217 Ask my own life memory: what did I say, decide or promise, a [P1]; NEED-215 Capture notes and ideas and find them later [P1]; NEED-008 Get perspective on relationship conflict and loneliness; pra [P2]; NEED-206 A private place to reflect, journal and be heard [P2]
- **Shared capabilities (13):** CAP-001, CAP-007, CAP-011, CAP-019, CAP-022, CAP-023, CAP-024, CAP-025, CAP-031, CAP-044, CAP-050, CAP-051, CAP-059
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-019 Audio transcription (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-044 Privacy and memory managemen (proposed), CAP-050 Teen-safe mode and parental  (absent), CAP-051 Offline and low-bandwidth op (absent), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-025, CAP-023
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): INT-bale-bot (yes), helpline directory is static data (needs verified numbers), hotline numbers (e.g. Behzisti 1480 / Emergency 115) must be verified before shipping, no vendor API needed otherwise, none (internal), not verified here
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «من دانشجوی ارشد عمران هستم و پایان‌نامه‌م درباره بتن خودتراکمه، همینو یادت بمونه برای همه سوال‌های بعدی»
  - «چند شبه خوابم نمی‌بره و استرس دارم، فقط می‌خوام حرف بزنم»
  - «قیمتی که پارسال مهندس برای کاشی گفت چقدر بود؟»

## PACK-29 — Reading (مطالعه و کتاب)

- **Target segments:** IND-22, IND-03  ·  **Domains:** DOM-17, DOM-03  ·  **Proposed wave:** W4
- **Supported needs (3):** NEED-310 Persian poetry, Hafez omen (fal) and literary companionship [P2]; NEED-216 Save and organise links, articles and files that arrive in m [P2]; NEED-140 What to watch, read or listen to tonight [P3]
- **Shared capabilities (10):** CAP-001, CAP-004, CAP-009, CAP-010, CAP-023, CAP-030, CAP-031, CAP-034, CAP-052, CAP-062
- **Missing in Karbaft today:** CAP-023 Personal memory (inspectable (proposed), CAP-030 Bookmarks and library (absent), CAP-034 Context-aware suggestions (absent), CAP-062 Verified Persian poetry corp (proposed)
- **Declared dependencies:** CAP-030, CAP-031
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): INT-bale-bot (yes), deep links only (official_api unverified for Namava/Filimo/Taaghche), no vendor APIs for Instagram content (unverified), none (own corpus)
- **Safety/privacy:** max safety 1/4, max privacy 2/4
- **Sample Persian requests:**
  - «یه فال حافظ برام بگیر»
  - «این لینک رو ذخیره کن که بعداً بخونم»
  - «یه سریال ایرانی خوب با حال‌وهوای خانوادگی پیشنهاد بده»

## PACK-30 — Entertainment (سرگرمی)

- **Target segments:** IND-22, IND-23  ·  **Domains:** DOM-17  ·  **Proposed wave:** W4
- **Supported needs (4):** NEED-010 Get a trustworthy, current, sourced answer to an everyday qu [P0]; NEED-142 Planning outings, events and weekends within budget [P3]; NEED-140 What to watch, read or listen to tonight [P3]; NEED-141 Casual chat, word games and trivia for fun [later]
- **Shared capabilities (13):** CAP-001, CAP-002, CAP-005, CAP-006, CAP-007, CAP-013, CAP-023, CAP-026, CAP-030, CAP-034, CAP-047, CAP-050, CAP-059
- **Missing in Karbaft today:** CAP-002 Streaming responses (absent), CAP-006 Web search and research (absent), CAP-013 Natural voice conversation (absent), CAP-023 Personal memory (inspectable (proposed), CAP-030 Bookmarks and library (absent), CAP-034 Context-aware suggestions (absent), CAP-047 Permission management (proposed), CAP-050 Teen-safe mode and parental  (absent)
- **Declared dependencies:** CAP-001
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Alibaba events (unverified), Bale mini-apps (documentation not read, CAP-006 absent), Neshan places (official_api yes, deep links only (official_api unverified for Namava/Filimo/Taaghche), news RSS unverified, prepaid), unverified)
- **Safety/privacy:** max safety 3/4, max privacy 3/4
- **Sample Persian requests:**
  - «بهترین راه برای تمدید گواهینامه چیه و چقدر هزینه داره؟»
  - «پنجشنبه ۴ نفریم، یه جای خوب تو شهرک غرب با بودجه نفری ۸۰۰ هزار پیشنهاد بده»
  - «یه سریال ایرانی خوب با حال‌وهوای خانوادگی پیشنهاد بده»

## PACK-31 — Small business bridge (کسب‌وکار کوچک (پل به کاربرپات بیزنس))

- **Target segments:** IND-08, IND-12, IND-14  ·  **Domains:** DOM-27  ·  **Proposed wave:** W5
- **Supported needs (8):** NEED-302 Issue invoices and keep tax/e-invoice obligations in order [P1]; NEED-304 Sell products or services via social channels (listings, cap [P1]; NEED-303 Price my work and renew rates under high inflation [P2]; NEED-306 Track jobs, estimates and cash payments on the move (field/t [P2]; NEED-138 Product listings and catalogue text for small online sellers [P2]; NEED-305 Discover and evaluate a realistic side-income option [P2]; NEED-226 Run a community group, class, building or neighbourhood asso [P3]; NEED-026 Field workers: voice-based quoting, job records, customer sc [later]
- **Shared capabilities (20):** CAP-001, CAP-006, CAP-007, CAP-009, CAP-011, CAP-014, CAP-018, CAP-021, CAP-025, CAP-026, CAP-027, CAP-028, CAP-029, CAP-032 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-011 Voice input (STT) (absent), CAP-014 Image understanding (absent), CAP-018 Spreadsheet analysis (absent), CAP-021 File generation (absent), CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed)
- **Declared dependencies:** CAP-047
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale bot (yes), Bale bot API: yes (read), Bale/SMS for reminders, Basalam API (docs community-listed, INT-bale-bot (yes), INT-kavenegar-sms (yes), Instagram Graph: unverified, Moodian: yes in practice
- **Safety/privacy:** max safety 3/4, max privacy 3/4
- **Sample Persian requests:**
  - «یه فاکتور رسمی برای این کار بساز، شمارهٔ فاکتور رو از ۱۰۲ شروع کن»
  - «برای این مانتوی کتان یه کپشن جذاب اینستاگرام بنویس، قیمت ۸۹۰ هزار تومان»
  - «هزینه‌هام این ماه بالا رفته، قیمت خدماتم رو چقدر ببرم بالا که مشتری نره؟»

## PACK-32 — Personal application builder (ساخت اپ شخصی)

- **Target segments:** IND-09, IND-22  ·  **Domains:** DOM-30  ·  **Proposed wave:** W6
- **Supported needs (4):** NEED-240 Move a personal long-running project forward (thesis, book,  [P2]; NEED-316 Build simple if-this-then-that rules in plain Persian [P2]; NEED-318 Delegate multi-step tasks with approval before consequential [P3]; NEED-320 Describe a small personal tool and get it built (calculator, [later]
- **Shared capabilities (14):** CAP-001, CAP-007, CAP-025, CAP-028, CAP-029, CAP-031, CAP-035, CAP-036, CAP-037, CAP-038, CAP-039, CAP-043, CAP-047, CAP-059
- **Missing in Karbaft today:** CAP-025 Notes (absent), CAP-028 Goals and habits (proposed), CAP-029 Projects (proposed), CAP-035 Background research (proposed), CAP-039 Personal automations (absent), CAP-047 Permission management (proposed), CAP-059 Safety layer: red flags, cri (proposed)
- **Declared dependencies:** CAP-039
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale/SMS yes, depends on task, most consumer service APIs absent (C), price feeds unverified (TGJU/NetArz)
- **Safety/privacy:** max safety 3/4, max privacy 3/4
- **Sample Persian requests:**
  - «می‌خوام کتاب بنویسم؛ برنامه هفتگی بده»
  - «اگه قیمت طلای ۱۸ عیار از ۵ میلیون و ۲۰۰ رفت پایین‌تر بهم پیام بده»
  - «برنامهٔ سفر ۴ روزهٔ شیراز رو بچین و ایمیل رزرو هتل رو آماده کن، من فقط تأیید می‌کنم»

## PACK-33 — Cultural and spiritual (معنوی و فرهنگی)

- **Target segments:** all  ·  **Domains:** DOM-28  ·  **Proposed wave:** W2
- **Supported needs (14):** NEED-003 Be understood and answered in my own register: colloquial Pe [P0]; NEED-309 Jalali calendar with official holidays and religious/nationa [P0]; NEED-308 Accurate prayer times, qibla and adhan, offline [P1]; NEED-007 Remember people, dates and obligations: birthdays, favours o [P1]; NEED-312 Etiquette and customs: congratulations, condolences, gifts,  [P1]; NEED-201 One view of my day and week with Jalali calendar and Iranian [P1]; NEED-137 Creative writing: poems, greetings, toasts, speeches and sto [P2]; NEED-224 Plan and coordinate gatherings and family ceremonies (doreha [P2] …
- **Shared capabilities (21):** CAP-001, CAP-004, CAP-008, CAP-009, CAP-018, CAP-022, CAP-023, CAP-025, CAP-026, CAP-027, CAP-029, CAP-030, CAP-031, CAP-033 …
- **Missing in Karbaft today:** CAP-018 Spreadsheet analysis (absent), CAP-023 Personal memory (inspectable (proposed), CAP-025 Notes (absent), CAP-029 Projects (proposed), CAP-030 Bookmarks and library (absent), CAP-033 Personalised daily briefing (absent), CAP-044 Privacy and memory managemen (proposed), CAP-051 Offline and low-bandwidth op (absent)
- **Declared dependencies:** CAP-027
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Aladhan unverified, Bale/SMS delivery optional, Google Calendar optional foreign extra (unverified in Iran), INT-bale-bot (yes), INT-ical import (standard format, INT-kavenegar-sms (yes), Snappfood/Digikala deep links unverified, no vendor API)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «این پیامو بنویس مثل آدم عادی، نه مثل کتاب»
  - «هفتهٔ بعد تعطیله؟ چه روزیه؟»
  - «اذان ظهر امروز شیراز چنده؟»

## PACK-34 — Digital safety and scam shield (ایمنی دیجیتال و کلاه‌برداری)

- **Target segments:** all  ·  **Domains:** DOM-24, DOM-22  ·  **Proposed wave:** W3
- **Supported needs (17):** NEED-002 See, edit, export and delete what the assistant knows about  [P0]; NEED-218 See and control what the assistant knows and remembers about [P0]; NEED-335 Know where my sensitive data goes and who can see it [P0]; NEED-337 Honest uncertainty: hallucination warnings, sources, and "I  [P0]; NEED-219 Get unstuck when SMS codes, logins or e-government portals f [P1]; NEED-336 Export and delete all my data and account [P1]; NEED-340 Resilient sign-in and recovery when SMS codes fail [P1]; NEED-341 Visible log of what the assistant did on my behalf, with und [P1] …
- **Shared capabilities (28):** CAP-001, CAP-006, CAP-007, CAP-009, CAP-010, CAP-014, CAP-016, CAP-023, CAP-026, CAP-031, CAP-032, CAP-037, CAP-038, CAP-040 …
- **Missing in Karbaft today:** CAP-006 Web search and research (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-023 Personal memory (inspectable (proposed), CAP-044 Privacy and memory managemen (proposed), CAP-047 Permission management (proposed), CAP-050 Teen-safe mode and parental  (absent), CAP-051 Offline and low-bandwidth op (absent)
- **Declared dependencies:** CAP-010, CAP-049
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Bale (yes), Divar Kenar (partial, FATA/ministry blocklist feeds unverified, Kavenegar (yes), Melipayamak (approved), TTAC/IFDA drug DB (official_api unverified), Telecom ministry/FATA phishing lists: unverified as an API, bank hotlines/FATA: published numbers must be verified (not in research)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «همه اطلاعاتی که ازم ذخیره کردی رو نشونم بده»
  - «چی درباره من یادت هست؟ همه رو نشون بده»
  - «اگه کدملی یا مدارکم رو بفرستم کجا ذخیره می‌شه و کی می‌بینه؟»

## PACK-35 — Elder and patient care (مراقبت از سالمند)

- **Target segments:** IND-19, IND-20  ·  **Domains:** DOM-08, DOM-10  ·  **Proposed wave:** W4
- **Supported needs (11):** NEED-045 Emotional support and wellbeing: someone to talk to, anxiety [P1]; NEED-329 Calm, reliable emergency guidance (earthquake, strike, accid [P1]; NEED-339 Accessible by voice, large text and screen readers [P1]; NEED-105 Managing an elderly parent's medicines and appointments [P1]; NEED-044 Take medication on time: reminders, refill tracking, caregiv [P1]; NEED-041 Understand a symptom or health worry and decide when and whi [P1]; NEED-004 Voice-first, large-type, low-literacy interaction for people [P1]; NEED-043 Understand lab results, prescriptions and drugs, and keep a  [P2] …
- **Shared capabilities (24):** CAP-001, CAP-004, CAP-007, CAP-010, CAP-011, CAP-012, CAP-013, CAP-014, CAP-016, CAP-017, CAP-022, CAP-023, CAP-026, CAP-027 …
- **Missing in Karbaft today:** CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-013 Natural voice conversation (absent), CAP-014 Image understanding (absent), CAP-016 Document understanding (absent), CAP-017 Persian OCR and handwriting (absent), CAP-023 Personal memory (inspectable (proposed), CAP-044 Privacy and memory managemen (proposed)
- **Declared dependencies:** CAP-026, CAP-050
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): #211, 115 phone link, B), Bale bot (yes) / SMS Kavenegar (yes) for delivery, INT-kavenegar-sms (yes), Karbaft clinic booking (internal module, Neshan for places (API yes, SMS Kavenegar (yes)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «چند شبه خوابم نمی‌بره و استرس دارم، فقط می‌خوام حرف بزنم»
  - «زلزله اومده، الان چیکار کنم؟»
  - «بلندتر بخون و با صدا جواب بده»

## PACK-36 — Resilience and offline kit (کیت تاب‌آوری و آفلاین)

- **Target segments:** all  ·  **Domains:** DOM-32  ·  **Proposed wave:** W1
- **Supported needs (18):** NEED-309 Jalali calendar with official holidays and religious/nationa [P0]; NEED-022 Turn chaotic inputs (messages, voice notes, emails, promises [P0]; NEED-315 Automate recurring daily/weekly routines [P0]; NEED-327 Keep a useful assistant when only the national network works [P0]; NEED-200 Do not forget what I must do (reminders and tasks) [P0]; NEED-331 Low-bandwidth, data-cost-aware mode [P1]; NEED-325 Validate and format IDs and amounts: national ID, IBAN/Sheba [P1]; NEED-308 Accurate prayer times, qibla and adhan, offline [P1] …
- **Shared capabilities (33):** CAP-001, CAP-002, CAP-003, CAP-004, CAP-005, CAP-006, CAP-009, CAP-010, CAP-011, CAP-012, CAP-013, CAP-019, CAP-022, CAP-025 …
- **Missing in Karbaft today:** CAP-002 Streaming responses (absent), CAP-003 Cancel and resume generation (absent), CAP-006 Web search and research (absent), CAP-011 Voice input (STT) (absent), CAP-012 Voice output (TTS) (absent), CAP-013 Natural voice conversation (absent), CAP-019 Audio transcription (absent), CAP-025 Notes (absent)
- **Declared dependencies:** CAP-051, CAP-025, CAP-026
- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): Aladhan unverified, AvalAI + local model via OpenAI-compatible contract (FD-21, Bale (yes), Bale yes (read), E/C read), Eitaa unverified, Google/Outlook calendar unverified for Iran, H1 unverified)
- **Safety/privacy:** max safety 4/4, max privacy 4/4
- **Sample Persian requests:**
  - «هفتهٔ بعد تعطیله؟ چه روزیه؟»
  - «هر چی کار دارم رو با اولویت بنویس: تحویل پروژه شنبه، قسط، دندون‌پزشکی»
  - «هر صبح ساعت ۷ خلاصهٔ کارهای امروزم رو برام بفرست»

## Cross-pack observations

- Packs with the most needs (PACK-14 personal finance, PACK-16 household, PACK-34 digital safety, PACK-36 resilience, PACK-27 personal development) are *cross-cutting* and should be treated as universal modules, not niche packs.
- Profession packs (PACK-09 programming, PACK-10 engineering, PACK-11 design, PACK-08 management) have few needs in the catalog: evidence is thin, so keep them out of early waves until validated.
- PACK-31 (small-business bridge) is the connection to Karbaft Business; see [business-personal-bridge.md](business-personal-bridge.md).

## Deactivation and data retention (proposal)

Deactivating a pack hides its UI and stops its automations; data the user created stays in their space until deleted (export offered); derived suggestions are dropped. Sensitive packs (PACK-21 health, PACK-35 care, PACK-17 parenting) ask again before re-activation.

## Open questions

- Which 5 packs ship first? See [prioritization.md](prioritization.md) and [development-waves.md](development-waves.md).
- Do needs with no pack (if any) indicate a missing pack or a universal capability?

## Sources

[needs-catalog.md](needs-catalog.md), [common-capabilities.md](common-capabilities.md), research [E](research/E-needs-evidence.md), [C](research/C-integrations.md).