# Personas: fictional, research-informed hypotheses (شخصیت‌های فرضی)

> **All personas below are FICTIONAL.** Names, ages and situations are invented to make the segments in [`data/segments.csv`](data/segments.csv) concrete. They are informed by the research files (demographics, competitors, integrations, legal, needs evidence) but none describes a real person and none has been validated by interviews. Treat every persona as a **[HYPOTHESIS]** requiring validation (see Open questions). Machine-readable version: [`data/personas.csv`](data/personas.csv).

## How to read this

- IDs: `PERS-01..33` (minted for this document). Segment, attribute, need and pack IDs reference the registry CSVs in `data/`.
- Onboarding: `data/onboarding-questions.csv` did not exist when this file was written, so "onboarding answers" are described in words; map them to ONB IDs when that file lands.
- Apps listed are only those named in the research files (Bale, Rubika, Eitaa, Instagram, Telegram, WhatsApp, Snapp, Tapsi, Neshan, Digikala, Torob, Divar, Aparat, Jobinja, JobVision, Paziresh24, Snapp Doctor, ChatGPT). Whether an app has an API is a separate question: see Research C ("none gives access to the end user's accounts in other apps").
- Persian dialogue is illustrative copy, written to test tone and register, not tested product output. Price figures inside dialogues are invented for illustration.
- Time-bound facts (filtering, shutdowns) come from Research A section 5-6 (mostly SECONDARY). Cost, voice and retrieval claims in the flows are labelled in [`user-journeys.md`](user-journeys.md).

## Coverage

| Dimension | What the 33 personas span |
|---|---|
| Age | 15 to 68 |
| Provinces | Tehran, Fars, East Azerbaijan, Isfahan, Khorasan Razavi, Kerman, Gilan, Qom, Alborz, Yazd, Khuzestan, Mazandaran, Hamadan, Zanjan, Hormozgan, Lorestan |
| Income pattern | none/dependent, fixed, variable, foreign-currency |
| Connectivity | stable, weak/capped, national-network-only, intermittent |
| Literacy | low to expert; voice-first, low-vision, older adult, rural |
| Segments | 24 of 25 segments appear directly; IND-25 (child under 13) is represented only through parents (PERS-18) |

## Index

| ID | Name | Age | Province | Occupation | Segments |
|---|---|---|---|---|---|
| PERS-01 | Sara Ahmadi | 17 | Fars (Shiraz) | Final-year high-school student, Konkur candidate (experimental sciences) | IND-02, IND-01, IND-23 |
| PERS-02 | Ali Rezaei | 21 | East Azerbaijan (Tabriz) | Undergraduate (mechanical engineering), dormitory | IND-03, IND-06 |
| PERS-03 | Amirhossein Karimi | 29 | Isfahan | Remote software developer for a foreign client | IND-09, IND-11 |
| PERS-04 | Mehdi Norouzi | 38 | Tehran | Site civil engineer at a mid-size contractor | IND-09, IND-07 |
| PERS-05 | Javad Salehi | 42 | Fars (Marvdasht) | Licensed surveyor with a small office and field crew | IND-14, IND-08, IND-10 |
| PERS-06 | Zahra Mousavi | 36 | Razavi Khorasan (Mashhad) | Homemaker managing family budget; two school-age children | IND-16, IND-17 |
| PERS-07 | Maryam Hosseini | 44 | Kerman | Primary-school teacher (public school) | IND-13, IND-17 |
| PERS-08 | Niloufar Ghasemi | 31 | Tehran | Freelance graphic designer, variable income | IND-11, IND-12 |
| PERS-09 | Dr Parviz Farhadi | 47 | Gilan (Rasht) | General physician with private clinic hours, continuing education | IND-10 |
| PERS-10 | Reza Beigi | 27 | Qom | Owner of a small Instagram and Bale online shop (clothing) | IND-12, IND-08 |
| PERS-11 | Kazem Yousefi | 41 | Alborz (Karaj) | Full-time ride-hailing driver | IND-14 |
| PERS-12 | Haj Khanom Soghra Dehghan | 68 | Yazd | Retired schoolteacher, lives with spouse | IND-20, IND-24 |
| PERS-13 | Fatemeh Sharifi | 24 | Khuzestan (Ahvaz) | Recent graduate (accounting), job hunting | IND-06, IND-03 |
| PERS-14 | Pouya Soltani | 30 | Tehran | Software QA engineer preparing a study-abroad application | IND-05, IND-09 |
| PERS-15 | Gholamreza Bahrami | 52 | Lorestan (rural) | Farmer (orchard and wheat), village resident | IND-15 |
| PERS-16 | Sina Moradi | 34 | Tehran | Accessibility: low-vision; works as a call-centre analyst | IND-24, IND-07 |
| PERS-17 | Arash Jalali | 25 | Tehran | Content creator (video and short posts) and part-time editor | IND-12, IND-22 |
| PERS-18 | Samira Akbari | 40 | Mazandaran (Sari) | Mother of two; supports a child's school and exam preparation | IND-17, IND-07 |
| PERS-19 | Saeed Kazemi | 45 | Isfahan | Employee and family caregiver for a parent with chronic illness | IND-19, IND-07 |
| PERS-20 | Elham and Kian | 28 | Tehran | Newlyweds (office worker and engineer) setting up a home | IND-18, IND-07 |
| PERS-21 | Nader Shafiei | 35 | Tehran | Retail investor and engineer | IND-21, IND-09 |
| PERS-22 | Hassan Amiri | 39 | Fars (Shiraz) | Self-employed electrician and installer | IND-14, IND-08 |
| PERS-23 | Hasti and her mother | 15 | Fars (Shiraz) | Teenager in grade 9 with parent-set policy | IND-23, IND-01 |
| PERS-24 | Dr Niloufar Abbasi | 27 | Tehran | PhD student (electrical engineering) | IND-04, IND-05 |
| PERS-25 | Bahar Taheri | 33 | Tehran | Salaried tenant who needs the rental contract and tracking code | IND-07, IND-18 |
| PERS-26 | Akbar Azizi | 47 | Hamadan | Government office clerk | IND-07 |
| PERS-27 | Mehrdad Fathi | 50 | Gilan (Rasht) | Small-factory manager and owner | IND-08, IND-07 |
| PERS-28 | Shirin Nikkhah | 33 | Razavi Khorasan (Mashhad) | Home cook and fitness hobbyist | IND-22, IND-16 |
| PERS-29 | Uncle Mansour | 62 | Tehran | Retired civil servant, scam-exposed older adult | IND-20 |
| PERS-30 | Omid Vakili | 23 | Isfahan | Student with part-time job and BNPL instalments | IND-03, IND-06 |
| PERS-31 | Haj Agha Ebrahim | 58 | Qom | Shopkeeper with strong cultural and religious practice | IND-22, IND-20 |
| PERS-32 | Leila Montazeri | 30 | Zanjan | Salaried employee and careful shopper | IND-07, IND-16 |
| PERS-33 | Kamran Rahimi | 37 | Hormozgan (Bandar Abbas) | Traveller and family trip planner (employee) | IND-22, IND-07 |

## PERS-01. Sara Ahmadi (سارا احمدی), 17, Fars (Shiraz)

**Final-year high-school student, Konkur candidate (experimental sciences)** [HYPOTHESIS]. Segments: IND-02, IND-01, IND-23. Attributes: ATT-LS-02, ATT-DIG-03, ATT-INC-03, ATT-DEV-01, ATT-NET-02, ATT-GOAL-01.

- **Background:** Third-year course cycle at a Shiraz exam centre; Konkur in summer. Studies 5-6 h/day and tracks tests on paper. Income: None; pocket money, parents pay for courses. Device and network: Mid-range hand-me-down phone, shared family laptop; Mobile data, capped; Wi-Fi at home. Digital literacy: Medium-high (social apps, search); low on productivity tools.
- **Overlapping identities:** Teen (IND-23, minor rules), daughter, student.
- **Goals:** Medical-school rank; steady study rhythm; less panic.
- **Frustrations:** Does not know which weak topics matter most; plan collapses after a bad test; parents compare ranks.
- **Current software:** Bale and Rubika (class groups), Instagram, Aparat, ChatGPT through a free VPN (A§6-7).
- **Onboarding answers (in words):** Exam and date, weekly hours, weak lessons, parent-visible summary on, voice off, data cap low.
- **Needs / packs:** NEED-014, NEED-015, NEED-203, NEED-013, NEED-205, NEED-204 / PACK-02, PACK-01, PACK-27
- **Personalised home screen:** Today's three study blocks, countdown in days (Jalali), last test's weak topics, one-tap 'log a test'.
- **First conversation (illustrative Persian):**
  - کاربر: ۱۱۸ روز تا کنکور مونده. زیست و ریاضی‌م ضعیفه، روزی ۵ ساعت وقت دارم.
  - دستیار: باشه. هفته‌ی اول رو سبک می‌چینم تا ببینیم واقعاً چقدر می‌رسی. آخرین آزمون‌هات رو بفرست یا درصدها رو بنویس تا ضعیف‌ترین مبحث‌ها رو پیدا کنم.
  - کاربر: زیست ۳۸٪، ریاضی ۲۵٪، شیمی ۵۵٪.
  - دستیار: برنامه‌ی این هفته آماده است: ۳ بلوک امروز، یادآوری ساعت ۱۶. می‌خوای به والدینت فقط خلاصه‌ی هفتگی برسه؟
- **First useful outcome:** A week plan with test-log reminders in the first session.
- **Daily / weekly workflow:** Morning plan view, 3 blocks, evening one-line log. / Practice test, error review, plan re-balance.
- **Potential automation:** Weekly re-plan after logged test scores; reminder before each block.
- **Return / pay / leave:** Daily plan and error log she would otherwise rebuild by hand; Parents pay if the plan visibly saves course fees (hypothesis); Generic advice, wrong answers on textbook content, notifications that add guilt.
- **Privacy concerns:** Minor: parent sees summary only; no study-stress data shared
- **Evidence basis:** A§1-2;A§7 (AI use 54% at age 15-29);E (Konkur needs)

## PERS-02. Ali Rezaei (علی رضایی), 21, East Azerbaijan (Tabriz)

**Undergraduate (mechanical engineering), dormitory** [HYPOTHESIS]. Segments: IND-03, IND-06. Attributes: ATT-LS-03, ATT-DIG-04, ATT-INC-03, ATT-DEV-02, ATT-NET-02, ATT-REG-03, ATT-GOAL-05.

- **Background:** Azeri-speaking, writes assignments in Persian and English. Lives off a small allowance and skips meals when prices jump. Income: Family allowance + occasional tutoring. Device and network: Mid-range phone, old laptop; Dorm Wi-Fi unreliable, data tight. Digital literacy: High.
- **Overlapping identities:** Student, tutor, future applicant.
- **Goals:** Pass the semester, keep GPA for admission abroad, learn CAD.
- **Frustrations:** Slides in mixed Persian-English, lost handouts, dorm Wi-Fi cuts mid-upload.
- **Current software:** Telegram channels via VPN, Bale, Rubika, Eitaa for university announcements, ChatGPT.
- **Onboarding answers (in words):** University and term, courses, data-saver on, language mix, monthly budget cap in toman.
- **Needs / packs:** NEED-016, NEED-015, NEED-033, NEED-022, NEED-331, NEED-215 / PACK-03, PACK-14, PACK-05
- **Personalised home screen:** Next exam countdown, today's deadlines, a 'summarise slides' shortcut, data used this month.
- **First conversation (illustrative Persian):**
  - کاربر: اسلایدای دینامیک این هفته رو خلاصه کن، آزمونش پنج‌شنبه‌ست.
  - دستیار: فایلش رو بفرست. چون اینترنتت محدوده، متن رو فشرده می‌فرستم و خلاصه رو ذخیره می‌کنم که بعداً آفلاین هم ببینی.
  - کاربر: فرستادم.
  - دستیار: خلاصه‌ی ۱ صفحه‌ای آماده شد، ۶ نکته‌ی امتحانی و ۳ سؤال تمرینی. یادآوری برای چهارشنبه شب بذارم؟
- **First useful outcome:** One-page summary plus practice questions from his own slides.
- **Daily / weekly workflow:** Check deadlines, summarise a lecture. / Exam-week quiz, budget glance.
- **Potential automation:** Pre-exam reminder chain; monthly data-use report.
- **Return / pay / leave:** Lecture and slide summaries before exams; Cheap monthly cap only; student budget; Data burn, English-only answers, weak Persian on engineering terms.
- **Privacy concerns:** Low-medium; dislikes grade data on servers
- **Evidence basis:** A§4;A§7;E

## PERS-03. Amirhossein Karimi (امیرحسین کریمی), 29, Isfahan

**Remote software developer for a foreign client** [HYPOTHESIS]. Segments: IND-09, IND-11. Attributes: ATT-LS-04, ATT-DIG-05, ATT-INC-04, ATT-DEV-03, ATT-NET-03, ATT-GOAL-14.

- **Background:** Uses frontier models via a paid VPN. Contract invoices and payment friction eat his week. Income: Foreign-currency contract, paid via intermediaries. Device and network: Laptop + flagship phone; Fast fixed line, hit by national-network periods. Digital literacy: Expert.
- **Overlapping identities:** Developer, freelancer, foreign-income earner.
- **Goals:** Keep delivery despite outages, receive payments, reduce admin.
- **Frustrations:** Blackouts break his tools; payment proof for clients; time-zone meetings.
- **Current software:** ChatGPT, Bale for family; the foreign-payment route is an open Research C gap.
- **Onboarding answers (in words):** Technical user, English preferred for code, offline fallback on, no cloud storage for code.
- **Needs / packs:** NEED-024, NEED-301, NEED-302, NEED-040, NEED-009, NEED-327 / PACK-09, PACK-13, PACK-36
- **Personalised home screen:** Invoices due, hours this week, 'national-network mode' indicator, quick translate.
- **First conversation (illustrative Persian):**
  - کاربر: فاکتور ماه مارس رو برای کلاینت آماده کن، ۱۶۰ ساعت.
  - دستیار: نرخ ساعتی و اطلاعات کلاینت رو از قبل دارم. فاکتور PDF انگلیسی ساختم، تاریخ سررسید ۳۰ روز بعد. تأیید می‌کنی بفرستم؟
  - کاربر: آره، و یادآوری پیگیری پرداخت بذار.
  - دستیار: ثبت شد؛ اگه تا ۵ روز بعد از سررسید پرداخت نشد بهت خبر می‌دم.
- **First useful outcome:** Client invoice and payment follow-up in under two minutes.
- **Daily / weekly workflow:** Hours log, translation, scheduling. / Invoice, hours summary.
- **Potential automation:** Monthly invoice draft; overdue follow-up reminder.
- **Return / pay / leave:** If it keeps working during national-network-only periods; Willing at a few million toman a month if reliable (hypothesis); Weak code answers vs frontier models; any cloud leak of client code.
- **Privacy concerns:** High: client code and contracts
- **Evidence basis:** A§5;C (payments);E

## PERS-04. Mehdi Norouzi (مهدی نوروزی), 38, Tehran

**Site civil engineer at a mid-size contractor** [HYPOTHESIS]. Segments: IND-09, IND-07. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-01, ATT-GOAL-14.

- **Background:** Spends evenings writing site reports and chasing subcontractor promises over Bale groups. Income: Fixed salary + project bonus. Device and network: Mid-high phone, office PC; Mobile data on site, patchy. Digital literacy: Medium-high.
- **Overlapping identities:** Engineer, manager of crew, father.
- **Goals:** Fewer daily reports to write, faster quantity checks.
- **Frustrations:** Reports eat evenings; numbers must be right; group chats bury decisions.
- **Current software:** Bale, Rubika, Neshan for site navigation (C), a spreadsheet.
- **Onboarding answers (in words):** Profession, daily report format, voice on, calculators must show formula.
- **Needs / packs:** NEED-020, NEED-021, NEED-022, NEED-024, NEED-023, NEED-209 / PACK-10, PACK-07, PACK-08
- **Personalised home screen:** Open site tasks, today's report draft, subcontractor promises due, calculator shortcut.
- **First conversation (illustrative Persian):**
  - کاربر: امروز بتن‌ریزی دال طبقه‌ی سوم تموم شد، ۴۲ مترمکعب، یه ساعت تأخیر از کامیون.
  - دستیار: گزارش روزانه رو با همین اطلاعات نوشتم. عکس‌ها رو هم اضافه کنم؟
  - کاربر: آره، و بنویس فردا اجرا نبندی.
  - دستیار: اضافه شد. تأیید می‌کنی به پوشه‌ی پروژه ذخیره بشه؟
- **First useful outcome:** A formatted daily report from two spoken sentences.
- **Daily / weekly workflow:** Voice-note report, tasks. / Progress summary for manager.
- **Potential automation:** Daily report draft at 18:00; promise tracker for subcontractors.
- **Return / pay / leave:** Daily site report from voice notes; Employer may pay; personal use free tier; Wrong engineering numbers presented confidently.
- **Privacy concerns:** Medium-high: project documents
- **Evidence basis:** E;A§7

## PERS-05. Javad Salehi (جواد صالحی), 42, Fars (Marvdasht)

**Licensed surveyor with a small office and field crew** [HYPOTHESIS]. Segments: IND-14, IND-08, IND-10. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-02, ATT-DEV-02, ATT-NET-04, ATT-REG-02, ATT-GOAL-06.

- **Background:** Matches the surveying archetype in Karbaft's own roster; personal side overlaps heavily with business side. Income: Variable, project based, cash and cheque. Device and network: Rugged mid-range phone; Intermittent in the field. Digital literacy: Medium.
- **Overlapping identities:** Business owner, field worker, landholder.
- **Goals:** Quote quickly, never lose a field record, get paid on time.
- **Frustrations:** Rewrites quotes, forgets site visits, cheque due dates.
- **Current software:** Bale, Neshan (C), phone camera.
- **Onboarding answers (in words):** Voice first, large type, field mode, link to business workspace.
- **Needs / packs:** NEED-026, NEED-306, NEED-302, NEED-022, NEED-004, NEED-209 / PACK-10, PACK-31, PACK-36
- **Personalised home screen:** Today's site visits, quote queue, cheques due, big record button.
- **First conversation (illustrative Persian):**
  - کاربر: فردا ساعت ۸ نقشه‌برداری زمین آقای حیدری، مرودشت.
  - دستیار: ثبت کردم: فردا ۸ صبح، مرودشت. مسیر رو با نشان بفرستم؟ اطلاعات تماس و ابعاد زمین رو هم یادداشت کنم؟
  - کاربر: آره، و بگو برآورد ۲ میلیون.
  - دستیار: ثبت شد و پیش‌نویس برآورد ساختم؛ تأیید کنی برای مشتری بفرستم.
- **First useful outcome:** Visit scheduled and a quote drafted from one voice message.
- **Daily / weekly workflow:** Visit list, voice records. / Quotes and payments review.
- **Potential automation:** Evening reminder of tomorrow's visits; cheque due alerts.
- **Return / pay / leave:** Field records and quotes by voice; Business pays (bridge to Karbaft Business); Needs typing; breaks offline; mixes personal and office data.
- **Privacy concerns:** Medium: client land data
- **Evidence basis:** Karbaft business matrix (A1); E

## PERS-06. Zahra Mousavi (زهرا موسوی), 36, Razavi Khorasan (Mashhad)

**Homemaker managing family budget; two school-age children** [HYPOTHESIS]. Segments: IND-16, IND-17. Attributes: ATT-LS-05, ATT-DIG-02, ATT-INC-03, ATT-DEV-04, ATT-NET-02, ATT-REG-01, ATT-GOAL-07.

- **Background:** Tracks expenses in a notebook; compares prices across stores by phone calls. Income: Husband's salary (fixed, eroded by inflation). Device and network: Shared family phone; Mobile data, weak. Digital literacy: Low-medium.
- **Overlapping identities:** Parent, household CFO, caregiver for mother-in-law occasionally.
- **Goals:** Make the month last, plan meals, school logistics.
- **Frustrations:** Prices change weekly; kids' school messages arrive in groups.
- **Current software:** Bale, Eitaa groups, Digikala, Snapp Food occasionally (A§6).
- **Onboarding answers (in words):** Household size, monthly budget range, voice on, who else can see.
- **Needs / packs:** NEED-033, NEED-110, NEED-111, NEED-106, NEED-103, NEED-200 / PACK-14, PACK-16, PACK-18
- **Personalised home screen:** This week's meals, shopping list, bills due, 'photo of receipt' button.
- **First conversation (illustrative Persian):**
  - کاربر: امروز از بازار ۸۵۰ هزار تومن خرید کردم، مرغ و برنج و سبزی.
  - دستیار: ثبت کردم: خوراکی ۸۵۰ هزار. تا الان این ماه ۴ میلیون از ۶ میلیون سقف خوراکیت رفته. می‌خوای شام‌های بقیه‌ی هفته رو با مرغ و برنج که داری بچینم؟
  - کاربر: آره.
- **First useful outcome:** Spending logged and dinners for the week planned from what she has.
- **Daily / weekly workflow:** Log purchases, check list. / Meal plan and budget review.
- **Potential automation:** Bill due reminders; weekly list from the meal plan.
- **Return / pay / leave:** Shopping list and bill reminders; Only if it saves money; very low cap; Typing; unclear prices; ads.
- **Privacy concerns:** Medium: family finances
- **Evidence basis:** A§3 (inflation);E

## PERS-07. Maryam Hosseini (مریم حسینی), 44, Kerman

**Primary-school teacher (public school)** [HYPOTHESIS]. Segments: IND-13, IND-17. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-02, ATT-GOAL-14.

- **Background:** Prepares worksheets late at night, answers parent messages in the class group. Income: Civil-service salary. Device and network: Mid-range phone, school PC; Home Wi-Fi, school poor. Digital literacy: Medium.
- **Overlapping identities:** Teacher, mother, class group admin.
- **Goals:** Prepare lessons and quizzes quickly, communicate with parents.
- **Frustrations:** Group chat overload; no time for differentiated exercises.
- **Current software:** Shad (education portal, existence only; C), Bale, Eitaa.
- **Onboarding answers (in words):** Grades taught, curriculum, student names are kept out of prompts, formal tone.
- **Needs / packs:** NEED-019, NEED-020, NEED-005, NEED-013, NEED-203, NEED-223 / PACK-01, PACK-07, PACK-17
- **Personalised home screen:** Next lessons, quiz generator, parent-message drafts.
- **First conversation (illustrative Persian):**
  - کاربر: برای کلاس سوم ریاضی فصل کسر، یه برگه‌ی تمرین ۱۰ سؤالی با پاسخ بساز.
  - دستیار: ساختم: ۴ سؤال ساده، ۴ متوسط، ۲ چالشی، پاسخ جدا. می‌خوای نسخه‌ی چاپی بشه؟
  - کاربر: آره، و یه پیام کوتاه برای والدین بنویس که تمرین بدن.
  - دستیار: پیام رسمی ولی گرم نوشتم، ببین.
- **First useful outcome:** Worksheet with answers and a parent note in one conversation.
- **Daily / weekly workflow:** Lesson prep, messages. / Quiz creation, grading help.
- **Potential automation:** Weekly worksheet draft before Saturday class.
- **Return / pay / leave:** Weekly lesson and quiz drafts; Likely school or ministry procurement; personal free; Wrong curriculum alignment.
- **Privacy concerns:** Medium-high: students' names and grades
- **Evidence basis:** E;A§2

## PERS-08. Niloufar Ghasemi (نیلوفر قاسمی), 31, Tehran

**Freelance graphic designer, variable income** [HYPOTHESIS]. Segments: IND-11, IND-12. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-02, ATT-DEV-03, ATT-NET-03, ATT-GOAL-06.

- **Background:** Prices in toman, re-quotes every few weeks; handling tax is stressful. Income: Irregular; some foreign clients, mostly domestic. Device and network: Laptop + flagship phone; Fixed + mobile, VPN. Digital literacy: High.
- **Overlapping identities:** Freelancer, creative, landlord's tenant.
- **Goals:** Win clients, price in inflation, issue legal invoices.
- **Frustrations:** Lowball bids; late payments; Moodian confusion.
- **Current software:** Instagram (filtered; VPN), Bale for local clients.
- **Onboarding answers (in words):** Services, rate range, clients' currency, tax status unknown asks for a guide.
- **Needs / packs:** NEED-300, NEED-302, NEED-303, NEED-301, NEED-307, NEED-136 / PACK-13, PACK-11, PACK-12
- **Personalised home screen:** Open proposals, invoices due, rate sheet, tax deadlines.
- **First conversation (illustrative Persian):**
  - کاربر: مشتری می‌خواد لوگو و هویت بصری، بودجه‌ش کمه. پیشنهاد بنویس.
  - دستیار: نرخ سه بسته‌ات رو دارم. پیشنهاد دو گزینه‌ای نوشتم؛ قیمت‌ها بر اساس نرخ بازنگری‌شده‌ی دی‌ماهه. مبلغ رو تأیید می‌کنی؟
  - کاربر: ۱۵ میلیون برای بسته‌ی دوم.
  - دستیار: درج شد؛ یادآوری پیگیری ۳ روز بعد گذاشتم.
- **First useful outcome:** A priced proposal with follow-up in minutes.
- **Daily / weekly workflow:** Proposals, client messages. / Invoices, rate review.
- **Potential automation:** Follow-up reminders; monthly rate check.
- **Return / pay / leave:** Proposals and invoice reminders; Yes if clients convert (hypothesis); Generic proposals; tax advice that is wrong.
- **Privacy concerns:** Medium: client contracts
- **Evidence basis:** E;C (Moodian row)

## PERS-09. Dr Parviz Farhadi (دکتر پرویز فرهادی), 47, Gilan (Rasht)

**General physician with private clinic hours, continuing education** [HYPOTHESIS]. Segments: IND-10. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-03, ATT-NET-01, ATT-GOAL-05.

- **Background:** Wants help with literature summaries and CME logs, not with patient decisions. Income: Clinic + hospital shifts. Device and network: Laptop + phone; Stable. Digital literacy: Medium-high.
- **Overlapping identities:** Physician, clinic owner, parent.
- **Goals:** Keep up with guidelines, accredited CME hours, save note time.
- **Frustrations:** Evenings of paperwork; no trusted Persian summaries.
- **Current software:** Paziresh24 for patients (existence; C, unverified API), Snapp Doctor mentioned (A§6).
- **Onboarding answers (in words):** Profession verified by self-declaration, no patient names in prompts, citations required.
- **Needs / packs:** NEED-025, NEED-009, NEED-209, NEED-215, NEED-337, NEED-335 / PACK-10, PACK-21, PACK-24
- **Personalised home screen:** CME hours progress, reading list, note templates.
- **First conversation (illustrative Persian):**
  - کاربر: این مقاله‌ی راهنمای فشار خون رو خلاصه کن، فقط نکات تغییرکرده.
  - دستیار: خلاصه‌ی ۱۰ نکته‌ای با ارجاع به صفحه‌ها. این یک خلاصه‌ست و جایگزین قضاوت بالینی نیست.
  - کاربر: ساعت CME این ماه رو هم ثبت کن، ۴ ساعت.
  - دستیار: ثبت شد: جمع امسال ۲۸ از ۵۰ ساعت.
- **First useful outcome:** Guideline summary and CME log in one go.
- **Daily / weekly workflow:** Reading, notes. / CME review.
- **Potential automation:** CME deadline reminder; monthly reading digest.
- **Return / pay / leave:** CME tracking and guideline summaries; Willing; professional expense; Hallucinated drug doses; patient data leaving device.
- **Privacy concerns:** Very high: patient information never sent raw to models
- **Evidence basis:** E;D (health data)

## PERS-10. Reza Beigi (رضا بیگی), 27, Qom

**Owner of a small Instagram and Bale online shop (clothing)** [HYPOTHESIS]. Segments: IND-12, IND-08. Attributes: ATT-LS-04, ATT-DIG-03, ATT-INC-02, ATT-DEV-02, ATT-NET-02, ATT-GOAL-06.

- **Background:** Copies orders into a notebook; answers DMs late; wants a catalogue page. Income: Variable, daily sales. Device and network: Mid phone; Mobile data, VPN for Instagram. Digital literacy: Medium.
- **Overlapping identities:** Seller, young adult, supports parents.
- **Goals:** Sell more, answer faster, track orders.
- **Frustrations:** Orders lost across Instagram, Bale, calls; no stock tracking.
- **Current software:** Instagram, Bale, Divar for listings (C), Basalam not verified.
- **Onboarding answers (in words):** What he sells, channels, Karbaft shop link yes/no, SMS or Bale for customers.
- **Needs / packs:** NEED-304, NEED-138, NEED-135, NEED-302, NEED-317, NEED-306 / PACK-31, PACK-12, PACK-14
- **Personalised home screen:** Today's orders, unanswered messages, low-stock, post idea of the day.
- **First conversation (illustrative Persian):**
  - کاربر: مشتری میگه مانتو سایز ۴۰ موجوده؟ قیمتش رو هم می‌خواد.
  - دستیار: طبق فهرستت سایز ۴۰ دو تا مونده، ۹۸۰ هزار تومن. جواب آماده کنم؟
  - کاربر: آره، با آدرس پرداخت.
  - دستیار: پیش‌نویس آماده‌ست؛ ارسال با تأیید خودت.
- **First useful outcome:** Reply drafted from his stock list in seconds.
- **Daily / weekly workflow:** Orders, replies. / Stock and sales review.
- **Potential automation:** Low-stock alert; daily order summary.
- **Return / pay / leave:** Order list and reply drafts; Yes; direct revenue link (hypothesis); bridge to Karbaft shop module; Instagram blocked; missed DMs; too many tools.
- **Privacy concerns:** Medium: customer phone numbers
- **Evidence basis:** A§6 (Instagram, Bale); C

## PERS-11. Kazem Yousefi (کاظم یوسفی), 41, Alborz (Karaj)

**Full-time ride-hailing driver** [HYPOTHESIS]. Segments: IND-14. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-02, ATT-DEV-01, ATT-NET-02, ATT-GOAL-07.

- **Background:** Works 10-12 h/day; vehicle insurance and inspection dates keep catching him. Income: Daily variable earnings, fuel and fees. Device and network: Cheap phone on a car mount; Mobile data. Digital literacy: Medium-low.
- **Overlapping identities:** Driver, father, instalment debtor.
- **Goals:** Track real earnings, avoid fines, plan car upkeep.
- **Frustrations:** Does not know real profit after fuel/maintenance/instalment.
- **Current software:** Snapp or Tapsi driver app (C: no third-party API; deep links only), Bale.
- **Onboarding answers (in words):** Vehicle type, instalments, voice-only, mounting mode.
- **Needs / packs:** NEED-306, NEED-120, NEED-111, NEED-037, NEED-004, NEED-324 / PACK-14, PACK-25, PACK-36
- **Personalised home screen:** Today's net income, upcoming car dates, big mic button.
- **First conversation (illustrative Persian):**
  - کاربر: امروز ۱ میلیون و ۲۰۰ درآمد، ۳۵۰ هزار بنزین و غذا.
  - دستیار: ثبت شد. خالص امروز ۸۵۰ هزار. بیمه‌ی ماشینت ۹ روز دیگه تموم میشه؛ یادآوری بذارم؟
  - کاربر: آره.
- **First useful outcome:** Daily net profit and an insurance reminder by voice.
- **Daily / weekly workflow:** Log by voice. / Net profit summary.
- **Potential automation:** Car-paper expiry reminders; instalment due alerts.
- **Return / pay / leave:** Daily earnings and expense view; voice only while driving; Small subscription if it shows net profit; Typing while driving; battery drain.
- **Privacy concerns:** Medium: location history never stored beyond need
- **Evidence basis:** A§6 (Snapp); E

## PERS-12. Haj Khanom Soghra Dehghan (حاج‌خانم صغری دهقان), 68, Yazd

**Retired schoolteacher, lives with spouse** [HYPOTHESIS]. Segments: IND-20, IND-24. Attributes: ATT-LS-07, ATT-DIG-01, ATT-INC-01, ATT-ACC-01, ATT-DEV-01, ATT-NET-02, ATT-GOAL-13.

- **Background:** Uses phone for calls and voice messages in Bale; daughter set up reminders. Income: Pension. Device and network: Basic Android phone; Home Wi-Fi from daughter; low. Digital literacy: Low.
- **Overlapping identities:** Pensioner, grandmother, devout.
- **Goals:** Medication on time, prayer times, calling relatives, poetry.
- **Frustrations:** Typing is hard; she distrusts links; forgets pills.
- **Current software:** Bale voice messages, Aparat videos.
- **Onboarding answers (in words):** Done by daughter with her consent: name, medicines, voice speed slow.
- **Needs / packs:** NEED-004, NEED-108, NEED-044, NEED-308, NEED-310, NEED-328 / PACK-35, PACK-33, PACK-36
- **Personalised home screen:** Voice-only: big buttons 'medicine', 'prayer', 'call daughter', 'poem'.
- **First conversation (illustrative Persian):**
  - کاربر: (صوتی) خانم، ساعت چنده؟ قرصم رو خوردم؟
  - دستیار: (صوتی) ساعت ۹ و ربعه. قرص فشار صبحتون ثبت نشده. خوردید؟
  - کاربر: (صوتی) آره خوردم.
  - دستیار: (صوتی) ثبت کردم، دستتون درد نکنه. یه شعر حافظ بخونم؟
- **First useful outcome:** A spoken confirmation of today's medicine without typing.
- **Daily / weekly workflow:** Pills, prayer times. / Poem, family call.
- **Potential automation:** Medicine reminders; alert to daughter if missed twice.
- **Return / pay / leave:** Voice reminders and prayer times; Family pays; very small amount; Small text, failed voice recognition of her accent.
- **Privacy concerns:** Medium: health data; family members as co-users with consent
- **Evidence basis:** A§1-2 (older age, low AI use 16%);E

## PERS-13. Fatemeh Sharifi (فاطمه شریفی), 24, Khuzestan (Ahvaz)

**Recent graduate (accounting), job hunting** [HYPOTHESIS]. Segments: IND-06, IND-03. Attributes: ATT-LS-03, ATT-DIG-04, ATT-INC-03, ATT-DEV-02, ATT-NET-02, ATT-GOAL-02.

- **Background:** Sends CVs by Bale and email; no feedback; unsure of salary expectations. Income: None yet; family support. Device and network: Mid-range phone; Mobile data. Digital literacy: Medium-high.
- **Overlapping identities:** Graduate, daughter, learner.
- **Goals:** First job, a CV that works, interview confidence.
- **Frustrations:** Rejections without reasons; English CV uncertain.
- **Current software:** Jobinja, JobVision (C, API unverified), Bale.
- **Onboarding answers (in words):** Field, experience, target role, city, salary hope, English level.
- **Needs / packs:** NEED-027, NEED-028, NEED-029, NEED-031, NEED-208, NEED-009 / PACK-06, PACK-27, PACK-05
- **Personalised home screen:** Applications this week, interview practice, CV versions.
- **First conversation (illustrative Persian):**
  - کاربر: می‌خوام برای کارشناس حسابداری درخواست بدم، رزومه‌م ضعیفه.
  - دستیار: رزومه‌ت رو بفرست تا بخش‌ها رو قوی‌تر کنم. دو نسخه می‌سازم: فارسی و انگلیسی. سابقه‌ی کارآموزی داری؟
  - کاربر: ۳ ماه کارآموزی در شرکت بازرگانی.
  - دستیار: نوشتم؛ ببین و بگو کدوم دستاورد رو پررنگ‌تر کنم.
- **First useful outcome:** Two CV versions and a tracker for applications.
- **Daily / weekly workflow:** Applications, practice. / Follow-ups.
- **Potential automation:** Follow-up reminders after 7 days; weekly job-board checklist.
- **Return / pay / leave:** Application tracker and interview practice; Low; maybe after first salary; Job boards not integrated; generic answers.
- **Privacy concerns:** Medium: ID and CV data
- **Evidence basis:** A§3;C (Jobinja unverified);E

## PERS-14. Pouya Soltani (پویا سلطانی), 30, Tehran

**Software QA engineer preparing a study-abroad application** [HYPOTHESIS]. Segments: IND-05, IND-09. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-01, ATT-DEV-03, ATT-NET-03, ATT-GOAL-11.

- **Background:** Tracks 12 programs in a spreadsheet; recommendation letters and translation are the bottleneck. Income: Salary, savings for application fees. Device and network: Laptop + phone; Fixed, VPN. Digital literacy: High.
- **Overlapping identities:** Employee, applicant, son.
- **Goals:** Admission, language test score, document pack.
- **Frustrations:** Deadlines in other time zones; sanctions on fees and tests.
- **Current software:** Telegram groups via VPN, ChatGPT.
- **Onboarding answers (in words):** Target countries, tests, deadlines, redact passport numbers before AI.
- **Needs / packs:** NEED-032, NEED-009, NEED-213, NEED-029, NEED-207, NEED-040 / PACK-23, PACK-05, PACK-06
- **Personalised home screen:** Deadline board, document checklist, SOP draft status.
- **First conversation (illustrative Persian):**
  - کاربر: SOP رو برای دانشگاه تورنتو بازنویسی کن، اولین پاراگراف ضعیفه.
  - دستیار: اولین پاراگراف رو سه حالت نوشتم؛ هر کدوم رو به تجربه‌ی واقعی خودت وصل کردم. هیچ ادعایی اضافه نکردم. کدوم رو دوست داری؟
  - کاربر: دومی.
  - دستیار: ثبت شد؛ مهلت ارسال ۲۰ بهمن است، ۳ هفته مونده.
- **First useful outcome:** SOP rewrite plus deadline board in the first session.
- **Daily / weekly workflow:** Documents, SOP. / Deadline review.
- **Potential automation:** Deadline reminders in Jalali and Gregorian.
- **Return / pay / leave:** Pipeline of programs, documents and deadlines; High willingness hypothesised (E, A); Legal advice presented as certain; document leaks.
- **Privacy concerns:** Very high: passport and academic documents
- **Evidence basis:** A§7;E;D (sanctions friction)

## PERS-15. Gholamreza Bahrami (غلامرضا بهرامی), 52, Lorestan (rural)

**Farmer (orchard and wheat), village resident** [HYPOTHESIS]. Segments: IND-15. Attributes: ATT-LS-05, ATT-DIG-01, ATT-INC-02, ATT-ACC-01, ATT-DEV-01, ATT-NET-04, ATT-REG-02, ATT-REG-03.

- **Background:** Speaks Luri at home; uses voice messages; visits the town office for forms. Income: Seasonal, harvest based. Device and network: Basic phone; Intermittent, weak. Digital literacy: Low.
- **Overlapping identities:** Farmer, father, cooperative member.
- **Goals:** Know subsidy and procedure steps, keep records, weather and price awareness.
- **Frustrations:** Not sure which forms; weather and price news inaccurate.
- **Current software:** Bale voice messages; Eitaa groups.
- **Onboarding answers (in words):** Done by son: village, crops, voice only, dialect note.
- **Needs / packs:** NEED-004, NEED-123, NEED-128, NEED-331, NEED-327, NEED-026 / PACK-25, PACK-36, PACK-35
- **Personalised home screen:** Voice-only: 'what to do next', 'forms', 'notes'.
- **First conversation (illustrative Persian):**
  - کاربر: (صوتی) برای وام کشاورزی چه مدارکی لازمه؟
  - دستیار: (صوتی) مدارک عمومی این‌هاست، ولی جزئیات دقیق رو از بانک یا جهاد کشاورزی بپرس چون ممکنه تغییر کرده باشد. لیست رو برات ذخیره کنم؟
- **First useful outcome:** A saved checklist of documents to take to the bank.
- **Daily / weekly workflow:** Voice notes. / Reminders for office visits.
- **Potential automation:** Reminder with the saved checklist before a visit.
- **Return / pay / leave:** Voice answers about procedures even offline; Unlikely; family or cooperative pays; Needs data; text only.
- **Privacy concerns:** Medium
- **Evidence basis:** A§7 (villages 12% AI use);E (low evidence)

## PERS-16. Sina Moradi (سینا مرادی), 34, Tehran

**Accessibility: low-vision; works as a call-centre analyst** [HYPOTHESIS]. Segments: IND-24, IND-07. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-01, ATT-ACC-02, ATT-DEV-02, ATT-NET-01, ATT-GOAL-14.

- **Background:** Relies on TalkBack-style reading. Government PDFs and screenshots are the hard part. Income: Salary. Device and network: Phone with screen reader, laptop; Stable. Digital literacy: High with assistive tech.
- **Overlapping identities:** Employee, user with visual impairment.
- **Goals:** Read documents, fill forms, keep appointments.
- **Frustrations:** PDFs unreadable; bank apps with captchas.
- **Current software:** Bale, Neshan (C), screen reader.
- **Onboarding answers (in words):** Screen reader on, voice output, spoken confirmations, simple layout.
- **Needs / packs:** NEED-339, NEED-004, NEED-212, NEED-022, NEED-215, NEED-209 / PACK-35, PACK-36, PACK-07
- **Personalised home screen:** Linear list; every item labelled; a 'read this' button.
- **First conversation (illustrative Persian):**
  - کاربر: این عکس نامه‌ی بانک رو بخون و بگو چی ازم می‌خوان.
  - دستیار: نامه می‌گه تا ۲۵ آذر برای تمدید ضمانت‌نامه مراجعه کنی. شماره و تاریخ رو برات علامت می‌زنم. یادآوری بذارم؟
  - کاربر: آره.
- **First useful outcome:** A spoken reading of a bank letter with a deadline reminder.
- **Daily / weekly workflow:** Reading, reminders. / Admin tasks.
- **Potential automation:** Deadline reminders; spoken daily brief.
- **Return / pay / leave:** Describe and read documents aloud; Yes; high value; Inaccessible UI; unlabeled buttons.
- **Privacy concerns:** High
- **Evidence basis:** E;D (accessibility)

## PERS-17. Arash Jalali (آرش جلالی), 25, Tehran

**Content creator (video and short posts) and part-time editor** [HYPOTHESIS]. Segments: IND-12, IND-22. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-02, ATT-DEV-02, ATT-NET-03, ATT-GOAL-06.

- **Background:** Posts on Instagram via VPN and Aparat; subtitles take hours. Income: Variable, sponsorships. Device and network: Flagship phone, laptop; VPN-dependent. Digital literacy: High.
- **Overlapping identities:** Creator, editor, brand.
- **Goals:** Post consistently, grow, subtitles, brand voice.
- **Frustrations:** Platform access shifts; writing hashtags and captions by hand.
- **Current software:** Instagram (filtered), Aparat, Bale channel.
- **Onboarding answers (in words):** Niche, voice sample, posting days, VPN reliance noted.
- **Needs / packs:** NEED-135, NEED-136, NEED-139, NEED-322, NEED-321, NEED-137 / PACK-12, PACK-11, PACK-29
- **Personalised home screen:** This week's posting calendar, drafts, subtitle tool.
- **First conversation (illustrative Persian):**
  - کاربر: هفته‌ی بعد برای آموزش ادیت ویدیو ۵ پست بساز.
  - دستیار: تقویم ۵ روزه نوشتم. هر پست کپشن و هشتگ داره. با لحن خودت مطابقش کردم. زمان انتشار رو براساس روزهای قبلی گذاشتم.
  - کاربر: روز سوم رو عوض کن به ریلز.
  - دستیار: شد؛ پیش‌نویس‌ها ذخیره‌ی پیش‌نویس هستند و منتشر نمی‌شن.
- **First useful outcome:** Five-post calendar with captions that sound like him.
- **Daily / weekly workflow:** Drafts. / Calendar.
- **Potential automation:** Weekly calendar draft each Thursday.
- **Return / pay / leave:** Content calendar and subtitle draft; Yes if output quality high; Instagram blocked; captions that read like a translation.
- **Privacy concerns:** Medium
- **Evidence basis:** A§6 (Aparat, Instagram);E

## PERS-18. Samira Akbari (سمیرا اکبری), 40, Mazandaran (Sari)

**Mother of two; supports a child's school and exam preparation** [HYPOTHESIS]. Segments: IND-17, IND-07. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-02, ATT-GOAL-09.

- **Background:** Works until 16:00, helps with maths at night, manages a school class group. Income: Office salary. Device and network: Mid phone; Mobile data. Digital literacy: Medium.
- **Overlapping identities:** Mother, employee, group admin.
- **Goals:** Homework help, school communications, screen-time control.
- **Frustrations:** Doesn't know the new curriculum; group messages pile up.
- **Current software:** Shad (existence, C), Bale, Eitaa.
- **Onboarding answers (in words):** Children ages, school grade, parental controls on, teen mode.
- **Needs / packs:** NEED-103, NEED-013, NEED-107, NEED-106, NEED-104, NEED-223 / PACK-17, PACK-01, PACK-16
- **Personalised home screen:** Kids' deadlines, homework helper, school messages digest.
- **First conversation (illustrative Persian):**
  - کاربر: پسرم ششم ابتداییه، تقسیم اعشاری رو نمی‌فهمه. چطور توضیح بدم؟
  - دستیار: با مثال پول ساده می‌گم: ... بعد سه تمرین کوتاه می‌سازم. جوابش رو جدا نگه می‌دارم که اول خودش حل کنه.
  - کاربر: خوبه.
- **First useful outcome:** A short parent-friendly explanation plus exercises.
- **Daily / weekly workflow:** Homework help. / School digest.
- **Potential automation:** Weekly reminder of tests from the school group digest.
- **Return / pay / leave:** Child's schedule and parent summaries; Yes for child safety and school help; Wrong homework answers; child sees unsafe content.
- **Privacy concerns:** High: child's data
- **Evidence basis:** E;D (minors)

## PERS-19. Saeed Kazemi (سعید کاظمی), 45, Isfahan

**Employee and family caregiver for a parent with chronic illness** [HYPOTHESIS]. Segments: IND-19, IND-07. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-01, ATT-GOAL-13.

- **Background:** Father has diabetes and heart medication; Saeed calls at lunch break to check. Income: Salary, medical costs. Device and network: Mid-high phone; Stable. Digital literacy: Medium.
- **Overlapping identities:** Son, employee, caregiver.
- **Goals:** Medication schedule, appointments, safety checks, costs.
- **Frustrations:** Forgotten doses; lab results in photos.
- **Current software:** Snapp Doctor, Paziresh24 (C, unverified API) for bookings, Bale.
- **Onboarding answers (in words):** Care recipient and consent, medicines list entered by Saeed, caregiver sharing with sister.
- **Needs / packs:** NEED-105, NEED-044, NEED-042, NEED-043, NEED-106, NEED-231 / PACK-35, PACK-21, PACK-16
- **Personalised home screen:** Dad's meds today, next appointment, lab folder.
- **First conversation (illustrative Persian):**
  - کاربر: نوبت دکتر قلب پدرم ۱۵ دی ساعت ۱۰ صبحه. یادآوری بذار و آزمایش‌ها رو جمع کن.
  - دستیار: ثبت شد؛ دو روز قبلش یادآوری و یک روز قبل لیست آزمایش‌ها رو می‌فرستم. به خواهرت هم اطلاع بدم؟
- **First useful outcome:** Appointment, folder and reminder chain for his father.
- **Daily / weekly workflow:** Medicine check. / Refill review.
- **Potential automation:** Medication reminder; refill alert; missed-dose alert to caregiver.
- **Return / pay / leave:** Medication and appointment schedule shared with his sister; Yes; reduces anxiety; Medical advice presented as certain; data shared without consent.
- **Privacy concerns:** Very high: parent's health data, consent of parent
- **Evidence basis:** E;D

## PERS-20. Elham and Kian (الهام و کیان), 28, Tehran

**Newlyweds (office worker and engineer) setting up a home** [HYPOTHESIS]. Segments: IND-18, IND-07. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-01, ATT-DEV-02, ATT-NET-01, ATT-GOAL-10, ATT-GOAL-07.

- **Background:** Renting after the wedding; planning furniture purchases via instalments. Income: Two salaries, rent. Device and network: Two phones; Stable. Digital literacy: High.
- **Overlapping identities:** Couple, employees, tenants.
- **Goals:** Shared budget, rent contract, big purchases, family events.
- **Frustrations:** Which instalments are affordable; tracking code for rental.
- **Current software:** Digikala, Torob, Divar (C), Bale family group.
- **Onboarding answers (in words):** Couple-shared space, joint budget, privacy between partners.
- **Needs / packs:** NEED-238, NEED-232, NEED-033, NEED-117, NEED-224, NEED-113 / PACK-16, PACK-26, PACK-14
- **Personalised home screen:** Joint budget, rent date, wish-list with prices.
- **First conversation (illustrative Persian):**
  - کاربر: می‌خوایم یخچال ۴۰ میلیونی قسطی بخریم، شدنیه؟
  - دستیار: با درآمد مشترک و اجاره‌ی ۱۵ میلیونتون، قسط ۱۲ ماهه‌ی حدود ۴ میلیون یعنی ۱۱٪ درآمد. شدنیه ولی سود قسط رو هم حساب کنیم.
- **First useful outcome:** A clear instalment affordability number.
- **Daily / weekly workflow:** Shared notes. / Budget check.
- **Potential automation:** Instalment due alerts.
- **Return / pay / leave:** Shared plan and ledger; Yes, small; Two accounts that do not sync.
- **Privacy concerns:** Medium: couple's finances
- **Evidence basis:** E

## PERS-21. Nader Shafiei (نادر شفیعی), 35, Tehran

**Retail investor and engineer** [HYPOTHESIS]. Segments: IND-21, IND-09. Attributes: ATT-LS-04, ATT-DIG-04, ATT-INC-01, ATT-DEV-02, ATT-NET-03, ATT-GOAL-07.

- **Background:** Checks prices several times a day across apps; fears pump-and-dump messages. Income: Salary + savings in gold and currency. Device and network: Phone; Stable. Digital literacy: High.
- **Overlapping identities:** Employee, investor.
- **Goals:** Gold and currency tracking, avoid scams.
- **Frustrations:** Price sources vary; Telegram tips.
- **Current software:** TGJU, Bonbast (C: no single verified API).
- **Onboarding answers (in words):** Assets in rough terms, alert rules, risk disclaimers on.
- **Needs / packs:** NEED-036, NEED-038, NEED-317, NEED-035, NEED-337, NEED-324 / PACK-15, PACK-14, PACK-34
- **Personalised home screen:** Gold and dollar widgets, alert list.
- **First conversation (illustrative Persian):**
  - کاربر: اگه طلای ۱۸ از ۷ میلیون رد شد بهم خبر بده.
  - دستیار: قانون ساخته شد: اگر قیمت منبع‌های معتبر از ۷ میلیون گذشت پیام می‌فرستم. توجه: این پیشنهاد خرید و فروش نیست.
- **First useful outcome:** A price alert with disclaimer.
- **Daily / weekly workflow:** Alerts. / Review.
- **Potential automation:** Threshold alerts.
- **Return / pay / leave:** Alerts and honest uncertainty; Yes if alerts reliable; Fake prices, investment advice.
- **Privacy concerns:** High: asset information
- **Evidence basis:** C (rate feeds unverified);E

## PERS-22. Hassan Amiri (حسن امیری), 39, Fars (Shiraz)

**Self-employed electrician and installer** [HYPOTHESIS]. Segments: IND-14, IND-08. Attributes: ATT-LS-05, ATT-DIG-02, ATT-INC-02, ATT-DEV-01, ATT-NET-02, ATT-GOAL-06.

- **Background:** Takes jobs by phone call and Bale; forgets who still owes him. Income: Daily cash, some contracts. Device and network: Cheap phone; Mobile data. Digital literacy: Low-medium.
- **Overlapping identities:** Tradesperson, father.
- **Goals:** Remember jobs, estimates, who owes him.
- **Frustrations:** Cannot track estimates; no invoices.
- **Current software:** Bale, Divar ads (C, Kenar API unverified).
- **Onboarding answers (in words):** Voice-first; ask 'what do you do' only; link to business space later.
- **Needs / packs:** NEED-026, NEED-306, NEED-022, NEED-324, NEED-304, NEED-004 / PACK-31, PACK-36, PACK-14
- **Personalised home screen:** Today's jobs, who owes me, a mic button.
- **First conversation (illustrative Persian):**
  - کاربر: (صوتی) فردا خونه‌ی آقای صادقی سیم‌کشی، ۳ میلیون برآورد.
  - دستیار: ثبت کردم. بقیه‌ی طلبت از آقای رحیمی ۱ میلیون هنوز باقیه؛ یادآوری کنم بهش پیام بدی؟
- **First useful outcome:** Job and debt log by voice.
- **Daily / weekly workflow:** Voice log. / Who owes me.
- **Potential automation:** Debt reminder drafts.
- **Return / pay / leave:** Voice job log and customer list; Small monthly; Typing; forms.
- **Privacy concerns:** Low-medium
- **Evidence basis:** E;A§7

## PERS-23. Hasti and her mother (هستی (نوجوان) و مادرش), 15, Fars (Shiraz)

**Teenager in grade 9 with parent-set policy** [HYPOTHESIS]. Segments: IND-23, IND-01. Attributes: ATT-LS-02, ATT-DIG-04, ATT-INC-03, ATT-DEV-02, ATT-NET-02.

- **Background:** Wants a private space but within family rules; mother sets topic limits. Income: None. Device and network: Own phone with parent controls; Mobile data. Digital literacy: High.
- **Overlapping identities:** Teen, daughter, student.
- **Goals:** Homework, hobbies, privacy.
- **Frustrations:** Overbearing filters; harassment risk online.
- **Current software:** Instagram (filtered), Bale, Aparat.
- **Onboarding answers (in words):** Age, parent consent step, rules shown to the teen, crisis resources.
- **Needs / packs:** NEED-013, NEED-141, NEED-230, NEED-205, NEED-107, NEED-008 / PACK-01, PACK-34, PACK-17
- **Personalised home screen:** Homework, fun, 'ask me anything safe'.
- **First conversation (illustrative Persian):**
  - کاربر: می‌تونی تکلیف شیمی رو بهم توضیح بدی؟
  - دستیار: حتماً. اول بگو کجاش گیر کردی؟ جواب رو مستقیم نمی‌گم تا خودت بتونی حلش کنی.
- **First useful outcome:** A guided homework explanation.
- **Daily / weekly workflow:** Homework. / Quiz.
- **Potential automation:** Gentle study reminders.
- **Return / pay / leave:** Homework help that explains; Parent decides; Over-monitoring; unsafe content.
- **Privacy concerns:** Minor: age-appropriate; parent policy visible to teen
- **Evidence basis:** E;D (minors)

## PERS-24. Dr Niloufar Abbasi (دکتر نیلوفر عباسی), 27, Tehran

**PhD student (electrical engineering)** [HYPOTHESIS]. Segments: IND-04, IND-05. Attributes: ATT-LS-03, ATT-DIG-05, ATT-INC-03, ATT-DEV-03, ATT-NET-03, ATT-GOAL-05.

- **Background:** Reads English papers and writes in both languages. Income: Stipend. Device and network: Laptop; Fixed + VPN. Digital literacy: Expert.
- **Overlapping identities:** Researcher, applicant.
- **Goals:** Papers, citations, thesis chapter, deadlines.
- **Frustrations:** Fake citations; Persian academic style.
- **Current software:** ChatGPT, Telegram groups via VPN.
- **Onboarding answers (in words):** Field, writing style, citations required, no upload of unpublished text.
- **Needs / packs:** NEED-017, NEED-240, NEED-009, NEED-016, NEED-031, NEED-337 / PACK-04, PACK-05, PACK-03
- **Personalised home screen:** Thesis chapters, deadlines, reading list.
- **First conversation (illustrative Persian):**
  - کاربر: فصل دوم پایان‌نامه‌م رو ساختار بده.
  - دستیار: سه ساختار پیشنهاد می‌دم و فقط منابعی که واقعاً وجود دارن ارجاع می‌دم؛ اگر ندارم می‌گم «پیدا نکردم».
- **First useful outcome:** A chapter outline with verified references only.
- **Daily / weekly workflow:** Writing. / Chapter progress.
- **Potential automation:** Weekly progress reminder.
- **Return / pay / leave:** Source finding with real citations; Yes for good citations; Fabricated references.
- **Privacy concerns:** Medium: unpublished research
- **Evidence basis:** E;B (competitors)

## PERS-25. Bahar Taheri (بهار طاهری), 33, Tehran

**Salaried tenant who needs the rental contract and tracking code** [HYPOTHESIS]. Segments: IND-07, IND-18. Attributes: ATT-LS-04, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-01, ATT-GOAL-10.

- **Background:** Landlord resists issuing the code because of tax exposure; she needs the code for a housing-deposit loan. Income: Salary. Device and network: Mid phone; Stable. Digital literacy: Medium.
- **Overlapping identities:** Tenant, employee.
- **Goals:** Sign safely, get the code, avoid unfair terms.
- **Frustrations:** Unclear process; foreign-national exclusion not relevant to her but to a friend.
- **Current software:** Divar for listings (C), Bale.
- **Onboarding answers (in words):** City, contract stage, documents she already has.
- **Needs / packs:** NEED-232, NEED-130, NEED-129, NEED-234, NEED-212, NEED-123 / PACK-26, PACK-24, PACK-25
- **Personalised home screen:** Rental timeline, documents, questions to ask the landlord.
- **First conversation (illustrative Persian):**
  - کاربر: مالک می‌گه کد رهگیری لازم نیست. چیکار کنم؟
  - دستیار: طبق گزارش‌های خبری ثبت قرارداد در سامانه‌ی کد رهگیری برای وام ودیعه لازمه. من حقوقی نمی‌دم؛ لیست سؤال‌ها و مدارکی که باید ازش بخوای رو آماده می‌کنم. می‌خوای؟
- **First useful outcome:** Checklist and negotiation script for the landlord.
- **Daily / weekly workflow:** n/a / Deadline watch.
- **Potential automation:** Reminder for rent increase and renewal dates.
- **Return / pay / leave:** Clause-by-clause explanation and dates; Yes, once; Legal claims that sound too certain.
- **Privacy concerns:** High
- **Evidence basis:** E (Khodnevis/Katib: SECONDARY)

## PERS-26. Akbar Azizi (اکبر عزیزی), 47, Hamadan

**Government office clerk** [HYPOTHESIS]. Segments: IND-07. Attributes: ATT-LS-05, ATT-DIG-02, ATT-INC-01, ATT-DEV-01, ATT-NET-02, ATT-GOAL-14.

- **Background:** Writes official letters; helps relatives with e-services. Income: Fixed civil-service salary. Device and network: Cheap phone; Mobile data. Digital literacy: Low-medium.
- **Overlapping identities:** Employee, father.
- **Goals:** Letters, e-services, deadlines.
- **Frustrations:** Portals break; SMS codes fail.
- **Current software:** Bale, Eitaa groups.
- **Onboarding answers (in words):** Formal tone, big text.
- **Needs / packs:** NEED-020, NEED-127, NEED-123, NEED-201, NEED-022, NEED-210 / PACK-07, PACK-25, PACK-16
- **Personalised home screen:** Letters, deadlines.
- **First conversation (illustrative Persian):**
  - کاربر: نامه‌ی رسمی درخواست مرخصی بنویس.
  - دستیار: نوشتم: «احتراماً...». تاریخ شمسی رو بزن تا تکمیل کنم.
- **First useful outcome:** A formal letter in seconds.
- **Daily / weekly workflow:** Letters. / Deadlines.
- **Potential automation:** Expiry reminders for ID cards.
- **Return / pay / leave:** Formal letters and e-service guides; Low; Text too long; complicated menus.
- **Privacy concerns:** Medium
- **Evidence basis:** E

## PERS-27. Mehrdad Fathi (مهرداد فتحی), 50, Gilan (Rasht)

**Small-factory manager and owner** [HYPOTHESIS]. Segments: IND-08, IND-07. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-02, ATT-DEV-02, ATT-NET-01, ATT-GOAL-06.

- **Background:** Owns a workshop; uses Karbaft Business for operations and wants a personal assistant on the side. Income: Business profits. Device and network: Phone + office PC; Stable. Digital literacy: Medium.
- **Overlapping identities:** Owner, father.
- **Goals:** Personal side of business: tax, cheques, family, decisions.
- **Frustrations:** Cheque due dates; decisions with incomplete info.
- **Current software:** Bale, a spreadsheet.
- **Onboarding answers (in words):** Business link on; keep personal and business memory separate.
- **Needs / packs:** NEED-020, NEED-022, NEED-037, NEED-207, NEED-302, NEED-134 / PACK-31, PACK-08, PACK-14
- **Personalised home screen:** Cheques due, decisions list, family calendar.
- **First conversation (illustrative Persian):**
  - کاربر: چک ۲۰۰ میلیونی سر ماه رو یادم بنداز و بگو نقدینگی کافیه؟
  - دستیار: یادآوری ثبت شد. برای نقدینگی باید ورودی و خروجی این ماه رو ببینم؛ می‌خوای از فضای کسب‌وکار بخونم؟ (دسترسی با تأیید تو).
- **First useful outcome:** Cheque reminder and a consented cashflow look.
- **Daily / weekly workflow:** Decisions. / Cheques.
- **Potential automation:** Cheque alerts.
- **Return / pay / leave:** Bridge between personal and business; Yes; Mixing business data into personal memory.
- **Privacy concerns:** High: business and family finances separated
- **Evidence basis:** Karbaft business matrix; E

## PERS-28. Shirin Nikkhah (شیرین نیکخواه), 33, Razavi Khorasan (Mashhad)

**Home cook and fitness hobbyist** [HYPOTHESIS]. Segments: IND-22, IND-16. Attributes: ATT-LS-04, ATT-DIG-03, ATT-INC-03, ATT-DEV-02, ATT-NET-02, ATT-GOAL-13.

- **Background:** Wants realistic plans on a budget. Income: Spouse's. Device and network: Mid phone; Mobile data. Digital literacy: Medium.
- **Overlapping identities:** Homemaker, hobbyist.
- **Goals:** Healthy eating, workouts, trackers.
- **Frustrations:** Fads; supplement claims.
- **Current software:** Aparat, Instagram.
- **Onboarding answers (in words):** Health basics, allergies, budget.
- **Needs / packs:** NEED-100, NEED-101, NEED-205, NEED-321, NEED-110, NEED-102 / PACK-20, PACK-18, PACK-27
- **Personalised home screen:** Workout today, meals, habit tracker.
- **First conversation (illustrative Persian):**
  - کاربر: برنامه‌ی ورزش ۳ روز در هفته بدون وسیله.
  - دستیار: پیشنهاد سبک ۳ روزه دادم. اگه بیماری یا مشکل مفصلی داری قبلش با پزشک مشورت کن.
- **First useful outcome:** A workout plan she can start tomorrow.
- **Daily / weekly workflow:** Workout. / Meals.
- **Potential automation:** Habit nudges.
- **Return / pay / leave:** Workout and meal plan; Low; Unsafe diet advice.
- **Privacy concerns:** Medium
- **Evidence basis:** E

## PERS-29. Uncle Mansour (عمو منصور), 62, Tehran

**Retired civil servant, scam-exposed older adult** [HYPOTHESIS]. Segments: IND-20. Attributes: ATT-LS-07, ATT-DIG-01, ATT-INC-01, ATT-DEV-01, ATT-NET-02, ATT-GOAL-12.

- **Background:** Received a fake bank SMS and nearly clicked. Wants someone to ask first. Income: Pension. Device and network: Basic phone; Wi-Fi. Digital literacy: Low.
- **Overlapping identities:** Retired, grandfather.
- **Goals:** Check suspicious messages, know what to do after fraud.
- **Frustrations:** Fear of phones; fake links.
- **Current software:** Bale.
- **Onboarding answers (in words):** Daughter helped; trusted contacts.
- **Needs / packs:** NEED-227, NEED-228, NEED-219, NEED-220, NEED-214, NEED-004 / PACK-34, PACK-35, PACK-25
- **Personalised home screen:** One button: 'check this message'.
- **First conversation (illustrative Persian):**
  - کاربر: این پیامک رو بانک فرستاده؟ لینک داره.
  - دستیار: احتمال کلاه‌برداری بالاست: لینک رسمی بانک نیست. روش نزن. هیچ رمزی نده. اگه خواستی با شماره‌ی پشت کارت‌ت تماس بگیر.
- **First useful outcome:** A clear safe/unsafe answer with next steps.
- **Daily / weekly workflow:** Check messages. / Safety tips.
- **Potential automation:** Warnings for known scam patterns.
- **Return / pay / leave:** A calm second opinion on messages; Family pays; Alarming language; jargon.
- **Privacy concerns:** High
- **Evidence basis:** E;D

## PERS-30. Omid Vakili (امید وکیلی), 23, Isfahan

**Student with part-time job and BNPL instalments** [HYPOTHESIS]. Segments: IND-03, IND-06. Attributes: ATT-LS-03, ATT-DIG-04, ATT-INC-02, ATT-DEV-02, ATT-NET-02, ATT-GOAL-07.

- **Background:** Bought a phone and a laptop on instalments in one month. Income: Part-time pay. Device and network: Mid phone; Mobile data. Digital literacy: High.
- **Overlapping identities:** Student, worker.
- **Goals:** Not get trapped by instalments.
- **Frustrations:** Overlapping due dates.
- **Current software:** Digikala, SnappPay (company-reported, A§6).
- **Onboarding answers (in words):** Income range; instalment list.
- **Needs / packs:** NEED-117, NEED-037, NEED-033, NEED-324, NEED-113, NEED-202 / PACK-14, PACK-19, PACK-34
- **Personalised home screen:** Instalment calendar.
- **First conversation (illustrative Persian):**
  - کاربر: سه تا قسط دارم، ببین از پسشون برمیام؟
  - دستیار: جمع قسط‌ها ماهی ۶ میلیونه و ۴۰٪ درآمدته. پیشنهاد: قسط ۲ رو زودتر تسویه کن؛ جزئیات رو نشونت بدم؟
- **First useful outcome:** Instalment due calendar and load percentage.
- **Daily / weekly workflow:** n/a / Check.
- **Potential automation:** Due alerts.
- **Return / pay / leave:** Instalment ledger; Small; Judgmental tone.
- **Privacy concerns:** Medium
- **Evidence basis:** A§6 (BNPL scale: SnappPay);E

## PERS-31. Haj Agha Ebrahim (حاج‌آقا ابراهیم), 58, Qom

**Shopkeeper with strong cultural and religious practice** [HYPOTHESIS]. Segments: IND-22, IND-20. Attributes: ATT-LS-06, ATT-DIG-02, ATT-INC-02, ATT-DEV-01, ATT-NET-02, ATT-GOAL-12.

- **Background:** Relies on prayer times and the Hijri/Jalali calendar for shop hours and occasions. Income: Shop income. Device and network: Mid-low phone; Mobile data. Digital literacy: Low-medium.
- **Overlapping identities:** Shopkeeper, father.
- **Goals:** Prayer times, calendars, occasions, poetry.
- **Frustrations:** Date mismatches; careful sourcing needed for religious questions.
- **Current software:** Eitaa, Bale.
- **Onboarding answers (in words):** City, school (jurisprudence reference) for prayer times; sourcing preferences.
- **Needs / packs:** NEED-308, NEED-309, NEED-310, NEED-311, NEED-312, NEED-314 / PACK-33, PACK-29, PACK-16
- **Personalised home screen:** Prayer times today, calendar, occasion.
- **First conversation (illustrative Persian):**
  - کاربر: اذان مغرب امروز قم چه ساعتیه؟
  - دستیار: ۱۷:۰۸. این زمان را محاسبه‌ی داخلی دقیق شهر شما است و به‌صورت آفلاین هم کار می‌کند.
- **First useful outcome:** Prayer time offline.
- **Daily / weekly workflow:** Prayer times. / Occasions.
- **Potential automation:** Adhan reminders.
- **Return / pay / leave:** Prayer times, calendar and occasions; Low; Wrong religious statements.
- **Privacy concerns:** Medium
- **Evidence basis:** C (own prayer times); E

## PERS-32. Leila Montazeri (لیلا منتظری), 30, Zanjan

**Salaried employee and careful shopper** [HYPOTHESIS]. Segments: IND-07, IND-16. Attributes: ATT-LS-04, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-02, ATT-GOAL-07.

- **Background:** Compares products on Digikala and Torob manually. Income: Salary. Device and network: Mid phone; Mobile data. Digital literacy: Medium.
- **Overlapping identities:** Employee, shopper.
- **Goals:** Buy smart, avoid second-hand traps.
- **Frustrations:** Fluctuating prices.
- **Current software:** Digikala, Torob, Divar (C).
- **Onboarding answers (in words):** Typical budget, categories.
- **Needs / packs:** NEED-113, NEED-114, NEED-115, NEED-116, NEED-317, NEED-326 / PACK-19, PACK-14, PACK-34
- **Personalised home screen:** Wish list with price notes.
- **First conversation (illustrative Persian):**
  - کاربر: این لپ‌تاپ رو بخرم یا صبر کنم؟
  - دستیار: طبق قیمت‌هایی که تا الان ثبت کردم نوسان ۸٪ ماهانه داره. می‌خوای هشدار بذارم برای زیر ۳۵ میلیون؟
- **First useful outcome:** Price alert and a recommendation with reasons.
- **Daily / weekly workflow:** n/a / Check.
- **Potential automation:** Price alerts.
- **Return / pay / leave:** Price memory and product comparison; Low; Fake reviews.
- **Privacy concerns:** Low
- **Evidence basis:** C (Torob no official API)

## PERS-33. Kamran Rahimi (کامران رحیمی), 37, Hormozgan (Bandar Abbas)

**Traveller and family trip planner (employee)** [HYPOTHESIS]. Segments: IND-22, IND-07. Attributes: ATT-LS-05, ATT-DIG-03, ATT-INC-01, ATT-DEV-02, ATT-NET-02, ATT-GOAL-14.

- **Background:** Plans a Nowruz trip across provinces. Income: Salary. Device and network: Mid phone; Mobile data. Digital literacy: Medium.
- **Overlapping identities:** Employee, father.
- **Goals:** Domestic trips, routes, car papers.
- **Frustrations:** Holiday crowds; booking friction.
- **Current software:** Neshan, Snapp, Alibaba.ir (C, API unverified).
- **Onboarding answers (in words):** Family size, budget, preferences.
- **Needs / packs:** NEED-119, NEED-118, NEED-120, NEED-142, NEED-122, NEED-121 / PACK-22, PACK-25, PACK-16
- **Personalised home screen:** Next trip, route, documents checklist.
- **First conversation (illustrative Persian):**
  - کاربر: نوروز ۴ روز با خانواده بریم شمال، بودجه ۲۰ میلیون.
  - دستیار: پیش‌نویس سفر ۴ روزه با بودجه نوشتم؛ قیمت‌ها را خودت از سایت رزرو چک کن چون من قیمت زنده ندارم.
- **First useful outcome:** A trip draft with a budget.
- **Daily / weekly workflow:** n/a / n/a
- **Potential automation:** Pre-trip reminders.
- **Return / pay / leave:** Trip plans and car-paper reminders; Low; Outdated hotel info.
- **Privacy concerns:** Low
- **Evidence basis:** C (Neshan; travel APIs unverified)

## Open questions

- Which 8-10 of these personas should be validated first by real interviews (the segment ranking in `data/prioritization-segments.csv` is itself a hypothesis)?
- How should the shared family device (ATT-DEV-04) and caregiver-set-up cases (PERS-12, PERS-15, PERS-29) handle consent when someone else completes onboarding?
- Which Iranian STT/TTS providers can serve voice-first personas (PERS-12, PERS-15, PERS-16, PERS-05)? No provider was verified in the research.
- Do creators and sellers (PERS-10, PERS-17) accept Bale and a PWA as primary channels given Instagram's filtering?
- What age and consent rules apply to minors (PERS-01, PERS-23)? See research D.
- Which personas overlap Karbaft Business owners (PERS-05, PERS-10, PERS-22, PERS-27) and should be served by the business workspace instead?

## Sources

- Research A (demographics, AI adoption ISPA 2025, platforms, shutdowns); Research B (competitors); Research C (integrations: no confirmed end-user account APIs); Research D (legal, minors, health data); Research E (needs evidence, rental tracking code).
- Registry: `data/segments.csv`, `data/attributes.csv`, `data/needs.csv`, `data/feature-packs.csv`.
