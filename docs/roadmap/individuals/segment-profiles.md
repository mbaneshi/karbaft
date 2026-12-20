# Segment profiles (IND-01 to IND-25)

One profile per canonical segment in [data/segments.csv](data/segments.csv). Status: **draft, hypothesis-grade**. All segments are tagged `hypothesis` in the registry; no segment has been validated with real users.

## How to read this file

- **Generated parts** (needs, frequencies, pain, capabilities, packs, data, integrations, automation, safety, prompts, evidence mix) are computed by script from the CSVs in [data/](data/): `needs.csv`, `segment-needs.csv`, `need-prompts.csv`, `need-capabilities.csv`, `feature-packs.csv`, `prioritization-segments.csv`, `capabilities.csv`. A need counts for a segment when its score is 3 or 4 (scores 0-2 and `?` are ignored). Rerun the script after any CSV change; do not hand-edit those lines.
- **Hand-authored parts** (description, Iranian context, apps, onboarding questions, first experience, home screen, paid features, risks, usage, validation questions) are mine. Iranian context is only what research A, B, D or E supports, tagged `[V]` verified, `[S]` secondary, `[I]` inference, `[H]` hypothesis. Where the research has nothing, the profile says so.
- Capability flags come from the Karbaft code audit in `capabilities.csv`: `[ABSENT]`, `[PROPOSED]`; unmarked means implemented or partial. Numbers in brackets after a capability are how many of the segment's high needs list it; for specialised capabilities `a/b` means a of the segment's needs out of b needs overall.
- Candidate onboarding questions are text only. ONB-ids have not been minted yet; they will be created in the onboarding document.
- "Common" capabilities are the ones used across at least 25 needs registry-wide; "specialised" are narrower ones strongly tied to this segment's needs.
- Priority codes P0-P3 and `later` come from `needs.csv`. Evidence confidence A (strongest) to D (weakest).

Rank and score come from [data/prioritization-segments.csv](data/prioritization-segments.csv). The ranking is dominated by manual 1-5 hypotheses (population, reachability, willingness to pay), so do not treat it as validated.

## Summary table

| ID | Persian | English | Group | High needs (score 4) | Rank | Evidence mix (A/B/C/D of high needs) |
|---|---|---|---|---:|---:|---|
| IND-01 | دانش‌آموز متوسطه | Secondary school student | learning | 15 (1) | 14 | A 4 B 5 C 5 D 1 |
| IND-02 | داوطلب کنکور | Konkur candidate | learning | 27 (4) | 6 | A 4 B 9 C 9 D 5 |
| IND-03 | دانشجوی کارشناسی | Undergraduate student | learning | 85 (13) | 5 | A 5 B 28 C 37 D 15 |
| IND-04 | دانشجوی تحصیلات تکمیلی و پژوهشگر | Graduate student and researcher | learning | 68 (13) | 11 | A 4 B 29 C 25 D 10 |
| IND-05 | متقاضی مهاجرت و تحصیل خارج | Migration and study-abroad applicant | transition | 65 (18) | 2 | A 3 B 22 C 30 D 10 |
| IND-06 | کارجو و تازه‌فارغ‌التحصیل | Job seeker and new graduate | work | 63 (9) | 12 | A 3 B 20 C 30 D 10 |
| IND-07 | کارمند | Salaried employee | work | 89 (25) | 9 | A 5 B 24 C 41 D 19 |
| IND-08 | مدیر و صاحب کسب‌وکار کوچک | Manager and small-business owner | work | 107 (35) | 4 | A 4 B 31 C 47 D 25 |
| IND-09 | متخصص فنی (برنامه‌نویس، مهندس) | Technical professional (developer, engineer) | work | 86 (18) | 10 | A 5 B 27 C 38 D 16 |
| IND-10 | متخصص دارای مجوز (پزشک، وکیل، حسابدار، معمار…) | Licensed professional (doctor, lawyer, accountant, architect) | work | 83 (21) | 17 | A 4 B 27 C 35 D 17 |
| IND-11 | فریلنسر و دورکار | Freelancer and remote worker | work | 107 (27) | 8 | A 4 B 34 C 50 D 19 |
| IND-12 | تولیدکنندهٔ محتوا و فروشندهٔ آنلاین | Content creator and online seller | work | 98 (16) | 1 | A 4 B 26 C 46 D 22 |
| IND-13 | معلم و مدرس | Teacher and tutor | work | 61 (6) | 19 | A 5 B 19 C 29 D 8 |
| IND-14 | اهل حرفه و خدمات میدانی | Tradesperson and field worker | work | 49 (10) | 21 | A 3 B 12 C 22 D 12 |
| IND-15 | کشاورز و ساکن روستا | Farmer and rural resident | work | 35 (3) | 23 | A 1 B 9 C 12 D 13 |
| IND-16 | مدیر خانه و خانوار | Household manager | home | 107 (46) | 15 | A 5 B 24 C 51 D 27 |
| IND-17 | والدین | Parents of children and teens | family | 105 (37) | 3 | A 6 B 28 C 46 D 25 |
| IND-18 | در آستانهٔ ازدواج و زوج جدید | Couples preparing marriage and newlyweds | transition | 85 (30) | 13 | A 5 B 21 C 40 D 19 |
| IND-19 | مراقب خانوادگی از سالمند یا بیمار | Family caregiver | family | 71 (24) | 20 | A 4 B 21 C 33 D 13 |
| IND-20 | بازنشسته و سالمند | Retired and older adult | life stage | 77 (23) | 22 | A 2 B 16 C 37 D 22 |
| IND-21 | پس‌انداز و سرمایه‌گذار خرد | Saver and retail investor | money | 61 (14) | 16 | A 3 B 20 C 24 D 14 |
| IND-22 | علاقه‌مند به سبک زندگی و سرگرمی | Lifestyle and hobby enthusiast | interest | 70 (21) | 7 | A 3 B 18 C 31 D 18 |
| IND-23 | نوجوان | Teenager (13-17) | life stage | 48 (12) | 18 | A 4 B 16 C 16 D 12 |
| IND-24 | فرد با نیاز دسترس‌پذیری | Person with accessibility needs | capability | 57 (13) | - | A 4 B 18 C 28 D 7 |
| IND-25 | کودک زیر ۱۳ سال (از طریق والد) | Child under 13 (via parent) | life stage | 1 (0) | - | A 0 B 0 C 0 D 1 |

Reading notes: rank is of 23 direct segments (IND-24 and IND-25 are not ranked). Profiles are thinnest where the share of D-confidence high needs is largest: IND-15 (13 of 35), IND-20 (22 of 77), IND-22 (18 of 70), IND-16 (27 of 107), IND-14 (12 of 49), IND-17 (25 of 105) and IND-08 (25 of 107). IND-24 and IND-25 are cross-cutting and guarded; they have short profiles.


---

## IND-01: دانش‌آموز متوسطه / Secondary school student

*Group:* learning · *Registry evidence:* hypothesis · *Rank:* 14 (score 0.398, share of sensitivity draws in top 3: 0.015) · *High needs:* 15 (1 at score 4) · *Evidence mix of high needs:* A4 B5 C5 D1 · *of top 10:* A4 B4 C2 D0

**Description.** Teenage school student (about 12-18) doing daily homework and exam prep, usually on a parent's or own phone.

**Defining characteristics** (registry): Age 12-18, school curriculum, minor. Operating pattern: Daily homework + exam cycles; parent-supervised. Common overlaps: IND-02,IND-23,IND-22.

**Typical Iranian context.** School students >16.3 M in one report, ~9 M in another (A, [S], conflict). Age 15-29 has the highest AI use, 54.2% (A/E, ISPA Sep 2025, [V]). Popular mock-exam brands named: Qalamchi, Gaj, Mehromah (E, [S]); no student counts found. Shad/Madreseh APIs: unverified (C).

**Existing apps used.** ChatGPT is the default chatbot among Iranian AI users (StatCounter 86-93% of chatbot web traffic, 2026, B/E, [S]). Mock-exam platforms above. Nothing else supported.

**Top needs (score 4 first, then 3, by priority):**

- NEED-013 Understand a school lesson or homework step by step, with explanati… (P1, score 4, conf A)
- NEED-337 Honest uncertainty (P0, score 3, conf A)
- NEED-003 Be understood and answered in my own register (P0, score 3, conf B)
- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 3, conf A)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 3, conf C)


**Frequency of high needs:** daily 11, weekly 3, monthly 1, seasonal 0, occasional 0.
- daily: NEED-013 Understand a school lesson or homework step by…; NEED-337 Honest uncertainty
- weekly: NEED-334 Transparent costs and spending caps in toman; NEED-015 Practise with exam-style questions and learn fr…
- monthly: NEED-333 See, edit and delete what the assistant remembe…

**Major pain points** (highest pain among high needs): NEED-337 Honest uncertainty (pain 4); NEED-013 Understand a school lesson or homework step by step, wi… (pain 3); NEED-003 Be understood and answered in my own register (pain 3).

**Common capabilities:** CAP-001 Conversational AI (5), CAP-007 Reasoning and problem solving (5), CAP-026 Tasks and reminders (5), CAP-009 Writing and rewriting (3), CAP-006 Web search and research [ABSENT] (3), CAP-016 Document understanding [ABSENT] (2), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (2).

**Specialised capabilities:** CAP-042 Subscriptions and plans (1/1), CAP-002 Streaming responses [ABSENT] (1/2), CAP-005 Model choice and automatic routing (2/5), CAP-004 Persian/English/mixed language handling (5/13), CAP-041 Wallet and top-up (1/3).

**Packs:** targeted: PACK-01 School. Frequently referenced by its high needs: PACK-16 Household and family (4), PACK-02 Konkur (3), PACK-03 University (3). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Language/register preference, user writing samples (optional); Query text; optional profile for relevance.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); INT-bale-bot (official_api yes, E/C read); INT-kavenegar-sms (official_api yes); Eitaa unverified (1); INT-ical import (standard format, no vendor API); Google Calendar optional foreign extra (unverified in Iran) (1).

**Automation opportunities:** NEED-013: Daily 10-minute practice nudge; weekly summary to parent (with teen consent).; NEED-003: Auto-detect language per message; remember preferred register.

**Sensitivity and safety:** 2 high needs with safety risk >= 3, 3 with privacy >= 4. Examples: NEED-337 Honest uncertainty (safety 4, privacy 2); NEED-013 Understand a school lesson or homework step by st… (safety 3, privacy 4); NEED-223 Keep up with overloaded group chats (family, clas… (safety 2, privacy 4). Segment risks: Minor: parental consent and age gating (CAP-050); cheating/over-reliance; data of minors; vision needed for photo homework is absent in Karbaft.

**Example Persian requests** (from need-prompts.csv):

- «مساله شیمی صفحه ۴۲ رو قدم‌به‌قدم توضیح بده، فقط جواب نخوام» (NEED-013, persona: high-school student)
- «سقف مصرفم رو ماهی ۲۰۰ هزار تومان بذار» (NEED-334, persona: student)
- «پنجشنبه آینده کی آزادم؟ چه تعطیلی‌هایی داریم؟» (NEED-201, persona: employee / student)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- پایه و رشتهٔ تحصیلی‌ات چیه؟
- درس‌هایی که بیشتر کمک می‌خوای کدوم‌اند؟
- می‌خوای والدینت هم خلاصهٔ هفتگی ببینن؟ (با رضایت خودت)
- ترجیح می‌دی جواب‌ها کامل باشه یا فقط راهنمایی قدم‌به‌قدم؟

**First useful experience** [H]: Photo or text of a homework step, answered step by step with a hint-first mode (not just the final answer).

**Suggested home screen** [H]: Today's study tasks; next exam countdown (Jalali); 'ask about a lesson' box; practice question of the day.

**Potential paid features** [H]: [H] Parent-paid family plan; exam-practice pack. No price evidence.

**Expected usage pattern:** Daily, afternoon/evening, exam-season peaks [H].

**Validation questions:**

- Do teens already use ChatGPT for homework, via VPN or a reseller?
- Would a parent approve and pay, or does the student pay?
- Is hint-first mode accepted or bypassed?
- Which subjects drive the first session?

---

## IND-02: داوطلب کنکور / Konkur candidate

*Group:* learning · *Registry evidence:* hypothesis · *Rank:* 6 (score 0.44, share of sensitivity draws in top 3: 0.223) · *High needs:* 27 (4 at score 4) · *Evidence mix of high needs:* A4 B9 C9 D5 · *of top 10:* A2 B4 C3 D1

**Description.** Konkur (national university entrance exam) candidate in a months-long, rank-driven preparation cycle; many are minors.

**Defining characteristics** (registry): Final-year or repeat candidate, rank-driven, high stress. Operating pattern: Months-long structured exam prep; test-heavy. Common overlaps: IND-01,IND-17.

**Typical Iranian context.** Konkur 1405: ~1.07 M applicants vs 485k capacity with exam+records only (A, [S], two figures conflict). 1404 second-round registrants 822,953, ~64% women (E, [S]). Mock-exam brands: Qalamchi, Gaj, Mehromah, Maz, Alaa (E, [S]); Sanjesh has no known open API (C, unverified).

**Existing apps used.** Mock-exam and prep platforms above [S]; no usage numbers (NOT FOUND).

**Top needs (score 4 first, then 3, by priority):**

- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-014 Konkur preparation (P1, score 4, conf B)
- NEED-015 Practise with exam-style questions and learn from errors (quizzes,… (P2, score 4, conf D)
- NEED-203 Plan study or work time around fixed constraints (exam dates, shift… (P2, score 4, conf C)
- NEED-327 Keep a useful assistant when only the national network works (P0, score 3, conf B)


**Frequency of high needs:** daily 17, weekly 6, monthly 1, seasonal 0, occasional 3.
- daily: NEED-200 Do not forget what I must do (reminders and tas…; NEED-014 Konkur preparation
- weekly: NEED-015 Practise with exam-style questions and learn fr…; NEED-203 Plan study or work time around fixed constraint…
- monthly: NEED-333 See, edit and delete what the assistant remembe…
- occasional: NEED-327 Keep a useful assistant when only the national…; NEED-207 Think through big life decisions (migrate or st…

**Major pain points** (highest pain among high needs): NEED-014 Konkur preparation (pain 4); NEED-327 Keep a useful assistant when only the national network… (pain 4); NEED-337 Honest uncertainty (pain 4).

**Common capabilities:** CAP-001 Conversational AI (12), CAP-026 Tasks and reminders (10), CAP-007 Reasoning and problem solving (8), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (8), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (7), CAP-052 Notifications and channels (6), CAP-006 Web search and research [ABSENT] (5).

**Specialised capabilities:** CAP-042 Subscriptions and plans (1/1), CAP-033 Personalised daily briefing [ABSENT] (3/4), CAP-005 Model choice and automatic routing (3/5), CAP-028 Goals and habits [PROPOSED] (7/13), CAP-002 Streaming responses [ABSENT] (1/2).

**Packs:** targeted: PACK-02 Konkur. Frequently referenced by its high needs: PACK-27 Personal development (9), PACK-28 Journaling (4), PACK-16 Household and family (4). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** minors' data; Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); INT-bale-bot (official_api yes, E/C read); INT-kavenegar-sms (official_api yes); Eitaa unverified (1); INT-ical import (standard format, no vendor API); Google Calendar optional foreign extra (unverified in Iran) (1).

**Automation opportunities:** NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks; NEED-014: Daily plan push to Bale; adaptive re-planning rules on missed days (deterministic).

**Sensitivity and safety:** 8 high needs with safety risk >= 3, 7 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4); NEED-206 A private place to reflect, journal and be heard (safety 4, privacy 4). Segment risks: Minors; stress and mental-health edge cases; seasonality; competes with entrenched prep platforms.

**Example Persian requests** (from need-prompts.csv):

- «۱۰ ماه تا کنکور مونده، رشته تجربی، روزی ۸ ساعت وقت دارم، برنامه بده» (NEED-014, persona: Konkur candidate)
- «۱۰۰ روز تا کنکور مونده، برنامه مطالعه هفتگی برام بچین» (NEED-203, persona: konkur candidate / university student)
- «چطور اضطراب قبل کنکور رو کنترل کنم؟» (NEED-045, persona: Konkur candidate)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- رشتهٔ کنکورت چیه (ریاضی، تجربی، انسانی...)؟
- آزمون بعدی‌ت کی هست؟
- روزی چند ساعت می‌تونی درس بخونی؟
- نقطه‌ضعف‌هات کدوم درس‌هاست؟

**First useful experience** [H]: A weekly study plan generated from the exam date and available hours, with reminders.

**Suggested home screen** [H]: Days to exam; today's plan; weak-topic list; practice question; stress check-in.

**Potential paid features** [H]: [H] Seasonal exam pack. No price evidence; price comparison of mock exams is an active content genre (E, [S]).

**Expected usage pattern:** Daily for months, strongly seasonal [H].

**Validation questions:**

- How do candidates currently plan and track study?
- Will they use a general assistant or only prep-platform tools?
- Willingness of parents to pay?
- Which seasons convert?

---

## IND-03: دانشجوی کارشناسی / Undergraduate student

*Group:* learning · *Registry evidence:* hypothesis · *Rank:* 5 (score 0.442, share of sensitivity draws in top 3: 0.218) · *High needs:* 85 (13 at score 4) · *Evidence mix of high needs:* A5 B28 C37 D15 · *of top 10:* A2 B1 C6 D1

**Description.** University undergraduate: semester cycles of assignments, exams, group work and tight budget; high phone use.

**Defining characteristics** (registry): University-age, tight budget, high smartphone use. Operating pattern: Semester cycles; assignments, exams, dorm life. Common overlaps: IND-06,IND-11,IND-05.

**Typical Iranian context.** State-university students (ISPA May 2024): Instagram 85.7%, WhatsApp 66.7%, YouTube 50.4%, Eitaa 38.4%, Rubika 29.6%, Bale 20.8% (E, [S]; 'Ita' read as Eitaa, [I]). University portals have no known open API (C, unverified). Enrolment totals NOT FOUND.

**Existing apps used.** The messengers above; ChatGPT as AI default (B/E, [S]).

**Top needs (score 4 first, then 3, by priority):**

- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-334 Transparent costs and spending caps in toman (P0, score 4, conf A)
- NEED-016 University coursework (P1, score 4, conf B)
- NEED-201 One view of my day and week with Jalali calendar and Iranian holida… (P1, score 4, conf C)


**Frequency of high needs:** daily 25, weekly 25, monthly 15, seasonal 5, occasional 15.
- daily: NEED-010 Get a trustworthy, current, sourced answer to a…; NEED-200 Do not forget what I must do (reminders and tas…
- weekly: NEED-334 Transparent costs and spending caps in toman; NEED-203 Plan study or work time around fixed constraint…
- monthly: NEED-222 Keep an inventory of subscriptions and online a…; NEED-218 See and control what the assistant knows and re…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-125 Military service status and procedure; NEED-327 Keep a useful assistant when only the national…

**Major pain points** (highest pain among high needs): NEED-327 Keep a useful assistant when only the national network… (pain 4); NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-337 Honest uncertainty (pain 4).

**Common capabilities:** CAP-001 Conversational AI (36), CAP-026 Tasks and reminders (33), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (27), CAP-052 Notifications and channels (18), CAP-010 Summarisation (18), CAP-007 Reasoning and problem solving (17), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (16).

**Specialised capabilities:** CAP-019 Audio transcription [ABSENT] (5/5), CAP-005 Model choice and automatic routing (5/5), CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-002 Streaming responses [ABSENT] (2/2), CAP-048 Device and session management (2/2).

**Packs:** targeted: PACK-03 University, PACK-05 Language learning, PACK-09 Programming, PACK-14 Personal finance, PACK-29 Reading. Frequently referenced by its high needs: PACK-27 Personal development (17), PACK-16 Household and family (11). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks; NEED-334: Auto-stop at cap; low-balance alert.

**Sensitivity and safety:** 27 high needs with safety risk >= 3, 27 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4); NEED-206 A private place to reflect, journal and be heard (safety 4, privacy 4). Segment risks: Academic-integrity concerns (E, [S], universities issuing ethics guides); low budget; document features need OCR/files (CAP-016 absent).

**Example Persian requests** (from need-prompts.csv):

- «۱۰۰ روز تا کنکور مونده، برنامه مطالعه هفتگی برام بچین» (NEED-203, persona: konkur candidate / university student)
- «از جزوه‌ام ۲۰ تا سوال چهارگزینه‌ای بساز» (NEED-015, persona: university student)
- «سقف مصرفم رو ماهی ۲۰۰ هزار تومان بذار» (NEED-334, persona: student)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- دانشگاه و رشته‌ات چیه؟
- ترم چندمی؟
- کدوم درس‌ها این ترم برات سخت‌تره؟
- ترجیح می‌دی یادآوری‌ها از کجا برسه: بله، پیامک یا برنامه؟

**First useful experience** [H]: Paste a lecture note or PDF and get a summary plus a due-date checklist in the Jalali calendar.

**Suggested home screen** [H]: Assignment deadlines; exam countdown; budget this month; summary inbox.

**Potential paid features** [H]: [H] Low individual WTP; student plan or bundled with a messenger. No evidence.

**Expected usage pattern:** Daily; peaks at midterms/finals [H].

**Validation questions:**

- What do students do today with PDFs and slides?
- Would they pay anything, and how much?
- Is Bale or the web the right channel?
- How is cheating risk perceived?

---

## IND-04: دانشجوی تحصیلات تکمیلی و پژوهشگر / Graduate student and researcher

*Group:* learning · *Registry evidence:* hypothesis · *Rank:* 11 (score 0.42, share of sensitivity draws in top 3: 0.0) · *High needs:* 68 (13 at score 4) · *Evidence mix of high needs:* A4 B29 C25 D10 · *of top 10:* A2 B3 C5 D0

**Description.** Master's/PhD student or researcher: long thesis and paper projects, English-heavy reading and writing, citations.

**Defining characteristics** (registry): MSc/PhD, reads and writes academic text, English heavy. Operating pattern: Long projects: thesis, papers, citations. Common overlaps: IND-05,IND-13,IND-10.

**Typical Iranian context.** Genre of concern is research integrity as GenAI enters thesis work; universities issue ethics guides (E, [S]). Persian ChatGPT Usage Scale validated on 350 graduate students (Shahid Beheshti) and Iranian EFL students cite privacy, authorship and VPN cost as barriers (E, [V] via search). Scholar/Noor/SID usage: NOT FOUND.

**Existing apps used.** ChatGPT; scholarly databases not evidenced.

**Top needs (score 4 first, then 3, by priority):**

- NEED-337 Honest uncertainty (P0, score 4, conf A)
- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-212 Understand an official, legal or medical document in plain language (P1, score 4, conf C)
- NEED-009 Translate and communicate across languages (English, Arabic, Turkis… (P1, score 4, conf B)
- NEED-016 University coursework (P1, score 4, conf B)


**Frequency of high needs:** daily 20, weekly 21, monthly 13, seasonal 3, occasional 11.
- daily: NEED-337 Honest uncertainty; NEED-010 Get a trustworthy, current, sourced answer to a…
- weekly: NEED-009 Translate and communicate across languages (Eng…; NEED-217 Ask my own life memory
- monthly: NEED-212 Understand an official, legal or medical docume…; NEED-218 See and control what the assistant knows and re…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-213 Keep education and work credentials ready for a…; NEED-327 Keep a useful assistant when only the national…

**Major pain points** (highest pain among high needs): NEED-337 Honest uncertainty (pain 4); NEED-212 Understand an official, legal or medical document in pl… (pain 4); NEED-327 Keep a useful assistant when only the national network… (pain 4).

**Common capabilities:** CAP-001 Conversational AI (26), CAP-026 Tasks and reminders (23), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (22), CAP-010 Summarisation (16), CAP-016 Document understanding [ABSENT] (15), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (13), CAP-009 Writing and rewriting (13).

**Specialised capabilities:** CAP-005 Model choice and automatic routing (5/5), CAP-048 Device and session management (2/2), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-040 Phone-based sign-in (1/1).

**Packs:** targeted: PACK-03 University, PACK-04 Research and thesis. Frequently referenced by its high needs: PACK-27 Personal development (13), PACK-16 Household and family (8), PACK-23 Migration and study abroad (7). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); scholar APIs (Crossref/OpenAlex unverified here); Iranian scholarly databases unverified (1).

**Automation opportunities:** NEED-016: Deadline reminders; weekly study digest.; NEED-217: Daily indexing of new items

**Sensitivity and safety:** 22 high needs with safety risk >= 3, 25 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4); NEED-206 A private place to reflect, journal and be heard (safety 4, privacy 4). Segment risks: Hallucinated citations; integrity policy; Iranian scholarly data sources unverified (C).

**Example Persian requests** (from need-prompts.csv):

- «من دانشجوی ارشد عمران هستم و پایان‌نامه‌م درباره بتن خودتراکمه، همینو یادت بمونه برای همه سوال‌های بعدی» (NEED-001, persona: graduate student)
- «ریز نمرات و مدرک زبانم رو برای اپلای آماده کن» (NEED-213, persona: migration applicant / graduate student)
- «این لینک رو ذخیره کن که بعداً بخونم» (NEED-216, persona: graduate student / lifestyle enthusiast)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- موضوع پایان‌نامه یا پژوهشت چیه؟
- سبک ارجاع‌دهی‌ت چیه (APA، IEEE، ...)؟
- بیشتر فارسی می‌نویسی یا انگلیسی؟
- مرحلهٔ کارت کجاست: مرور منابع، روش، نگارش؟

**First useful experience** [H]: Upload a paper and get a faithful summary plus a reference entry in the chosen style.

**Suggested home screen** [H]: Thesis milestones; reading list; citation library; writing-session timer.

**Potential paid features** [H]: [H] Higher WTP than undergrads; no evidence.

**Expected usage pattern:** Weekly bursts, deep sessions [H].

**Validation questions:**

- Where do they search papers today?
- How do they handle citations?
- Which hallucination rate is tolerable?
- Do they use VPN-based ChatGPT already?

---

## IND-05: متقاضی مهاجرت و تحصیل خارج / Migration and study-abroad applicant

*Group:* transition · *Registry evidence:* hypothesis · *Rank:* 2 (score 0.479, share of sensitivity draws in top 3: 0.824) · *High needs:* 65 (18 at score 4) · *Evidence mix of high needs:* A3 B22 C30 D10 · *of top 10:* A1 B6 C3 D0

**Description.** Person preparing to study or migrate abroad: a multi-month pipeline of language tests, documents, SOPs and deadlines.

**Defining characteristics** (registry): Language tests, SOPs, CV, document translation. Operating pattern: Multi-month application pipeline; documents, tests, deadlines. Common overlaps: IND-03,IND-04,IND-06,IND-09.

**Typical Iranian context.** IDP announced IELTS testing in Iran stops 31 Jan 2026, so candidates look to alternative tests and sites (E, [S]); candidate volumes NOT FOUND. Migration is the #5 topic people ask AI about (E, [S], qualitative, method unknown). Sanctions friction on payments and services (segments.csv note, [H]).

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)
- NEED-032 Manage a migration or study-abroad pipeline (P1, score 4, conf B)
- NEED-209 Find any personal document fast (P1, score 4, conf C)


**Frequency of high needs:** daily 14, weekly 21, monthly 15, seasonal 2, occasional 13.
- daily: NEED-010 Get a trustworthy, current, sourced answer to a…; NEED-018 Learn and practise a foreign language
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-032 Manage a migration or study-abroad pipeline
- monthly: NEED-333 See, edit and delete what the assistant remembe…; NEED-209 Find any personal document fast
- seasonal: NEED-210 Track expiry and renewal of IDs and cards (pass…; NEED-234 Manage my tenancy
- occasional: NEED-207 Think through big life decisions (migrate or st…; NEED-029 Practise job and admission interviews, includin…

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-032 Manage a migration or study-abroad pipeline (pain 4); NEED-209 Find any personal document fast (pain 4).

**Common capabilities:** CAP-001 Conversational AI (25), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (25), CAP-026 Tasks and reminders (22), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (14), CAP-016 Document understanding [ABSENT] (14), CAP-052 Notifications and channels (13), CAP-006 Web search and research [ABSENT] (12).

**Specialised capabilities:** CAP-048 Device and session management (2/2), CAP-035 Background research [PROPOSED] (2/2), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-040 Phone-based sign-in (1/1).

**Packs:** targeted: PACK-05 Language learning, PACK-06 Career and job search, PACK-23 Migration and study abroad. Frequently referenced by its high needs: PACK-27 Personal development (11). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); scholar APIs (Crossref/OpenAlex unverified here); Iranian scholarly databases unverified (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-333: Auto-expire certain memory types.

**Sensitivity and safety:** 25 high needs with safety risk >= 3, 23 with privacy >= 4. Examples: NEED-040 Receive and manage foreign-currency or foreign-cl… (safety 4, privacy 4); NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4). Segment risks: Immigration/legal advice liability; sensitive documents (passport, transcripts); cross-border payment friction.

**Example Persian requests** (from need-prompts.csv):

- «پروازم کنسل شد، چطور پولش رو از علی‌بابا پس بگیرم؟» (NEED-122, persona: Traveler or study-abroad applicant)
- «ریز نمرات و مدرک زبانم رو برای اپلای آماده کن» (NEED-213, persona: migration applicant / graduate student)
- «این ایمیل از استاد دانشگاه آلمانه، ترجمه کن و پیشنهاد جواب بده» (NEED-009, persona: applicant)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- کشور و مقطع هدفت چیه؟
- آزمون زبانت چیه و چه نمره‌ای لازم داری؟
- مدارکت کجا هستن و چه چیزی کم داری؟
- ددلاین اصلی اپلای‌ت کیه؟

**First useful experience** [H]: A document checklist with deadlines for one target program, plus an SOP outline in English.

**Suggested home screen** [H]: Deadline timeline; document status; test plan; SOP drafts.

**Potential paid features** [H]: [H] Highest WTP in the ranking model (manual hypothesis, wtp_H=5); no evidence.

**Expected usage pattern:** Intense multi-month project, then falls away [H].

**Validation questions:**

- How many pay for application help today?
- Which step hurts most: tests, documents or SOP?
- Will they entrust passports to the app?
- Does IELTS suspension create demand for substitute guidance?

---

## IND-06: کارجو و تازه‌فارغ‌التحصیل / Job seeker and new graduate

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 12 (score 0.419, share of sensitivity draws in top 3: 0.0) · *High needs:* 63 (9 at score 4) · *Evidence mix of high needs:* A3 B20 C30 D10 · *of top 10:* A0 B2 C6 D2

**Description.** Job seeker or new graduate in search-apply-interview loops.

**Defining characteristics** (registry): CV, interview prep, skill gap, salary uncertainty. Operating pattern: Search-apply-interview loops. Common overlaps: IND-03,IND-11,IND-05.

**Typical Iranian context.** Youth unemployment autumn 1404: 15-24 21.5%, 18-35 15.9% (A, [V] news citing SCI). Jobvision claims ~4 M job-seeker members; one report says openings halved YoY in some fields (E, [S], care). Jobinja/Karjoo counts NOT FOUND.

**Existing apps used.** Jobvision (E, [S]).

**Top needs (score 4 first, then 3, by priority):**

- NEED-209 Find any personal document fast (P1, score 4, conf C)
- NEED-027 Build and tailor a CV and cover letter (Persian and English) to eac… (P1, score 4, conf B)
- NEED-207 Think through big life decisions (migrate or stay, change job, buy… (P2, score 4, conf C)
- NEED-028 Search for suitable jobs and track applications, follow-ups and dea… (P2, score 4, conf C)
- NEED-029 Practise job and admission interviews, including voice mock intervi… (P2, score 4, conf D)


**Frequency of high needs:** daily 15, weekly 19, monthly 13, seasonal 3, occasional 13.
- daily: NEED-337 Honest uncertainty; NEED-001 Be known without re-explaining
- weekly: NEED-028 Search for suitable jobs and track applications…; NEED-221 Choose safe connectivity tools and know what wo…
- monthly: NEED-209 Find any personal document fast; NEED-027 Build and tailor a CV and cover letter (Persian…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-207 Think through big life decisions (migrate or st…; NEED-029 Practise job and admission interviews, includin…

**Major pain points** (highest pain among high needs): NEED-209 Find any personal document fast (pain 4); NEED-207 Think through big life decisions (migrate or stay, chan… (pain 4); NEED-335 Know where my sensitive data goes and who can see it (pain 4).

**Common capabilities:** CAP-001 Conversational AI (28), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (27), CAP-026 Tasks and reminders (22), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (16), CAP-010 Summarisation (16), CAP-006 Web search and research [ABSENT] (15), CAP-016 Document understanding [ABSENT] (14).

**Specialised capabilities:** CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-008 Translation (7/8), CAP-063 Document vault with masking and expiring links [PROPOSED] (4/5), CAP-054 Verified and dated playbook knowledge base [PROPOSED] (8/12).

**Packs:** targeted: PACK-05 Language learning, PACK-06 Career and job search, PACK-27 Personal development. Frequently referenced by its high needs: PACK-24 Legal documents (9). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1).

**Automation opportunities:** NEED-209: Auto-filing from forwarded messages; NEED-027: One-click tailored variants per saved job.

**Sensitivity and safety:** 27 high needs with safety risk >= 3, 25 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4). Segment risks: Salary advice quality; CV data is personal; weak job-market data.

**Example Persian requests** (from need-prompts.csv):

- «رزومه‌م رو برای این آگهی کارشناس بازاریابی تنظیم کن» (NEED-027, persona: job seeker)
- «من دانشجوی ارشد عمران هستم و پایان‌نامه‌م درباره بتن خودتراکمه، همینو یادت بمونه برای همه سوال‌های بعدی» (NEED-001, persona: graduate student)
- «ایمیل رو فینگلیش نوشتم، درستش کن و فارسی/انگلیسی خوشگلش کن: 'salam, mikham ye reference letter begiram'» (NEED-003, persona: new graduate)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه شغل یا حوزه‌ای دنبالش هستی؟
- رزومه‌ات رو دارم؟ می‌تونی آپلودش کنی
- حداقل حقوق مورد انتظارت چقدره؟
- در چه شهری یا دورکار؟

**First useful experience** [H]: Rewrite the CV in Persian and English and prepare for the top five interview questions.

**Suggested home screen** [H]: Applications tracker; interview dates; CV versions; skill-gap list.

**Potential paid features** [H]: [H] Low WTP individually; episodic.

**Expected usage pattern:** Episodic, weekly bursts until employed [H].

**Validation questions:**

- Which step wastes most time?
- Do they use ChatGPT for CVs now?
- Would they pay per CV or monthly?
- Which job boards matter?

---

## IND-07: کارمند / Salaried employee

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 9 (score 0.435, share of sensitivity draws in top 3: 0.016) · *High needs:* 89 (25 at score 4) · *Evidence mix of high needs:* A5 B24 C41 D19 · *of top 10:* A0 B6 C4 D0

**Description.** Salaried employee in routine office work: meetings, email, reports, fixed monthly pay.

**Defining characteristics** (registry): Government or private office worker, fixed monthly pay. Operating pattern: Routine office work; meetings, email, reports. Common overlaps: IND-16,IND-17,IND-21.

**Typical Iranian context.** Employment 24.857 M, unemployment 7.8% autumn 1404 (A, [V] news). Household inflation 91% point-to-point Nov 2026, so budgeting pressure is acute (A/E, [S], series conflict). Segment-specific behaviour: NOT FOUND (segments.csv notes the band is too wide).

**Existing apps used.** ChatGPT; no other app evidence.

**Top needs (score 4 first, then 3, by priority):**

- NEED-005 Write the right message in the right tone (P0, score 4, conf B)
- NEED-020 Draft, edit and format work documents (P0, score 4, conf B)
- NEED-022 Turn chaotic inputs (messages, voice notes, emails, promises) into… (P0, score 4, conf C)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-033 Make the monthly budget work under high inflation (P1, score 4, conf B)


**Frequency of high needs:** daily 20, weekly 24, monthly 23, seasonal 5, occasional 17.
- daily: NEED-022 Turn chaotic inputs (messages, voice notes, ema…; NEED-200 Do not forget what I must do (reminders and tas…
- weekly: NEED-005 Write the right message in the right tone; NEED-020 Draft, edit and format work documents
- monthly: NEED-202 Never miss official and recurring deadlines (in…; NEED-219 Get unstuck when SMS codes, logins or e-governm…
- seasonal: NEED-234 Manage my tenancy; NEED-130 Rental agreement and tracking code (tenant and…
- occasional: NEED-232 Complete the rental contract and tracking-code…; NEED-228 Know exactly what to do now if my account is hi…

**Major pain points** (highest pain among high needs): NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-037 Manage debts, instalments, cheques and loans (pain 4); NEED-202 Never miss official and recurring deadlines (instalment… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (38), CAP-001 Conversational AI (34), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (31), CAP-010 Summarisation (23), CAP-052 Notifications and channels (21), CAP-016 Document understanding [ABSENT] (18), CAP-006 Web search and research [ABSENT] (16).

**Specialised capabilities:** CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-048 Device and session management (2/2), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-040 Phone-based sign-in (1/1).

**Packs:** targeted: PACK-06 Career and job search, PACK-07 Office productivity, PACK-14 Personal finance, PACK-19 Shopping and comparison, PACK-20 Fitness and nutrition, PACK-22 Travel, PACK-24 Legal documents, PACK-26 Property and housing. Frequently referenced by its high needs: PACK-27 Personal development (14), PACK-16 Household and family (13). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-020: Monthly report from saved notes.; NEED-022: Daily plan, overdue sweeps, recurring tasks (deterministic).

**Sensitivity and safety:** 31 high needs with safety risk >= 3, 32 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4); NEED-131 Basic legal rights Q&A (labour, consumer, family,… (safety 4, privacy 4). Segment risks: Confidential workplace data pasted into the app; thin profile.

**Example Persian requests** (from need-prompts.csv):

- «این لیست اسامی رو که ی و ک عربی داره یکدست کن» (NEED-023, persona: office worker)
- «یه نامه اداری برای مرخصی استحقاقی ۵ روزه بنویس برای مدیرم» (NEED-005, persona: employee)
- «از این یادداشت‌های پراکنده یه گزارش ماهانه رسمی بساز» (NEED-020, persona: employee)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- کارمند دولتی هستی یا شرکت خصوصی؟
- روزهای کاری و ساعت‌هات چطوره؟
- بیشتر چه نوع متن یا گزارشی می‌نویسی؟
- چه چیزی بیشتر وقتت رو می‌گیره؟

**First useful experience** [H]: Drafting and polishing a formal Persian letter or report; a morning task and reminder list.

**Suggested home screen** [H]: Today's tasks; meetings; monthly spending; pending paperwork.

**Potential paid features** [H]: [H] Moderate WTP; no evidence.

**Expected usage pattern:** Daily workdays [H].

**Validation questions:**

- What do employees ask AI at work?
- Is workplace data allowed on external services?
- What would they pay monthly?
- Which messenger do they use for work?

---

## IND-08: مدیر و صاحب کسب‌وکار کوچک / Manager and small-business owner

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 4 (score 0.445, share of sensitivity draws in top 3: 0.262) · *High needs:* 107 (35 at score 4) · *Evidence mix of high needs:* A4 B31 C47 D25 · *of top 10:* A0 B5 C5 D0

**Description.** Manager or small-business owner; the personal side of a person whose business side is covered by the Karbaft Business matrix.

**Defining characteristics** (registry): Owner or manager, time-poor, decision maker. Operating pattern: Runs people and money; bridge to Karbaft Business. Common overlaps: IND-07,IND-17.

**Typical Iranian context.** Instagram shops: >415k stores in 1400, ~1 M people earning directly (E, [S], 4+ years old). Business-side needs live in docs/roadmap Business Needs Matrix. Karbaft customers are the natural bridge (CLAUDE.md, hypothesis).

**Existing apps used.** Not supported beyond the above.

**Top needs (score 4 first, then 3, by priority):**

- NEED-005 Write the right message in the right tone (P0, score 4, conf B)
- NEED-020 Draft, edit and format work documents (P0, score 4, conf B)
- NEED-022 Turn chaotic inputs (messages, voice notes, emails, promises) into… (P0, score 4, conf C)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)


**Frequency of high needs:** daily 24, weekly 26, monthly 27, seasonal 8, occasional 22.
- daily: NEED-022 Turn chaotic inputs (messages, voice notes, ema…; NEED-200 Do not forget what I must do (reminders and tas…
- weekly: NEED-005 Write the right message in the right tone; NEED-020 Draft, edit and format work documents
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-202 Never miss official and recurring deadlines (in…
- seasonal: NEED-126 Personal tax declaration, deadlines and rental…; NEED-130 Rental agreement and tracking code (tenant and…
- occasional: NEED-228 Know exactly what to do now if my account is hi…; NEED-129 Understanding a contract in plain language befo…

**Major pain points** (highest pain among high needs): NEED-037 Manage debts, instalments, cheques and loans (pain 4); NEED-202 Never miss official and recurring deadlines (instalment… (pain 4); NEED-212 Understand an official, legal or medical document in pl… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (50), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (38), CAP-001 Conversational AI (37), CAP-052 Notifications and channels (27), CAP-010 Summarisation (25), CAP-016 Document understanding [ABSENT] (22), CAP-009 Writing and rewriting (20).

**Specialised capabilities:** CAP-033 Personalised daily briefing [ABSENT] (4/4), CAP-045 Data export (3/3), CAP-046 Data deletion (3/3), CAP-057 Price and rate feed with alerts [PROPOSED] (3/3), CAP-048 Device and session management (2/2).

**Packs:** targeted: PACK-07 Office productivity, PACK-08 Management, PACK-31 Small business bridge. Frequently referenced by its high needs: PACK-14 Personal finance (22), PACK-16 Household and family (15), PACK-24 Legal documents (14). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Memory entries, usage/audit log; Language/register preference, user writing samples (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-020: Monthly report from saved notes.; NEED-022: Daily plan, overdue sweeps, recurring tasks (deterministic).

**Sensitivity and safety:** 38 high needs with safety risk >= 3, 39 with privacy >= 4. Examples: NEED-038 Understand investing basics and market claims saf… (safety 4, privacy 4); NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-124 Sana (judicial e-notification) (safety 4, privacy 4). Segment risks: Overlap with Business matrix; mixing personal and business data; heavy sensitive data.

**Example Persian requests** (from need-prompts.csv):

- «قسط وام ماشین هر ماه ۱۵ام سررسید می‌شه، یادآوری کن» (NEED-202, persona: employee / small-business owner)
- «به مشتری ترکیه‌ای بگو قیمت تا آخر ماه معتبره» (NEED-009, persona: small business owner)
- «هر شنبه صبح بهم بگو این هفته چه چیزایی باید تموم بشه» (NEED-022, persona: manager)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- کسب‌وکارت چیه و چند نفر کار می‌کنن؟
- از کدوم سامانه‌ها برای فروش یا حساب استفاده می‌کنی؟
- چه کارهایی رو دوست داری به دستیار بسپاری؟
- شخصی و کاری رو جدا نگه دارم؟

**First useful experience** [H]: A single morning briefing joining personal agenda and business alerts.

**Suggested home screen** [H]: Cash and invoices due; today's decisions; personal calendar; customer messages.

**Potential paid features** [H]: [H] Bundled with a Karbaft Business plan; no evidence.

**Expected usage pattern:** Daily, short high-frequency sessions [H].

**Validation questions:**

- Do existing Karbaft owners want a personal assistant too?
- Where is the boundary between the two matrices?
- What are they ready to delegate?
- Is voice or chat preferred?

---

## IND-09: متخصص فنی (برنامه‌نویس، مهندس) / Technical professional (developer, engineer)

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 10 (score 0.423, share of sensitivity draws in top 3: 0.001) · *High needs:* 86 (18 at score 4) · *Evidence mix of high needs:* A5 B27 C38 D16 · *of top 10:* A1 B7 C2 D0

**Description.** Technical professional (developer, engineer) using AI for code, debugging and docs.

**Defining characteristics** (registry): Developer, civil/mechanical/electrical engineer, surveyor. Operating pattern: Project-based technical work; documentation and code. Common overlaps: IND-11,IND-05.

**Typical Iranian context.** ISPA lists programming among AI uses (E, [V]) but no segment share. Iranian-specific tooling data: NOT FOUND. Thin profile.

**Existing apps used.** ChatGPT, resellers such as GapGPT and AvalAI (B, [S]).

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)
- NEED-217 Ask my own life memory (P1, score 4, conf C)


**Frequency of high needs:** daily 20, weekly 21, monthly 23, seasonal 4, occasional 18.
- daily: NEED-010 Get a trustworthy, current, sourced answer to a…; NEED-215 Capture notes and ideas and find them later
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-217 Ask my own life memory
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-336 Export and delete all my data and account; NEED-229 Manage passwords and two-factor safely

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-327 Keep a useful assistant when only the national network… (pain 4); NEED-337 Honest uncertainty (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (35), CAP-001 Conversational AI (34), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (30), CAP-016 Document understanding [ABSENT] (19), CAP-010 Summarisation (19), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (18), CAP-006 Web search and research [ABSENT] (14).

**Specialised capabilities:** CAP-005 Model choice and automatic routing (5/5), CAP-063 Document vault with masking and expiring links [PROPOSED] (5/5), CAP-045 Data export (3/3), CAP-046 Data deletion (3/3), CAP-034 Context-aware suggestions [ABSENT] (3/3).

**Packs:** targeted: PACK-09 Programming, PACK-10 Engineering and surveying, PACK-11 Design, PACK-32 Personal application builder. Frequently referenced by its high needs: PACK-27 Personal development (14), PACK-14 Personal finance (12), PACK-24 Legal documents (10). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Memory entries, usage/audit log; Source texts, personal glossary.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1); device SMS access (native app; permission); no bank API assumed (official_api unverified) (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-333: Auto-expire certain memory types.

**Sensitivity and safety:** 30 high needs with safety risk >= 3, 31 with privacy >= 4. Examples: NEED-040 Receive and manage foreign-currency or foreign-cl… (safety 4, privacy 4); NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4). Segment risks: Least differentiated; dominated by foreign tools; code/IP leakage.

**Example Persian requests** (from need-prompts.csv):

- «وقتی اینترنت بین‌الملل قطعه چه کارهایی می‌شه انجام داد؟» (NEED-221, persona: technical professional / freelancer)
- «احراز هویت دو مرحله‌ای رو برای حسابم چطور فعال کنم؟» (NEED-229, persona: employee / technical professional)
- «می‌خوام یه نسخه از همه داده‌هام دانلود کنم» (NEED-002, persona: technical user)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- با چه زبان‌ها و ابزارهایی کار می‌کنی؟
- بیشتر برای کد می‌خوای یا مستندات؟
- به مدل‌های خارجی دسترسی داری؟

**First useful experience** [H]: Explain an error or review a snippet in Persian with correct technical terms kept in English.

**Suggested home screen** [H]: Open tasks; saved snippets; learning list.

**Potential paid features** [H]: [H] Early adopter; pays resellers today [S]; differentiation low.

**Expected usage pattern:** Daily, heavy [H].

**Validation questions:**

- Why would they switch from their current tool?
- Does Persian matter for them?
- Local-model need during cutoffs?

---

## IND-10: متخصص دارای مجوز (پزشک، وکیل، حسابدار، معمار…) / Licensed professional (doctor, lawyer, accountant, architect)

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 17 (score 0.373, share of sensitivity draws in top 3: 0.0) · *High needs:* 83 (21 at score 4) · *Evidence mix of high needs:* A4 B27 C35 D17 · *of top 10:* A1 B5 C4 D0

**Description.** Licensed professional (doctor, lawyer, accountant, architect) with client-bound work and regulated duties.

**Defining characteristics** (registry): Regulated profession, high liability, paperwork heavy. Operating pattern: Client/patient work + continuing learning + admin. Common overlaps: IND-08,IND-04.

**Typical Iranian context.** No segment-level evidence found in A-E. Legal/regulatory limits on AI for professions: NOT FOUND (D, needs a lawyer). Sana e-notification is a lawyer-relevant portal (E, [S]).

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-337 Honest uncertainty (P0, score 4, conf A)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)


**Frequency of high needs:** daily 18, weekly 19, monthly 22, seasonal 7, occasional 17.
- daily: NEED-337 Honest uncertainty; NEED-200 Do not forget what I must do (reminders and tas…
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-227 Check whether a message, link or call is a scam
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-039 Handle personal tax basics; NEED-126 Personal tax declaration, deadlines and rental…
- occasional: NEED-228 Know exactly what to do now if my account is hi…; NEED-124 Sana (judicial e-notification)

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-337 Honest uncertainty (pain 4); NEED-202 Never miss official and recurring deadlines (instalment… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (35), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (33), CAP-001 Conversational AI (30), CAP-016 Document understanding [ABSENT] (24), CAP-010 Summarisation (20), CAP-009 Writing and rewriting (16), CAP-052 Notifications and channels (15).

**Specialised capabilities:** CAP-045 Data export (3/3), CAP-046 Data deletion (3/3), CAP-048 Device and session management (2/2), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1).

**Packs:** targeted: PACK-10 Engineering and surveying. Frequently referenced by its high needs: PACK-14 Personal finance (15), PACK-24 Legal documents (13), PACK-27 Personal development (12). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Memory entries, usage/audit log; Language/register preference, user writing samples (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks

**Sensitivity and safety:** 33 high needs with safety risk >= 3, 34 with privacy >= 4. Examples: NEED-025 Licensed professionals (safety 4, privacy 4); NEED-038 Understand investing basics and market claims saf… (safety 4, privacy 4); NEED-124 Sana (judicial e-notification) (safety 4, privacy 4). Segment risks: Professional liability; client confidentiality; clinical/legal safety lines; D-confidence on most needs.

**Example Persian requests** (from need-prompts.csv):

- «وقتی اینترنت بین‌الملل قطعه چه کارهایی می‌شه انجام داد؟» (NEED-221, persona: technical professional / freelancer)
- «احراز هویت دو مرحله‌ای رو برای حسابم چطور فعال کنم؟» (NEED-229, persona: employee / technical professional)
- «فرمولی بده که جمع فروش هر ماه جلالی رو از این ستون تاریخ در بیاره» (NEED-023, persona: accountant)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- تخصص و نوع کارت چیه؟
- چه چیزهایی نباید خارج از سیستم محلی بره؟
- چه قالب‌های نوشتاری رو زیاد می‌نویسی؟

**First useful experience** [H]: Draft and format routine professional documents locally, with redaction on.

**Suggested home screen** [H]: Appointments; case/client deadlines; document drafts.

**Potential paid features** [H]: [H] Highest per-seat WTP possible; no evidence.

**Expected usage pattern:** Daily, work hours [H].

**Validation questions:**

- Which tasks are safe to automate?
- Is on-prem local model required?
- Regulator view on AI use?

---

## IND-11: فریلنسر و دورکار / Freelancer and remote worker

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 8 (score 0.436, share of sensitivity draws in top 3: 0.002) · *High needs:* 107 (27 at score 4) · *Evidence mix of high needs:* A4 B34 C50 D19 · *of top 10:* A1 B5 C4 D0

**Description.** Freelancer or remote worker selling services to local or foreign clients.

**Defining characteristics** (registry): Invoicing, proposals, payment friction, time tracking. Operating pattern: Variable income, multiple clients, often foreign. Common overlaps: IND-09,IND-12,IND-06.

**Typical Iranian context.** Ponisha ~1 M users (1402), +221% Gen-Z intake, 14.12% under 18 (E, [S]). Obstacle is receiving money from abroad (PayPal/Payoneer/Stripe blocked), not finding work (E, [S], commercial bias).

**Existing apps used.** Ponisha; Karlancer count NOT FOUND (E).

**Top needs (score 4 first, then 3, by priority):**

- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-022 Turn chaotic inputs (messages, voice notes, emails, promises) into… (P0, score 4, conf C)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)
- NEED-033 Make the monthly budget work under high inflation (P1, score 4, conf B)


**Frequency of high needs:** daily 22, weekly 30, monthly 26, seasonal 7, occasional 22.
- daily: NEED-010 Get a trustworthy, current, sourced answer to a…; NEED-022 Turn chaotic inputs (messages, voice notes, ema…
- weekly: NEED-033 Make the monthly budget work under high inflati…; NEED-227 Check whether a message, link or call is a scam
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-202 Never miss official and recurring deadlines (in…
- seasonal: NEED-039 Handle personal tax basics; NEED-126 Personal tax declaration, deadlines and rental…
- occasional: NEED-228 Know exactly what to do now if my account is hi…; NEED-129 Understanding a contract in plain language befo…

**Major pain points** (highest pain among high needs): NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-202 Never miss official and recurring deadlines (instalment… (pain 4); NEED-212 Understand an official, legal or medical document in pl… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (46), CAP-001 Conversational AI (38), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (38), CAP-010 Summarisation (24), CAP-016 Document understanding [ABSENT] (23), CAP-018 Spreadsheet analysis [ABSENT] (21), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (19).

**Specialised capabilities:** CAP-005 Model choice and automatic routing (5/5), CAP-063 Document vault with masking and expiring links [PROPOSED] (5/5), CAP-037 Personal agents with approval (3/3), CAP-048 Device and session management (2/2), CAP-039 Personal automations [ABSENT] (2/2).

**Packs:** targeted: PACK-12 Content creation and social media, PACK-13 Freelancing. Frequently referenced by its high needs: PACK-14 Personal finance (22), PACK-27 Personal development (15), PACK-24 Legal documents (14). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1).

**Automation opportunities:** NEED-022: Daily plan, overdue sweeps, recurring tasks (deterministic).; NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks

**Sensitivity and safety:** 38 high needs with safety risk >= 3, 37 with privacy >= 4. Examples: NEED-040 Receive and manage foreign-currency or foreign-cl… (safety 4, privacy 4); NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-045 Emotional support and wellbeing (safety 4, privacy 4). Segment risks: Payment-rail restrictions; overlap with Business bridge.

**Example Persian requests** (from need-prompts.csv):

- «یادم بنداز سه روز بعد از ارسال پیشنهاد به این کارفرما پیگیری کنم» (NEED-300, persona: freelancer)
- «یه فاکتور رسمی برای این کار بساز، شمارهٔ فاکتور رو از ۱۰۲ شروع کن» (NEED-302, persona: freelancer)
- «فریلنسرم و درآمدم ۴۰۰ میلیون بوده، اظهارنامه چطور می‌شه؟» (NEED-039, persona: freelancer)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه خدمتی می‌فروشی؟
- مشتری‌هات ایرانی‌ان یا خارجی؟
- پول رو از چه راهی می‌گیری؟
- چه چیزی بیشتر وقتت رو می‌گیره: پیشنهاد، پیگیری، فاکتور؟

**First useful experience** [H]: Write a proposal or client reply in the right register, plus an invoice draft.

**Suggested home screen** [H]: Active projects; invoices unpaid; this month's income; follow-ups.

**Potential paid features** [H]: [H] Early-adopter; evidence thin.

**Expected usage pattern:** Daily, project-driven [H].

**Validation questions:**

- How do they get paid and track it?
- Which writing tasks are worth paying for?
- Do they want tax help?

---

## IND-12: تولیدکنندهٔ محتوا و فروشندهٔ آنلاین / Content creator and online seller

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 1 (score 0.51, share of sensitivity draws in top 3: 1.0) · *High needs:* 98 (16 at score 4) · *Evidence mix of high needs:* A4 B26 C46 D22 · *of top 10:* A0 B3 C6 D1

**Description.** Content creator and online seller (Instagram/Telegram-style shop); an individual operating as a micro-business. Ranked 1 in the model, but the ranking is hypothesis-heavy.

**Defining characteristics** (registry): Instagram/Telegram/Bale shop or channel, catalogue, DMs. Operating pattern: Daily posting, replies, orders via social/messengers. Common overlaps: IND-11,IND-08.

**Typical Iranian context.** Instagram shops >415k (1400), ~1 M earning directly; Enamad cannot be issued to a bare page (E, [S], 2022 data). Photo/video editing is 38.7% of AI users (E, [S], ISPA Jun 2026). Overlaps Karbaft shop module (analysis_summary).

**Existing apps used.** Instagram (blocked, reached by VPN; A, [S]); Bale/Eitaa/Rubika.

**Top needs (score 4 first, then 3, by priority):**

- NEED-202 Never miss official and recurring deadlines (instalments, insurance… (P1, score 4, conf C)
- NEED-227 Check whether a message, link or call is a scam (P1, score 4, conf B)
- NEED-304 Sell products or services via social channels (listings, captions,… (P1, score 4, conf C)
- NEED-135 Writing Persian social posts, captions and hashtags (P1, score 4, conf B)
- NEED-228 Know exactly what to do now if my account is hijacked or I was defr… (P2, score 4, conf C)


**Frequency of high needs:** daily 21, weekly 25, monthly 23, seasonal 6, occasional 23.
- daily: NEED-304 Sell products or services via social channels (…; NEED-135 Writing Persian social posts, captions and hash…
- weekly: NEED-227 Check whether a message, link or call is a scam; NEED-138 Product listings and catalogue text for small o…
- monthly: NEED-202 Never miss official and recurring deadlines (in…; NEED-303 Price my work and renew rates under high inflat…
- seasonal: NEED-210 Track expiry and renewal of IDs and cards (pass…; NEED-039 Handle personal tax basics
- occasional: NEED-228 Know exactly what to do now if my account is hi…; NEED-134 Understanding cheque, promissory note and guara…

**Major pain points** (highest pain among high needs): NEED-202 Never miss official and recurring deadlines (instalment… (pain 4); NEED-227 Check whether a message, link or call is a scam (pain 4); NEED-228 Know exactly what to do now if my account is hijacked o… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (40), CAP-001 Conversational AI (37), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (35), CAP-052 Notifications and channels (22), CAP-010 Summarisation (22), CAP-016 Document understanding [ABSENT] (20), CAP-018 Spreadsheet analysis [ABSENT] (18).

**Specialised capabilities:** CAP-056 Deterministic calculators and ledgers [PROPOSED] (8/8), CAP-033 Personalised daily briefing [ABSENT] (4/4), CAP-048 Device and session management (2/2), CAP-039 Personal automations [ABSENT] (2/2), CAP-015 Image generation [ABSENT] (1/1).

**Packs:** targeted: PACK-11 Design, PACK-12 Content creation and social media, PACK-31 Small business bridge. Frequently referenced by its high needs: PACK-14 Personal finance (21), PACK-27 Personal development (14), PACK-16 Household and family (14). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-202: Auto-create obligations from forwarded SMS; escalating nudges; NEED-227: Optional forward-to-check bot flow

**Sensitivity and safety:** 35 high needs with safety risk >= 3, 34 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-124 Sana (judicial e-notification) (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4). Segment risks: Platform filtering; overlap with Business matrix; brand/legal claims in generated content.

**Example Persian requests** (from need-prompts.csv):

- «یه کپشن کوتاه و جذاب برای پست معرفی کیف چرم دستساز بنویس» (NEED-135, persona: Instagram/Bale content creator or seller)
- «برای این مانتوی کتان یه کپشن جذاب اینستاگرام بنویس، قیمت ۸۹۰ هزار تومان» (NEED-304, persona: instagram seller)
- «برای این مانتوی کتان یه توضیح فروش جذاب با اندازه و رنگ بنویس» (NEED-138, persona: Home-based Instagram seller)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چی می‌فروشی یا چه محتوایی تولید می‌کنی؟
- کجا می‌فروشی: اینستاگرام، تلگرام، بله، سایت؟
- کپشن و پست رو چند وقت یک‌بار می‌نویسی؟
- موجودی و قیمت‌هات رو کجا نگه می‌داری؟

**First useful experience** [H]: Generate a Persian caption and product description from a product photo/name, plus a price calculation.

**Suggested home screen** [H]: Posts calendar; orders to follow up; stock; content ideas.

**Potential paid features** [H]: [H] High WTP hypothesis (wtp_H=4); no price evidence.

**Expected usage pattern:** Daily, many short sessions [H].

**Validation questions:**

- How many sell via messengers vs sites?
- Which content tasks cost most time?
- Do they accept Bale as the channel?
- Boundary with Karbaft shop?

---

## IND-13: معلم و مدرس / Teacher and tutor

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 19 (score 0.356, share of sensitivity draws in top 3: 0.0) · *High needs:* 61 (6 at score 4) · *Evidence mix of high needs:* A5 B19 C29 D8 · *of top 10:* A2 B2 C4 D2

**Description.** Teacher or tutor preparing lessons, exams and feedback.

**Defining characteristics** (registry): School teacher or private tutor, content producer. Operating pattern: Lesson prep, grading, parent contact. Common overlaps: IND-17,IND-04.

**Typical Iranian context.** No segment-level evidence found. Shad/Madreseh APIs unverified (C). Thin profile.

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-201 One view of my day and week with Jalali calendar and Iranian holida… (P1, score 4, conf C)
- NEED-215 Capture notes and ideas and find them later (P1, score 4, conf C)
- NEED-019 Teacher workload (P2, score 4, conf D)
- NEED-223 Keep up with overloaded group chats (family, class, work, building) (P2, score 4, conf C)
- NEED-118 Planning my daily route and commute (P2, score 4, conf A)


**Frequency of high needs:** daily 18, weekly 23, monthly 12, seasonal 4, occasional 4.
- daily: NEED-201 One view of my day and week with Jalali calenda…; NEED-215 Capture notes and ideas and find them later
- weekly: NEED-019 Teacher workload; NEED-226 Run a community group, class, building or neigh…
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-327 Keep a useful assistant when only the national…; NEED-228 Know exactly what to do now if my account is hi…

**Major pain points** (highest pain among high needs): NEED-327 Keep a useful assistant when only the national network… (pain 4); NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-337 Honest uncertainty (pain 4).

**Common capabilities:** CAP-001 Conversational AI (25), CAP-026 Tasks and reminders (24), CAP-052 Notifications and channels (16), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (16), CAP-009 Writing and rewriting (13), CAP-010 Summarisation (12), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (9).

**Specialised capabilities:** CAP-062 Verified Persian poetry corpus [PROPOSED] (2/2), CAP-015 Image generation [ABSENT] (1/1), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-005 Model choice and automatic routing (4/5).

**Packs:** targeted: none lists this segment as a target. Frequently referenced by its high needs: PACK-16 Household and family (10), PACK-27 Personal development (9), PACK-14 Personal finance (8). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-201: Daily briefing push; conflict detection; NEED-215: Auto-capture from forwarded messages

**Sensitivity and safety:** 16 high needs with safety risk >= 3, 18 with privacy >= 4. Examples: NEED-107 Keeping my children safe online and managing scre… (safety 4, privacy 4); NEED-206 A private place to reflect, journal and be heard (safety 4, privacy 4); NEED-228 Know exactly what to do now if my account is hija… (safety 4, privacy 4). Segment risks: Student data; accuracy of generated problems.

**Example Persian requests** (from need-prompts.csv):

- «طرح درس ۴۵ دقیقه‌ای برای فصل ۳ علوم پنجم بنویس» (NEED-019, persona: teacher)
- «گروه خانوادگی رو خلاصه کن، چه کاری از من می‌خوان؟» (NEED-223, persona: parent / teacher / student)
- «پسرم کلاس پنجمه، کسر رو چطوری بهش یاد بدم که حفظ نکنه؟» (NEED-103, persona: Mother of a primary-school child)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه درسی و برای چه پایه‌ای تدریس می‌کنی؟
- بیشتر چه چیزی آماده می‌کنی: سوال، طرح درس، بازخورد؟
- کلاس حضوری یا آنلاین؟

**First useful experience** [H]: Generate a worksheet and an answer key for a given lesson.

**Suggested home screen** [H]: Class schedule; lesson drafts; question bank; student follow-ups.

**Potential paid features** [H]: [H] Low-moderate; no evidence.

**Expected usage pattern:** Weekly planning, daily prep [H].

**Validation questions:**

- Which prep task takes most time?
- Do they use Shad?
- Would schools pay?

---

## IND-14: اهل حرفه و خدمات میدانی / Tradesperson and field worker

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 21 (score 0.291, share of sensitivity draws in top 3: 0.0) · *High needs:* 49 (10 at score 4) · *Evidence mix of high needs:* A3 B12 C22 D12 · *of top 10:* A1 B1 C3 D5

**Description.** Tradesperson or field worker (electrician, mechanic, driver) who works mostly on-site and from the phone.

**Defining characteristics** (registry): Skilled trades, drivers, delivery; low desk time; voice-first. Operating pattern: Jobs on site; estimates, scheduling, cash payments. Common overlaps: IND-08,IND-16.

**Typical Iranian context.** No segment-level evidence found. Voice and low-literacy interaction is hypothesised (NEED-004, D). Thin profile.

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-338 Natural Persian register (P0, score 4, conf B)
- NEED-004 Voice-first, large-type, low-literacy interaction for people who ca… (P1, score 4, conf D)
- NEED-120 Vehicle paperwork reminders (P1, score 4, conf C)
- NEED-303 Price my work and renew rates under high inflation (P2, score 4, conf C)
- NEED-220 Step-by-step help using apps and online services I do not fully und… (P2, score 4, conf C)


**Frequency of high needs:** daily 15, weekly 7, monthly 10, seasonal 4, occasional 13.
- daily: NEED-338 Natural Persian register; NEED-004 Voice-first, large-type, low-literacy interacti…
- weekly: NEED-220 Step-by-step help using apps and online service…; NEED-334 Transparent costs and spending caps in toman
- monthly: NEED-120 Vehicle paperwork reminders; NEED-303 Price my work and renew rates under high inflat…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-134 Understanding cheque, promissory note and guara…; NEED-232 Complete the rental contract and tracking-code…

**Major pain points** (highest pain among high needs): NEED-303 Price my work and renew rates under high inflation (pain 4); NEED-134 Understanding cheque, promissory note and guarantor ris… (pain 4); NEED-033 Make the monthly budget work under high inflation (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (29), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (22), CAP-001 Conversational AI (21), CAP-010 Summarisation (14), CAP-052 Notifications and channels (12), CAP-016 Document understanding [ABSENT] (10), CAP-009 Writing and rewriting (9).

**Specialised capabilities:** CAP-003 Cancel and resume generation [ABSENT] (1/1), CAP-042 Subscriptions and plans (1/1), CAP-053 Obligation and deadline ledger [PROPOSED] (7/9), CAP-054 Verified and dated playbook knowledge base [PROPOSED] (9/12), CAP-041 Wallet and top-up (2/3).

**Packs:** targeted: PACK-31 Small business bridge. Frequently referenced by its high needs: PACK-14 Personal finance (10), PACK-24 Legal documents (9), PACK-16 Household and family (8). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Language/register preference, user writing samples (optional); Voice recordings (ephemeral), accessibility preference; Customer names/phones, job details, prices.

**Integrations (as stated in needs.csv, with official-API status from research C):** zibal payment (in use, official_api read), bale-bot, SMS (Kavenegar yes) (1); paziresh24: official_api unverified (community index only); 115 phone link (1); Torob (no official API), Digikala (unverified), Emalls (unverified): user pastes links; web search provider ab (1).

**Automation opportunities:** NEED-004: Read-aloud of reminders and daily brief.; NEED-120: Reminders 30/7/1 days before expiry.

**Sensitivity and safety:** 22 high needs with safety risk >= 3, 18 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4). Segment risks: Voice stack absent in Karbaft; D-confidence needs.

**Example Persian requests** (from need-prompts.csv):

- «بیمه شخص ثالث ماشینم ۱۵ آبان تموم میشه، یک هفته قبلش یادم بنداز» (NEED-120, persona: Car owner / delivery driver)
- «هزینه‌هام این ماه بالا رفته، قیمت خدماتم رو چقدر ببرم بالا که مشتری نره؟» (NEED-303, persona: tradesperson)
- «امروز برای آقای رضایی کولر رو تعمیر کردم، ۲ میلیون و ۳۰۰، هزار تومان نقد داد» (NEED-306, persona: AC technician (voice))

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه کاری می‌کنی؟
- بیشتر مشتری‌هات از کجا میان؟
- ترجیح می‌دی صدا بفرستی یا تایپ کنی؟

**First useful experience** [H]: Voice note to a quote or invoice for a customer.

**Suggested home screen** [H]: Today's jobs; unpaid customers; materials list; quick calculators.

**Potential paid features** [H]: [H] Low; episodic.

**Expected usage pattern:** Short, field-based, daily [H].

**Validation questions:**

- How do they quote and invoice today?
- Is Persian voice accurate enough?
- Who pays for the app?

---

## IND-15: کشاورز و ساکن روستا / Farmer and rural resident

*Group:* work · *Registry evidence:* hypothesis · *Rank:* 23 (score 0.163, share of sensitivity draws in top 3: 0.0) · *High needs:* 35 (3 at score 4) · *Evidence mix of high needs:* A1 B9 C12 D13 · *of top 10:* A1 B6 C3 D0

**Description.** Farmer or rural resident, with low connectivity and low AI familiarity. Least prioritised segment in the model.

**Defining characteristics** (registry): Rural, limited bandwidth, local language. Operating pattern: Seasonal cycles; weather, prices, intermittent connectivity. Common overlaps: IND-14,IND-20.

**Typical Iranian context.** Villages 21.8% of population (A, [V], DataReportal); AI use 12.4% in villages vs 43.7% in provincial centres (A/E, ISPA Sep 2025, [V]). Agricultural needs: NOT FOUND.

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-338 Natural Persian register (P0, score 4, conf B)
- NEED-331 Low-bandwidth, data-cost-aware mode (P1, score 4, conf C)
- NEED-220 Step-by-step help using apps and online services I do not fully und… (P2, score 4, conf C)
- NEED-003 Be understood and answered in my own register (P0, score 3, conf B)
- NEED-309 Jalali calendar with official holidays and religious/national occas… (P0, score 3, conf B)


**Frequency of high needs:** daily 8, weekly 7, monthly 8, seasonal 1, occasional 11.
- daily: NEED-338 Natural Persian register; NEED-331 Low-bandwidth, data-cost-aware mode
- weekly: NEED-220 Step-by-step help using apps and online service…; NEED-334 Transparent costs and spending caps in toman
- monthly: NEED-041 Understand a symptom or health worry and decide…; NEED-202 Never miss official and recurring deadlines (in…
- seasonal: NEED-224 Plan and coordinate gatherings and family cerem…
- occasional: NEED-328 Offline emergency kit; NEED-329 Calm, reliable emergency guidance (earthquake,…

**Major pain points** (highest pain among high needs): NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-041 Understand a symptom or health worry and decide when an… (pain 4); NEED-113 Price comparison and 'buy now or wait' under inflation (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (20), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (14), CAP-001 Conversational AI (14), CAP-052 Notifications and channels (11), CAP-010 Summarisation (9), CAP-018 Spreadsheet analysis [ABSENT] (7), CAP-009 Writing and rewriting (6).

**Specialised capabilities:** CAP-003 Cancel and resume generation [ABSENT] (1/1), CAP-042 Subscriptions and plans (1/1), CAP-055 Check-in timer and SOS [PROPOSED] (2/3), CAP-054 Verified and dated playbook knowledge base [PROPOSED] (7/12), CAP-013 Natural voice conversation [ABSENT] (2/4).

**Packs:** targeted: none lists this segment as a target. Frequently referenced by its high needs: PACK-14 Personal finance (7), PACK-16 Household and family (6), PACK-35 Elder and patient care (5). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Language/register preference, user writing samples (optional); Voice recordings (ephemeral), accessibility preference; Income, expenses, goals, debts (very sensitive).

**Integrations (as stated in needs.csv, with official-API status from research C):** paziresh24: official_api unverified (community index only); 115 phone link (1); Torob (no official API), Digikala (unverified), Emalls (unverified): user pastes links; web search provider ab (1); Police+10, bimeh.com (official_api unverified; user does the portal step) (1).

**Automation opportunities:** NEED-331: Auto-switch to lite mode when connection is slow.; NEED-003: Auto-detect language per message; remember preferred register.

**Sensitivity and safety:** 14 high needs with safety risk >= 3, 9 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-131 Basic legal rights Q&A (labour, consumer, family,… (safety 4, privacy 4); NEED-134 Understanding cheque, promissory note and guarant… (safety 4, privacy 4). Segment risks: Connectivity; literacy; no data; D-confidence on most needs.

**Example Persian requests** (from need-prompts.csv):

- «بدون عکس و فقط متن» (NEED-331, persona: rural user)
- «این متن رو ساده‌تر و دوستانه‌تر بنویس» (NEED-338, persona: general user)
- «این پیامو بنویس مثل آدم عادی، نه مثل کتاب» (NEED-003, persona: any)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- در چه منطقه‌ای هستی؟
- چه محصولی یا دامی داری؟
- ترجیح می‌دی صدا یا نوشته؟

**First useful experience** [H]: Weather/season reminders and a simple Q&A by voice.

**Suggested home screen** [H]: Seasonal task list; prices; weather.

**Potential paid features** [H]: [H] Very low.

**Expected usage pattern:** Unknown.

**Validation questions:**

- Is this segment reachable at all?
- What do they already ask others for?
- Does a Bale bot reach them?

---

## IND-16: مدیر خانه و خانوار / Household manager

*Group:* home · *Registry evidence:* hypothesis · *Rank:* 15 (score 0.392, share of sensitivity draws in top 3: 0.0) · *High needs:* 107 (46 at score 4) · *Evidence mix of high needs:* A5 B24 C51 D27 · *of top 10:* A0 B5 C5 D0

**Description.** Household manager running the budget, groceries, bills and family paperwork.

**Defining characteristics** (registry): Homemaker or whoever runs the household. Operating pattern: Daily household: meals, shopping, bills, schedules. Common overlaps: IND-17,IND-18,IND-19.

**Typical Iranian context.** Food inflation ~66-72% in 1404 (E, [S], sources inconsistent); housing ~42% of the household basket (A, [S], 2023-24). Snapp Food >26 M users (A, [V] company-reported), quick-commerce replacing grocery trips (E, [S]). Budgeting apps exist: Fintoo, Neo, Ghollak (E, [S]).

**Existing apps used.** Snapp Food, budgeting apps above.

**Top needs (score 4 first, then 3, by priority):**

- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-309 Jalali calendar with official holidays and religious/national occas… (P0, score 4, conf B)
- NEED-338 Natural Persian register (P0, score 4, conf B)
- NEED-033 Make the monthly budget work under high inflation (P1, score 4, conf B)
- NEED-037 Manage debts, instalments, cheques and loans (P1, score 4, conf C)


**Frequency of high needs:** daily 27, weekly 24, monthly 25, seasonal 7, occasional 24.
- daily: NEED-200 Do not forget what I must do (reminders and tas…; NEED-309 Jalali calendar with official holidays and reli…
- weekly: NEED-033 Make the monthly budget work under high inflati…; NEED-037 Manage debts, instalments, cheques and loans
- monthly: NEED-041 Understand a symptom or health worry and decide…; NEED-202 Never miss official and recurring deadlines (in…
- seasonal: NEED-210 Track expiry and renewal of IDs and cards (pass…; NEED-224 Plan and coordinate gatherings and family cerem…
- occasional: NEED-232 Complete the rental contract and tracking-code…; NEED-328 Offline emergency kit

**Major pain points** (highest pain among high needs): NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-037 Manage debts, instalments, cheques and loans (pain 4); NEED-041 Understand a symptom or health worry and decide when an… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (54), CAP-001 Conversational AI (49), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (46), CAP-052 Notifications and channels (28), CAP-010 Summarisation (23), CAP-016 Document understanding [ABSENT] (19), CAP-006 Web search and research [ABSENT] (18).

**Specialised capabilities:** CAP-033 Personalised daily briefing [ABSENT] (4/4), CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-055 Check-in timer and SOS [PROPOSED] (3/3), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1).

**Packs:** targeted: PACK-14 Personal finance, PACK-16 Household and family, PACK-18 Cooking and meal planning, PACK-19 Shopping and comparison, PACK-21 Health organisation, PACK-24 Legal documents. Frequently referenced by its high needs: PACK-27 Personal development (14). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Contact names, relationships, dates, gift history (third-party persona.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1); device SMS access (native app; permission); no bank API assumed (official_api unverified) (1).

**Automation opportunities:** NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks; NEED-309: Auto-adjust reminders around holidays; yearly refresh of table.

**Sensitivity and safety:** 46 high needs with safety risk >= 3, 39 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-043 Understand lab results, prescriptions and drugs,… (safety 4, privacy 4); NEED-044 Take medication on time (safety 4, privacy 4). Segment risks: Financial data; inflation makes estimates stale; cooking/meal-plan evidence NOT FOUND (E).

**Example Persian requests** (from need-prompts.csv):

- «خرج این ماهم از بودجه‌م ۱۲٪ بیشتره، کجا زدم بالا؟» (NEED-033, persona: household manager)
- «اگه پول کمه اول کدوم بدهی رو بدم؟» (NEED-037, persona: household manager)
- «جمعه ناهار خونه مامان‌جونه، پنجشنبه هم جلسه معلمه؛ همه رو تو تقویم خانواده بذار» (NEED-106, persona: Household manager coordinating a family)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چند نفر در خانواده‌اید؟
- بودجهٔ ماهانهٔ خانه تقریبا چقدره؟
- هزینه‌ها رو الان کجا ثبت می‌کنی؟
- ثابت‌ترین قبض‌ها و اقساط کدوم‌اند؟

**First useful experience** [H]: Monthly budget in toman from a few typed lines or forwarded bank SMS, with bill reminders.

**Suggested home screen** [H]: Budget remaining; bills due; shopping list; meal plan.

**Potential paid features** [H]: [H] Moderate; price sensitivity high.

**Expected usage pattern:** Daily, short [H].

**Validation questions:**

- Where is the budget tracked now?
- Will they forward bank SMS?
- Which bills hurt most?
- Is grocery comparison worth building?

---

## IND-17: والدین / Parents of children and teens

*Group:* family · *Registry evidence:* hypothesis · *Rank:* 3 (score 0.448, share of sensitivity draws in top 3: 0.296) · *High needs:* 105 (37 at score 4) · *Evidence mix of high needs:* A6 B28 C46 D25 · *of top 10:* A0 B7 C3 D0

**Description.** Parent of children or teens, balancing school, health and family logistics.

**Defining characteristics** (registry): Parent with children aged 0-18. Operating pattern: Child schooling, health, activities, safety. Common overlaps: IND-16,IND-07,IND-01.

**Typical Iranian context.** School support/parenting needs: NOT FOUND (E). Parents mediate minors' access (CAP-050; segments.csv). Back-to-school and Nowruz peaks [I].

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)
- NEED-033 Make the monthly budget work under high inflation (P1, score 4, conf B)


**Frequency of high needs:** daily 23, weekly 23, monthly 25, seasonal 7, occasional 27.
- daily: NEED-200 Do not forget what I must do (reminders and tas…; NEED-103 Coordinating with school and supporting my chil…
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-033 Make the monthly budget work under high inflati…
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-210 Track expiry and renewal of IDs and cards (pass…; NEED-224 Plan and coordinate gatherings and family cerem…
- occasional: NEED-232 Complete the rental contract and tracking-code…; NEED-328 Offline emergency kit

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-041 Understand a symptom or health worry and decide when an… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (51), CAP-001 Conversational AI (50), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (47), CAP-052 Notifications and channels (27), CAP-010 Summarisation (25), CAP-016 Document understanding [ABSENT] (19), CAP-009 Writing and rewriting (18).

**Specialised capabilities:** CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-055 Check-in timer and SOS [PROPOSED] (3/3), CAP-048 Device and session management (2/2), CAP-015 Image generation [ABSENT] (1/1), CAP-024 Conversation history (1/1).

**Packs:** targeted: PACK-01 School, PACK-16 Household and family, PACK-17 Parenting. Frequently referenced by its high needs: PACK-14 Personal finance (13), PACK-24 Legal documents (12). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** minors' data; Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional).

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); bale-bot (official_api yes, bot only sees messages sent to it); eitaa/rubika bot (rubika yes, eitaa unverified (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks

**Sensitivity and safety:** 47 high needs with safety risk >= 3, 42 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-043 Understand lab results, prescriptions and drugs,… (safety 4, privacy 4); NEED-045 Emotional support and wellbeing (safety 4, privacy 4). Segment risks: Child data; health data; parental-control design; D-confidence on 25 of 105 high needs.

**Example Persian requests** (from need-prompts.csv):

- «فردا ساعت ۵ عصر یادم بنداز وقت دکتر دارم» (NEED-200, persona: employee / parent / caregiver)
- «چی درباره من یادت هست؟ همه رو نشون بده» (NEED-218, persona: privacy-aware user / parent)
- «بچه‌م ۳ ساله تب ۳۹ داره، چه موقع باید ببرمش اورژانس؟» (NEED-041, persona: parent)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چند فرزند داری و چند ساله‌اند؟
- کدوم کارها بیشتر ذهنت رو مشغول می‌کنه: مدرسه، سلامت، برنامهٔ خانواده؟
- می‌خوای فرزندت هم دستیار رو استفاده کنه؟ با چه محدودیتی؟

**First useful experience** [H]: A shared family calendar with school dates, vaccination/visit reminders and a weekly summary.

**Suggested home screen** [H]: Family calendar; kids' homework status; appointments; shopping list.

**Potential paid features** [H]: [H] Family plan; parent-paid.

**Expected usage pattern:** Daily, morning and evening [H].

**Validation questions:**

- What coordination fails most often?
- Will parents hand kids supervised access?
- Which child-health needs are safe?

---

## IND-18: در آستانهٔ ازدواج و زوج جدید / Couples preparing marriage and newlyweds

*Group:* transition · *Registry evidence:* hypothesis · *Rank:* 13 (score 0.414, share of sensitivity draws in top 3: 0.0) · *High needs:* 85 (30 at score 4) · *Evidence mix of high needs:* A5 B21 C40 D19 · *of top 10:* A1 B4 C5 D0

**Description.** Couple preparing for marriage or newlyweds: ceremony, housing and shared money.

**Defining characteristics** (registry): Engagement, wedding, first home setup. Operating pattern: Planning, budgeting, family coordination. Common overlaps: IND-07,IND-03.

**Typical Iranian context.** Rental tracking-code systems (Khodnevis, Katib) are hard to get and exclude non-Iranian IDs (E, [S]). Marriage-specific evidence: NOT FOUND.

**Existing apps used.** Not supported by research.

**Top needs (score 4 first, then 3, by priority):**

- NEED-033 Make the monthly budget work under high inflation (P1, score 4, conf B)
- NEED-037 Manage debts, instalments, cheques and loans (P1, score 4, conf C)
- NEED-113 Price comparison and 'buy now or wait' under inflation (P1, score 4, conf B)
- NEED-130 Rental agreement and tracking code (tenant and landlord) (P1, score 4, conf B)
- NEED-202 Never miss official and recurring deadlines (instalments, insurance… (P1, score 4, conf C)


**Frequency of high needs:** daily 16, weekly 21, monthly 20, seasonal 7, occasional 21.
- daily: NEED-337 Honest uncertainty; NEED-003 Be understood and answered in my own register
- weekly: NEED-033 Make the monthly budget work under high inflati…; NEED-037 Manage debts, instalments, cheques and loans
- monthly: NEED-202 Never miss official and recurring deadlines (in…; NEED-209 Find any personal document fast
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-224 Plan and coordinate gatherings and family cerem…
- occasional: NEED-232 Complete the rental contract and tracking-code…; NEED-207 Think through big life decisions (migrate or st…

**Major pain points** (highest pain among high needs): NEED-033 Make the monthly budget work under high inflation (pain 4); NEED-037 Manage debts, instalments, cheques and loans (pain 4); NEED-113 Price comparison and 'buy now or wait' under inflation (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (42), CAP-001 Conversational AI (42), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (34), CAP-016 Document understanding [ABSENT] (18), CAP-009 Writing and rewriting (17), CAP-010 Summarisation (17), CAP-052 Notifications and channels (15).

**Specialised capabilities:** CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-062 Verified Persian poetry corpus [PROPOSED] (2/2), CAP-015 Image generation [ABSENT] (1/1), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1).

**Packs:** targeted: PACK-24 Legal documents, PACK-26 Property and housing. Frequently referenced by its high needs: PACK-16 Household and family (19), PACK-14 Personal finance (17), PACK-27 Personal development (11). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Language/register preference, user writing samples (optional); Recipient relationship, tone preference (optional); Contact names, relationships, dates, gift history (third-party persona.

**Integrations (as stated in needs.csv, with official-API status from research C):** bale-bot/eitaa share links (Bale official_api yes; Eitaa unverified); share via clipboard works without API (1); web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); device SMS access (native app; permission); no bank API assumed (official_api unverified) (1).

**Automation opportunities:** NEED-033: Weekly spending summary; overspend alert.; NEED-037: Reminders N days before; cash-flow forecast by month.

**Sensitivity and safety:** 34 high needs with safety risk >= 3, 30 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4); NEED-131 Basic legal rights Q&A (labour, consumer, family,… (safety 4, privacy 4). Segment risks: Joint data of two people; legal advice limits; D-confidence on 19 of 85.

**Example Persian requests** (from need-prompts.csv):

- «تولد خواهرم ۱۵ آذره، هر سال یه هفته قبلش یادآوری کن و یه ایده هدیه ۲ میلیونی بده» (NEED-007, persona: any)
- «این قراردادِ اجاره رو بخون و بگو چه بندهایی به ضرر منه» (NEED-012, persona: tenant)
- «حقوقم ۲۰ میلیونه، اجاره ۸ تا، قسط ۳ تا، چطور بقیه رو مدیریت کنم؟» (NEED-033, persona: employee)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- تاریخ عقد یا مراسم مشخص شده؟
- بودجهٔ کلی‌تون چقدره؟
- قرار هست خونه اجاره کنید یا بخرید؟

**First useful experience** [H]: A planning checklist and shared budget with a timeline to the date.

**Suggested home screen** [H]: Countdown; vendor list; budget; shared tasks.

**Potential paid features** [H]: [H] Episodic, high spend; no evidence.

**Expected usage pattern:** Episodic, intense 6-12 months [H].

**Validation questions:**

- What do couples track today?
- Who pays?
- Can planning be shared safely?

---

## IND-19: مراقب خانوادگی از سالمند یا بیمار / Family caregiver

*Group:* family · *Registry evidence:* hypothesis · *Rank:* 20 (score 0.33, share of sensitivity draws in top 3: 0.0) · *High needs:* 71 (24 at score 4) · *Evidence mix of high needs:* A4 B21 C33 D13 · *of top 10:* A1 B6 C3 D0

**Description.** Family caregiver of an elderly or sick relative, handling medicines, appointments and paperwork.

**Defining characteristics** (registry): Cares for ageing parent or sick relative. Operating pattern: Appointments, medication, paperwork for a relative. Common overlaps: IND-16,IND-07.

**Typical Iranian context.** ~6.8 M aged 65+ (E, [S], SCI via Asriran); home-nurse cost cited 15-35 M toman/month (E, [S]); 130-150k elderly live alone (E, [S]). Paziresh24 ~16k doctors (older ILNA, E, [S]); no official API verified (C).

**Existing apps used.** Paziresh24 (E, [S]).

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-337 Honest uncertainty (P0, score 4, conf A)
- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-218 See and control what the assistant knows and remembers about me (P0, score 4, conf B)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)


**Frequency of high needs:** daily 21, weekly 12, monthly 17, seasonal 3, occasional 18.
- daily: NEED-337 Honest uncertainty; NEED-200 Do not forget what I must do (reminders and tas…
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-045 Emotional support and wellbeing
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-210 Track expiry and renewal of IDs and cards (pass…; NEED-224 Plan and coordinate gatherings and family cerem…
- occasional: NEED-328 Offline emergency kit; NEED-329 Calm, reliable emergency guidance (earthquake,…

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-337 Honest uncertainty (pain 4); NEED-041 Understand a symptom or health worry and decide when an… (pain 4).

**Common capabilities:** CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (34), CAP-026 Tasks and reminders (31), CAP-001 Conversational AI (30), CAP-052 Notifications and channels (20), CAP-010 Summarisation (18), CAP-016 Document understanding [ABSENT] (15), CAP-009 Writing and rewriting (11).

**Specialised capabilities:** CAP-055 Check-in timer and SOS [PROPOSED] (3/3), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-038 Activity history and audit (6/8), CAP-044 Privacy and memory management [PROPOSED] (10/14).

**Packs:** targeted: PACK-21 Health organisation, PACK-35 Elder and patient care. Frequently referenced by its high needs: PACK-16 Household and family (13), PACK-27 Personal development (9), PACK-24 Legal documents (9). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Highly sensitive free text.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); bale-bot (official_api yes) and SMS (Kavenegar yes read) for reminders; Google/Outlook calendar unverified for (1); paziresh24: official_api unverified (community index only); 115 phone link (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-200: Scheduled delivery via Bale/SMS/PWA push; recurring tasks

**Sensitivity and safety:** 34 high needs with safety risk >= 3, 32 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-043 Understand lab results, prescriptions and drugs,… (safety 4, privacy 4); NEED-044 Take medication on time (safety 4, privacy 4). Segment risks: Medical safety is the top risk; highly sensitive data; clinical-safety review needed before launch (needs.csv).

**Example Persian requests** (from need-prompts.csv):

- «فردا ساعت ۵ عصر یادم بنداز وقت دکتر دارم» (NEED-200, persona: employee / parent / caregiver)
- «شماره‌های مهم و داروهای مامانم رو یه جا جمع کن که بدون نت هم دم‌دست باشه» (NEED-328, persona: family caregiver)
- «اگه تا ساعت ۱۰ شب چک نکردم به مامان پیام بده» (NEED-231, persona: caregiver / parent / older adult)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- مراقبت از چه کسی؟ سن و وضعیتش؟
- چه داروهایی و با چه برنامه‌ای مصرف می‌کنه؟
- چه کسی دیگه در مراقبت کمکت می‌کنه؟

**First useful experience** [H]: A medicine and appointment schedule with reminders and a shareable summary for other family members.

**Suggested home screen** [H]: Next doses; appointments; documents; emergency contact.

**Potential paid features** [H]: [H] Caregiver payer plausible.

**Expected usage pattern:** Daily, reminder-driven [H].

**Validation questions:**

- How do caregivers coordinate today?
- Which medical questions are acceptable?
- Willingness to share health data?

---

## IND-20: بازنشسته و سالمند / Retired and older adult

*Group:* life stage · *Registry evidence:* hypothesis · *Rank:* 22 (score 0.234, share of sensitivity draws in top 3: 0.0) · *High needs:* 77 (23 at score 4) · *Evidence mix of high needs:* A2 B16 C37 D22 · *of top 10:* A0 B6 C2 D2

**Description.** Retired or older adult; low-vision/low-typing friendly; often reached through family.

**Defining characteristics** (registry): Low digital confidence, voice-first, trust-sensitive. Operating pattern: Slow routine; health, family, pension, devotion. Common overlaps: IND-19,IND-24.

**Typical Iranian context.** Age 50+ AI use 16.1% (A, [V]); 60+ share 8-14% depending on source (A, [S], conflict); adhan apps include Azan-Goo ~2.8 M CafeBazaar installs (E, [S]). 65+ ~6.8 M (E, [S]). Digital literacy index NOT FOUND.

**Existing apps used.** Adhan/calendar apps; domestic messengers [I].

**Top needs (score 4 first, then 3, by priority):**

- NEED-338 Natural Persian register (P0, score 4, conf B)
- NEED-041 Understand a symptom or health worry and decide when and which doct… (P1, score 4, conf B)
- NEED-113 Price comparison and 'buy now or wait' under inflation (P1, score 4, conf B)
- NEED-219 Get unstuck when SMS codes, logins or e-government portals fail (P1, score 4, conf B)
- NEED-227 Check whether a message, link or call is a scam (P1, score 4, conf B)


**Frequency of high needs:** daily 18, weekly 15, monthly 21, seasonal 6, occasional 17.
- daily: NEED-338 Natural Persian register; NEED-339 Accessible by voice, large text and screen read…
- weekly: NEED-113 Price comparison and 'buy now or wait' under in…; NEED-227 Check whether a message, link or call is a scam
- monthly: NEED-041 Understand a symptom or health worry and decide…; NEED-219 Get unstuck when SMS codes, logins or e-governm…
- seasonal: NEED-224 Plan and coordinate gatherings and family cerem…; NEED-210 Track expiry and renewal of IDs and cards (pass…
- occasional: NEED-329 Calm, reliable emergency guidance (earthquake,…; NEED-228 Know exactly what to do now if my account is hi…

**Major pain points** (highest pain among high needs): NEED-041 Understand a symptom or health worry and decide when an… (pain 4); NEED-113 Price comparison and 'buy now or wait' under inflation (pain 4); NEED-219 Get unstuck when SMS codes, logins or e-government port… (pain 4).

**Common capabilities:** CAP-026 Tasks and reminders (39), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (34), CAP-001 Conversational AI (32), CAP-052 Notifications and channels (22), CAP-010 Summarisation (17), CAP-016 Document understanding [ABSENT] (17), CAP-009 Writing and rewriting (15).

**Specialised capabilities:** CAP-013 Natural voice conversation [ABSENT] (4/4), CAP-062 Verified Persian poetry corpus [PROPOSED] (2/2), CAP-042 Subscriptions and plans (1/1), CAP-040 Phone-based sign-in (1/1), CAP-060 Iranian reference datasets [PROPOSED] (7/9).

**Packs:** targeted: PACK-21 Health organisation, PACK-35 Elder and patient care. Frequently referenced by its high needs: PACK-16 Household and family (17). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Language/register preference, user writing samples (optional); Voice recordings (ephemeral), accessibility preference; Contact names, relationships, dates, gift history (third-party persona.

**Integrations (as stated in needs.csv, with official-API status from research C):** tgju/bonbast/netarz/brsapi: official_api unverified (scrape fragility); cache + multiple sources (1); paziresh24: official_api unverified (community index only); 115 phone link (1); paziresh24 (official_api unverified); Karbaft clinic booking (internal module, #211, merged) (1).

**Automation opportunities:** NEED-041: Follow-up reminder 'how are you today?'; NEED-113: Daily price check on watched items with alert.

**Sensitivity and safety:** 34 high needs with safety risk >= 3, 28 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-043 Understand lab results, prescriptions and drugs,… (safety 4, privacy 4); NEED-044 Take medication on time (safety 4, privacy 4). Segment risks: Scam exposure; voice stack absent in Karbaft; D-confidence on 22 of 77.

**Example Persian requests** (from need-prompts.csv):

- «به جای تایپ، می‌تونم صدامو بفرستم؟» (NEED-004, persona: older adult)
- «کد پیامکی ثنا نمیاد، چیکار کنم؟» (NEED-219, persona: employee / older adult)
- «این پیامک که میگه یارانه شما واریز شده امنه؟» (NEED-227, persona: older adult / parent)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- ترجیح می‌دی صحبت کنی یا تایپ؟
- اندازهٔ نوشته‌ها مناسبه؟
- چه کسی از خانواده بتونه کمکت کنه؟
- داروهات و نوبت‌های دکتر رو یادآوری کنم؟

**First useful experience** [H]: Voice-first reminders for medicines and prayer times with large text.

**Suggested home screen** [H]: Large-type today card; next reminders; call family; prayer times.

**Potential paid features** [H]: [H] Often paid by adult children.

**Expected usage pattern:** Daily, short, voice [H].

**Validation questions:**

- Who sets it up for them?
- Is Persian voice accurate for elders?
- Do they trust it with medicine data?

---

## IND-21: پس‌انداز و سرمایه‌گذار خرد / Saver and retail investor

*Group:* money · *Registry evidence:* hypothesis · *Rank:* 16 (score 0.39, share of sensitivity draws in top 3: 0.0) · *High needs:* 61 (14 at score 4) · *Evidence mix of high needs:* A3 B20 C24 D14 · *of top 10:* A1 B4 C5 D0

**Description.** Small saver or retail investor following rates, gold and shares.

**Defining characteristics** (registry): Inflation-aware, rumour-exposed, high stakes. Operating pattern: Watching prices; buying gold/currency/stock. Common overlaps: IND-07,IND-08.

**Typical Iranian context.** Sajam 47.5 M registrations, ~2 M truly active (an official, Aban 1403) (E, [S]); BNPL >5 M users (E, [S]). Rate sources (tgju/bonbast) have no verified official API (C, unverified). Gold funds and Sahm-e-Edalat: NOT FOUND (E).

**Existing apps used.** Exchange and rate sites [S].

**Top needs (score 4 first, then 3, by priority):**

- NEED-335 Know where my sensitive data goes and who can see it (P0, score 4, conf B)
- NEED-337 Honest uncertainty (P0, score 4, conf A)
- NEED-333 See, edit and delete what the assistant remembers about me (P0, score 4, conf B)
- NEED-323 Quick exact conversions (P0, score 4, conf B)
- NEED-202 Never miss official and recurring deadlines (instalments, insurance… (P1, score 4, conf C)


**Frequency of high needs:** daily 15, weekly 17, monthly 13, seasonal 2, occasional 14.
- daily: NEED-337 Honest uncertainty; NEED-323 Quick exact conversions
- weekly: NEED-335 Know where my sensitive data goes and who can s…; NEED-227 Check whether a message, link or call is a scam
- monthly: NEED-333 See, edit and delete what the assistant remembe…; NEED-202 Never miss official and recurring deadlines (in…
- seasonal: NEED-130 Rental agreement and tracking code (tenant and…; NEED-126 Personal tax declaration, deadlines and rental…
- occasional: NEED-207 Think through big life decisions (migrate or st…; NEED-228 Know exactly what to do now if my account is hi…

**Major pain points** (highest pain among high needs): NEED-335 Know where my sensitive data goes and who can see it (pain 4); NEED-337 Honest uncertainty (pain 4); NEED-202 Never miss official and recurring deadlines (instalment… (pain 4).

**Common capabilities:** CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (29), CAP-001 Conversational AI (27), CAP-026 Tasks and reminders (21), CAP-018 Spreadsheet analysis [ABSENT] (15), CAP-010 Summarisation (13), CAP-006 Web search and research [ABSENT] (12), CAP-016 Document understanding [ABSENT] (12).

**Specialised capabilities:** CAP-048 Device and session management (2/2), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1), CAP-040 Phone-based sign-in (1/1), CAP-058 Scam and phishing pattern checker [PROPOSED] (5/6).

**Packs:** targeted: PACK-14 Personal finance, PACK-15 Investment research. Frequently referenced by its high needs: PACK-27 Personal development (10), PACK-24 Legal documents (10), PACK-26 Property and housing (7). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Query text.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); device SMS access (native app; permission); no bank API assumed (official_api unverified) (1); torob/emalls/digikala: official_api no/unverified; divar kenar partial; use user-pasted links (1).

**Automation opportunities:** NEED-335: Auto-detect and mask sensitive fields before any model call.; NEED-333: Auto-expire certain memory types.

**Sensitivity and safety:** 29 high needs with safety risk >= 3, 26 with privacy >= 4. Examples: NEED-038 Understand investing basics and market claims saf… (safety 4, privacy 4); NEED-124 Sana (judicial e-notification) (safety 4, privacy 4); NEED-129 Understanding a contract in plain language before… (safety 4, privacy 4). Segment risks: Financial advice; regulation unknown (D); fragile rate data.

**Example Persian requests** (from need-prompts.csv):

- «وقتی دلار آزاد رسید به ۱۰۰ هزار تومن بهم خبر بده» (NEED-036, persona: saver)
- «می‌خوام مهاجرت کنم یا بمونم؟ مزایا و معایبش رو بچین» (NEED-207, persona: job seeker / migrant / saver)
- «چی درباره من یادت هست؟ همه رو نشون بده» (NEED-218, persona: privacy-aware user / parent)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه نوع پس‌انداز یا سرمایه‌گذاری‌ای داری؟
- چه چیزهایی رو دنبال می‌کنی: دلار، طلا، سهام؟
- هدف مالی‌ت چیه؟

**First useful experience** [H]: A watchlist with price alerts and a plain-language explanation of a position.

**Suggested home screen** [H]: Watchlist; goal progress; alerts; news digest.

**Potential paid features** [H]: [H] Moderate; legal exposure limits advice.

**Expected usage pattern:** Daily, market hours [H].

**Validation questions:**

- Which rate feed is reliable?
- Where is the legal line for explaining?
- Willingness to pay for alerts?

---

## IND-22: علاقه‌مند به سبک زندگی و سرگرمی / Lifestyle and hobby enthusiast

*Group:* interest · *Registry evidence:* hypothesis · *Rank:* 7 (score 0.439, share of sensitivity draws in top 3: 0.144) · *High needs:* 70 (21 at score 4) · *Evidence mix of high needs:* A3 B18 C31 D18 · *of top 10:* A1 B0 C6 D3

**Description.** Lifestyle and hobby enthusiast: travel, cooking, fitness, reading, entertainment.

**Defining characteristics** (registry): Interest-driven, discretionary time. Operating pattern: Self-chosen activities: fitness, cooking, travel, reading, gaming. Common overlaps: IND-03,IND-07.

**Typical Iranian context.** Alibaba 1404: domestic flights +23%, domestic hotels +27% (E, [S], company data). Adhan/occasions apps are common (E, [S]). Cooking, fitness, drug apps: NOT FOUND (E).

**Existing apps used.** Alibaba, Snapp Trip (A/E, [S]).

**Top needs (score 4 first, then 3, by priority):**

- NEED-010 Get a trustworthy, current, sourced answer to an everyday question… (P0, score 4, conf A)
- NEED-215 Capture notes and ideas and find them later (P1, score 4, conf C)
- NEED-321 Personal trackers shaped to me (expenses, habits, study, health) (P1, score 4, conf C)
- NEED-031 Plan a career path and learn the next skill (P2, score 4, conf C)
- NEED-114 Choosing a product (P2, score 4, conf C)


**Frequency of high needs:** daily 19, weekly 20, monthly 14, seasonal 4, occasional 13.
- daily: NEED-010 Get a trustworthy, current, sourced answer to a…; NEED-215 Capture notes and ideas and find them later
- weekly: NEED-216 Save and organise links, articles and files tha…; NEED-240 Move a personal long-running project forward (t…
- monthly: NEED-031 Plan a career path and learn the next skill; NEED-137 Creative writing
- seasonal: NEED-224 Plan and coordinate gatherings and family cerem…; NEED-119 Planning domestic trips
- occasional: NEED-114 Choosing a product; NEED-232 Complete the rental contract and tracking-code…

**Major pain points** (highest pain among high needs): NEED-041 Understand a symptom or health worry and decide when an… (pain 4); NEED-045 Emotional support and wellbeing (pain 4); NEED-113 Price comparison and 'buy now or wait' under inflation (pain 4).

**Common capabilities:** CAP-001 Conversational AI (35), CAP-026 Tasks and reminders (31), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (21), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (17), CAP-009 Writing and rewriting (14), CAP-010 Summarisation (13), CAP-007 Reasoning and problem solving (12).

**Specialised capabilities:** CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-062 Verified Persian poetry corpus [PROPOSED] (2/2), CAP-015 Image generation [ABSENT] (1/1), CAP-024 Conversation history (1/1), CAP-042 Subscriptions and plans (1/1).

**Packs:** targeted: PACK-05 Language learning, PACK-18 Cooking and meal planning, PACK-20 Fitness and nutrition, PACK-22 Travel, PACK-27 Personal development, PACK-28 Journaling, PACK-29 Reading, PACK-30 Entertainment, PACK-32 Personal application builder. Frequently referenced by its high needs: PACK-16 Household and family (12), PACK-14 Personal finance (7). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** Profile (role, city, language register, goals), preferences, approved ; Language/register preference, user writing samples (optional); Highly sensitive free text.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); torob/emalls/digikala: official_api no/unverified; divar kenar partial; use user-pasted links (1); paziresh24: official_api unverified (community index only); 115 phone link (1).

**Automation opportunities:** NEED-215: Auto-capture from forwarded messages; NEED-321: Daily nudge to log; weekly summary.

**Sensitivity and safety:** 21 high needs with safety risk >= 3, 17 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-206 A private place to reflect, journal and be heard (safety 4, privacy 4). Segment risks: Weak differentiation; seasonal peaks; safety content in fitness and diet.

**Example Persian requests** (from need-prompts.csv):

- «یادداشت کن: فردا از ماست‌فروشی خرید کنم» (NEED-215, persona: student / lifestyle enthusiast)
- «می‌خوام تا آخر سال ۵ کیلو کم کنم، یه برنامه بده و هر هفته چک کن» (NEED-204, persona: lifestyle enthusiast / job seeker)
- «این لینک رو ذخیره کن که بعداً بخونم» (NEED-216, persona: graduate student / lifestyle enthusiast)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چه سرگرمی‌هایی داری؟
- به چه مقصدهایی سفر می‌کنی؟
- ترجیح غذایی یا ورزشی خاصی داری؟

**First useful experience** [H]: Trip or meal plan personalised to stated tastes and budget.

**Suggested home screen** [H]: Upcoming trip; recipe ideas; reading list.

**Potential paid features** [H]: [H] Low-moderate; free chatbots overlap.

**Expected usage pattern:** Weekly, leisure time [H].

**Validation questions:**

- Which of these topics returns weekly?
- Does personalisation beat ChatGPT?
- Seasonality of use?

---

## IND-23: نوجوان / Teenager (13-17)

*Group:* life stage · *Registry evidence:* hypothesis · *Rank:* 18 (score 0.371, share of sensitivity draws in top 3: 0.0) · *High needs:* 48 (12 at score 4) · *Evidence mix of high needs:* A4 B16 C16 D12 · *of top 10:* A1 B3 C5 D1

**Description.** Teenager (13-17) using AI for homework, entertainment and social life under parent policy.

**Defining characteristics** (registry): Minor; parental policy needed. Operating pattern: School + social + entertainment. Common overlaps: IND-01,IND-02,IND-22.

**Typical Iranian context.** 15-29 AI use 54.2% (A/E, [V]); Ponisha 14.12% of users are under 18 (E, [S]). Legal rules for minors' data: NOT FOUND in Iranian sources (D). GDPR Art.8 and UNICEF/ICO guidance are only background (D, [I]).

**Existing apps used.** Instagram/messengers [S]; evidence for teens specifically thin.

**Top needs (score 4 first, then 3, by priority):**

- NEED-338 Natural Persian register (P0, score 4, conf B)
- NEED-227 Check whether a message, link or call is a scam (P1, score 4, conf B)
- NEED-013 Understand a school lesson or homework step by step, with explanati… (P1, score 4, conf A)
- NEED-228 Know exactly what to do now if my account is hijacked or I was defr… (P2, score 4, conf C)
- NEED-230 Get help when harassed or blackmailed online (P2, score 4, conf D)


**Frequency of high needs:** daily 18, weekly 16, monthly 4, seasonal 2, occasional 8.
- daily: NEED-338 Natural Persian register; NEED-013 Understand a school lesson or homework step by…
- weekly: NEED-227 Check whether a message, link or call is a scam; NEED-136 Editing and creating images and designs (poster…
- monthly: NEED-218 See and control what the assistant knows and re…; NEED-333 See, edit and delete what the assistant remembe…
- seasonal: NEED-224 Plan and coordinate gatherings and family cerem…; NEED-119 Planning domestic trips
- occasional: NEED-228 Know exactly what to do now if my account is hi…; NEED-230 Get help when harassed or blackmailed online

**Major pain points** (highest pain among high needs): NEED-227 Check whether a message, link or call is a scam (pain 4); NEED-228 Know exactly what to do now if my account is hijacked o… (pain 4); NEED-230 Get help when harassed or blackmailed online (pain 4).

**Common capabilities:** CAP-001 Conversational AI (27), CAP-059 Safety layer: red flags, crisis, referral [PROPOSED] (18), CAP-026 Tasks and reminders (18), CAP-052 Notifications and channels (13), CAP-023 Personal memory (inspectable, editable) [PROPOSED] (10), CAP-009 Writing and rewriting (8), CAP-007 Reasoning and problem solving (8).

**Specialised capabilities:** CAP-034 Context-aware suggestions [ABSENT] (3/3), CAP-015 Image generation [ABSENT] (1/1), CAP-050 Teen-safe mode and parental controls [ABSENT] (5/7), CAP-030 Bookmarks and library [ABSENT] (3/5), CAP-028 Goals and habits [PROPOSED] (7/13).

**Packs:** targeted: PACK-01 School, PACK-02 Konkur, PACK-30 Entertainment. Frequently referenced by its high needs: PACK-27 Personal development (9), PACK-16 Household and family (6). Cross-cutting packs PACK-25, PACK-33, PACK-34, PACK-36 apply to all.

**Personal data involved:** minors' data; Language/register preference, user writing samples (optional); Highly sensitive free text.

**Integrations (as stated in needs.csv, with official-API status from research C):** web-search provider (no Iranian search API verified; CAP-006 absent); news RSS unverified (1); OS-level controls (outside Karbaft); Bale bot for alerts (yes) (1); Neshan API (official_api yes, prepaid); Snapp/Tapsi deep links (no official API found) (1).

**Automation opportunities:** NEED-227: Optional forward-to-check bot flow; NEED-013: Daily 10-minute practice nudge; weekly summary to parent (with teen consent).

**Sensitivity and safety:** 18 high needs with safety risk >= 3, 15 with privacy >= 4. Examples: NEED-045 Emotional support and wellbeing (safety 4, privacy 4); NEED-107 Keeping my children safe online and managing scre… (safety 4, privacy 4); NEED-125 Military service status and procedure (safety 4, privacy 4). Segment risks: Minor safety and mental-health topics; consent; data of minors.

**Example Persian requests** (from need-prompts.csv):

- «یه نفر عکس‌های من رو تهدید کرده منتشر کنه، چی کار کنم؟» (NEED-230, persona: parent / teenager)
- «این متن رو ساده‌تر و دوستانه‌تر بنویس» (NEED-338, persona: general user)
- «مساله شیمی صفحه ۴۲ رو قدم‌به‌قدم توضیح بده، فقط جواب نخوام» (NEED-013, persona: high-school student)

**Candidate onboarding questions** (text only; no ONB-ids yet):

- چند سالته؟
- والدینت قراره تنظیمات رو ببینن؟
- بیشتر برای درس می‌خوای یا سرگرمی؟

**First useful experience** [H]: Homework help in safe mode with age-appropriate boundaries.

**Suggested home screen** [H]: Homework; exam dates; fun picks.

**Potential paid features** [H]: [H] Parent-paid.

**Expected usage pattern:** Daily, evening [H].

**Validation questions:**

- What do teens already use?
- What policy do parents want?
- Which topics need escalation?

---

## IND-24: فرد با نیاز دسترس‌پذیری / Person with accessibility needs

*Group:* capability · *Registry evidence:* hypothesis · *Rank:* - (score -, share of sensitivity draws in top 3: -) · *High needs:* 57 (13 at score 4) · *Evidence mix of high needs:* A4 B18 C28 D7 · *of top 10:* A0 B2 C6 D2

**Description.** Cross-cutting accessibility capability layer: voice-first, large-type and screen-reader support for anyone who needs it, not a market segment of its own. Scored as an overlay on other segments.

**Defining characteristics** (registry): Visual, hearing, motor or cognitive needs. Operating pattern: Same life, different interaction channel. Common overlaps: any.

**Typical Iranian context.** Disability prevalence in Iran: NOT FOUND (A). Accessibility needs derive from elder and low-literacy hypotheses.

**Top needs (score 4 first, then 3, by priority):**

- NEED-200 Do not forget what I must do (reminders and tasks) (P0, score 4, conf C)
- NEED-219 Get unstuck when SMS codes, logins or e-government portals fail (P1, score 4, conf B)
- NEED-227 Check whether a message, link or call is a scam (P1, score 4, conf B)
- NEED-329 Calm, reliable emergency guidance (earthquake, strike, accident, fi… (P1, score 4, conf D)
- NEED-339 Accessible by voice, large text and screen readers (P1, score 4, conf C)

**Sensitivity and safety:** 26 high needs with safety risk >= 3, 25 with privacy >= 4. Examples: NEED-041 Understand a symptom or health worry and decide w… (safety 4, privacy 4); NEED-043 Understand lab results, prescriptions and drugs,… (safety 4, privacy 4); NEED-044 Take medication on time (safety 4, privacy 4). Segment risks: Voice stack absent; speech-to-text quality in Persian unproven.

**Example Persian requests** (from need-prompts.csv):

- «به جای تایپ، می‌تونم صدامو بفرستم؟» (NEED-004, persona: older adult)
- «برام بلند بخون چی نوشته» (NEED-004, persona: visually impaired user)
- «بگو فردا چه کارایی دارم، دستم رو روغنیه» (NEED-004, persona: household manager)

**Note:** Switch any experience to voice and large text. Paid: [H] Not a revenue segment; keep free. Usage: Follows the base segment.

**Validation questions:**

- How many in other segments need this?
- Is Persian STT usable?

---

## IND-25: کودک زیر ۱۳ سال (از طریق والد) / Child under 13 (via parent)

*Group:* life stage · *Registry evidence:* hypothesis · *Rank:* - (score -, share of sensitivity draws in top 3: -) · *High needs:* 1 (0 at score 4) · *Evidence mix of high needs:* A0 B0 C0 D1 · *of top 10:* A0 B0 C0 D1

**Description.** Child under 13, only through a parent; guarded profile, no direct use.

**Defining characteristics** (registry): Under 13. Operating pattern: Parent-mediated only. Common overlaps: IND-17.

**Typical Iranian context.** No evidence collected; any child-facing product is out of scope until legal review (D).

**Top needs (score 4 first, then 3, by priority):**

- NEED-107 Keeping my children safe online and managing screen time (P2, score 3, conf D)

**Sensitivity and safety:** 1 high needs with safety risk >= 3, 1 with privacy >= 4. Examples: NEED-107 Keeping my children safe online and managing scre… (safety 4, privacy 4). Segment risks: Child safety, consent, data protection; not recommended for early waves.

**Example Persian requests** (from need-prompts.csv):

- «دخترم ۱۲ سالشه، چه محدودیتی برای گوشی بذارم که قهر نکنه؟» (NEED-107, persona: Parent of a pre-teen)

**Note:** None directly; parent-mediated study help only. Paid: None. Usage: Not applicable.

**Validation questions:**

- Is there any legal basis to serve children?

---

## Open questions

- Which of the D-heavy segments (IND-16 household, IND-17 parents, IND-08 owners, IND-12 creators/sellers) should get primary research first, given they combine large high-need counts with weak evidence?
- Should IND-07 (employee) and IND-10 (licensed professional) be split into narrower segments, as segments.csv itself suggests?
- Is IND-24 (accessibility) better modelled as an attribute than as a segment?
- How should IND-08 and IND-12 be bounded against the Karbaft Business matrix, to avoid double counting?
- Who owns the legal review for IND-05, IND-19 and IND-23 (immigration, medical, minors) before any pack ships?
- What sample, if any, can validate the segment ranking beyond manual 1-5 hypotheses?

## Sources

- Registry CSVs in [data/](data/): segments, needs, segment-needs, need-prompts, need-capabilities, feature-packs, prioritization-segments, capabilities.
- Research A (demographics: ISPA AI survey Sep 2025 via Zoomit, DataReportal 2026, SCI labour data, Konkur 1405 figures).
- Research B (competitors and AI tools in Iran, StatCounter, resellers).
- Research C (integration feasibility and official-API status, checked 2026-12-20).
- Research D (legal and trust; Iranian rules for minors NOT FOUND).
- Research E (needs evidence: Jobvision, Ponisha, Alibaba, Snapp, Sajam, Konkur platforms, elder-care figures).
- Generated by a script kept outside the repo; method summary in the analysis summary (coverage and segment ranking).
