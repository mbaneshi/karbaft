# Needs catalog (کاتالوگ نیازها)

Normalized catalog of **171 needs** across 32 life domains. Source of truth: [`data/needs.csv`](data/needs.csv) (27 fields per need, incl. job-to-be-done, trigger, current solution, Iranian context, AI vs software vs automation opportunity, privacy/safety, WTP, retention, Karbaft existing/missing, priority, confidence, sources). This page is a generated index; do not edit by hand (see [methodology.md](methodology.md#regeneration)).

Reading key: **Pri** = proposed product priority (P0 first release … later); **Conf** = evidence grade (A named source with number, B qualitative credible source, C reasoned inference, D hypothesis); **Saf** = safety risk 1-4; **Prv** = privacy sensitivity 1-4; **High-seg** = number of segments (of 25) scoring the need 3 or 4.

## DOM-01 — Personal identity and profile (هویت و پروفایل شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-001 | Be known without re-explaining: persistent personal context across sessions | می‌خوام هر بار از اول خودم و شرایطم رو توضیح ندم؛ دستیار منو بشناسه | daily | P0 | C | 2 | 4 | 18 | CAP-022, CAP-023, CAP-031, CAP-044 |
| NEED-002 | See, edit, export and delete what the assistant knows about me | می‌خوام ببینم دستیار چی درباره‌ام می‌دونه و هر وقت خواستم پاکش کنم | monthly | P0 | C | 1 | 4 | 3 | CAP-023, CAP-038, CAP-044, CAP-045, CAP-046 |
| NEED-003 | Be understood and answered in my own register: colloquial Persian, mixed Finglish/English, and non-Persian mother tongues | می‌خوام به زبان خودم حرف بزنم: محاوره‌ای، فینگلیش، یا حتی لهجه و زبان مادری | daily | P0 | B | 1 | 2 | 23 | CAP-004, CAP-008, CAP-009, CAP-022 |
| NEED-004 | Voice-first, large-type, low-literacy interaction for people who cannot or will not type | با صدا کار کنم؛ تایپ کردن برام سخته یا وقتش رو ندارم | daily | P1 | D | 2 | 3 | 4 | CAP-011, CAP-012, CAP-013, CAP-051 |
| NEED-333 | See, edit and delete what the assistant remembers about me | می‌خواهم ببینم دستیار دربارهٔ من چه می‌داند و خودم تصحیح یا پاکش کنم | monthly | P0 | B | 2 | 4 | 22 | CAP-023, CAP-038, CAP-044, CAP-047 |
| NEED-334 | Transparent costs and spending caps in toman | می‌خواهم هزینه را شفاف ببینم و سقف تعیین کنم تا غافلگیر نشوم | weekly | P0 | A | 1 | 2 | 23 | CAP-005, CAP-041, CAP-042, CAP-043 |
| NEED-338 | Natural Persian register: formal, colloquial, mixed English, and local languages | می‌خواهم با فارسی طبیعی، محاوره‌ای یا رسمی و به گویش خودم صحبت کنم | daily | P0 | B | 1 | 1 | 23 | CAP-001, CAP-004, CAP-008, CAP-009 |
| NEED-339 | Accessible by voice, large text and screen readers | دستیار باید با صدا، متن درشت و صفحه‌خوان هم برای من قابل استفاده باشد | daily | P1 | C | 2 | 2 | 4 | CAP-004, CAP-011, CAP-012, CAP-013, CAP-022 |

## DOM-02 — Communication and relationships (ارتباطات و روابط)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-005 | Write the right message in the right tone: formal letters, requests, apologies, ta'arof-aware replies | می‌خوام یه پیام درست و با لحن مناسب بنویسم (اداری، تعارف، عذرخواهی، درخواست) | weekly | P0 | B | 1 | 2 | 12 | CAP-004, CAP-009, CAP-021, CAP-052 |
| NEED-006 | Cope with message overload: summarise long chats, groups and voice messages and pull out what needs action | گروه‌ها و پیام‌ها آنقدر زیاده که نمی‌رسم بخونم؛ خلاصه‌اش رو بده | daily | P2 | C | 1 | 4 | 6 | CAP-010, CAP-011, CAP-019, CAP-052 |
| NEED-007 | Remember people, dates and obligations: birthdays, favours owed, gift ideas, relationship memory | یادم بمونه کی تولدشه، کی بهم لطف کرده، چی دوست داره | weekly | P1 | D | 1 | 3 | 5 | CAP-023, CAP-026, CAP-027, CAP-052 |
| NEED-008 | Get perspective on relationship conflict and loneliness; practise a hard conversation | دارم تو رابطه‌م اذیت می‌شم و می‌خوام با کسی حرف بزنم یا بدونم چطور بحث رو حل کنم | weekly | P2 | B | 3 | 4 | 9 | CAP-001, CAP-007, CAP-023, CAP-044, CAP-059 |
| NEED-009 | Translate and communicate across languages (English, Arabic, Turkish, German, Russian) with natural phrasing | باید یه متن، ایمیل یا مکالمه رو ترجمه کنم یا به زبان دیگه‌ای جواب بدم | weekly | P1 | B | 1 | 3 | 9 | CAP-004, CAP-008, CAP-009, CAP-016 |

## DOM-03 — Knowledge and information (دانش و اطلاعات)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-010 | Get a trustworthy, current, sourced answer to an everyday question and compare options before deciding | یه سوال دارم و می‌خوام جواب درست و مستند و فارسی بگیرم، بدون اینکه ساعت‌ها بگردم | daily | P0 | A | 2 | 2 | 21 | CAP-001, CAP-002, CAP-005, CAP-006, CAP-007 |
| NEED-011 | Check whether a claim, message, link or call is true or a scam | این خبر یا پیام درسته یا شایعه/کلاهبرداریه؟ | weekly | P1 | B | 3 | 3 | 7 | CAP-001, CAP-006, CAP-010, CAP-049, CAP-058, CAP-059 |
| NEED-012 | Understand a complicated document in plain words: contracts, official letters, bank/insurance terms, articles | این نامه یا قرارداد یا PDF رو به زبان ساده بگو یعنی چی | monthly | P1 | C | 3 | 4 | 16 | CAP-010, CAP-016, CAP-017, CAP-049, CAP-059 |

## DOM-04 — Education and learning (آموزش و یادگیری)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-013 | Understand a school lesson or homework step by step, with explanation instead of just the answer | تو درس و تکلیف گیر کردم و می‌خوام یکی قدم‌به‌قدم توضیح بده، نه اینکه فقط جواب رو بده | daily | P1 | A | 3 | 4 | 4 | CAP-001, CAP-007, CAP-014, CAP-016, CAP-050, CAP-059 |
| NEED-014 | Konkur preparation: a realistic study plan, tracking weak topics, and staying on schedule | کنکور دارم و می‌خوام برنامه مطالعه مشخص داشته باشم و بدونم کجام ضعیفم | daily | P1 | B | 3 | 3 | 3 | CAP-014, CAP-026, CAP-027, CAP-028, CAP-031, CAP-052, CAP-059 |
| NEED-015 | Practise with exam-style questions and learn from errors (quizzes, flashcards, error analysis) | می‌خوام تست بزنم، غلط‌هام رو بفهمم و دوباره تمرین کنم | weekly | P2 | D | 2 | 3 | 5 | CAP-007, CAP-016, CAP-026, CAP-028, CAP-031 |
| NEED-016 | University coursework: summarise lectures and slides, organise assignments and deadlines | درس‌های دانشگاه، جزوه، پروژه و موعد تحویل‌ها رو جمع‌وجور کنم | daily | P1 | B | 2 | 3 | 2 | CAP-010, CAP-016, CAP-019, CAP-025, CAP-026 |
| NEED-017 | Academic research and writing: finding sources, structuring a thesis or paper, citing, editing English, while keeping integrity | پایان‌نامه یا مقاله می‌نویسم و می‌خوام منبع پیدا کنم، ساختارش رو درست کنم و ارجاع بدم | weekly | P2 | B | 2 | 4 | 2 | CAP-006, CAP-009, CAP-016, CAP-021, CAP-030, CAP-031 |
| NEED-018 | Learn and practise a foreign language: conversation partner, writing feedback, vocabulary retention | می‌خوام انگلیسی (یا زبان دیگه) رو واقعاً یاد بگیرم و با کسی تمرین مکالمه کنم | daily | P1 | C | 1 | 3 | 9 | CAP-008, CAP-011, CAP-012, CAP-023, CAP-028 |
| NEED-019 | Teacher workload: lesson plans, exam questions, grading help, parent messages, content for students | به‌عنوان معلم می‌خوام طرح درس، سوال امتحان، تصحیح و پیام به اولیا رو سریع‌تر انجام بدم | weekly | P2 | D | 2 | 3 | 1 | CAP-009, CAP-016, CAP-021, CAP-026 |

## DOM-05 — Work and productivity (کار و بهره‌وری)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-020 | Draft, edit and format work documents: reports, proposals, minutes, slide outlines, in professional Persian | گزارش، پیشنهاد، صورت‌جلسه و ارائه کاری رو سریع و تمیز بنویسم | weekly | P0 | B | 1 | 3 | 7 | CAP-009, CAP-010, CAP-016, CAP-021 |
| NEED-021 | Capture meetings and calls: transcript, minutes, decisions and action items | جلسه یا تماس دارم؛ می‌خوام ضبط، متن و خلاصه با کارهای مشخص بگیرم | weekly | P2 | D | 2 | 4 | 7 | CAP-010, CAP-011, CAP-019, CAP-026 |
| NEED-022 | Turn chaotic inputs (messages, voice notes, emails, promises) into a prioritised work to-do and follow-up list | کلی کار و پیام و قول ریخته سرم؛ می‌خوام یه لیست روشن با اولویت داشته باشم | daily | P0 | C | 1 | 3 | 15 | CAP-025, CAP-026, CAP-027, CAP-036, CAP-052 |
| NEED-023 | Spreadsheet help: formulas, cleaning messy data, summarising numbers, basic reports | تو اکسل گیر کردم؛ فرمول، تمیز کردن داده یا گزارش می‌خوام | weekly | P2 | D | 1 | 4 | 7 | CAP-007, CAP-016, CAP-018, CAP-021 |
| NEED-024 | Technical work help: code writing and debugging, engineering calculations, documentation, tool setup | کد می‌نویسم یا محاسبه فنی دارم؛ کمک می‌خوام برای دیباگ، توضیح و مستندسازی | daily | P2 | B | 1 | 3 | 4 | CAP-001, CAP-005, CAP-007, CAP-021 |
| NEED-025 | Licensed professionals: client/patient notes, drafts, research and admin without leaking confidential data | به‌عنوان پزشک/وکیل/حسابدار/معمار می‌خوام کارهای پرونده و مستندسازی مراجعان رو سریع‌تر انجام بدم | daily | later | D | 4 | 4 | 1 | CAP-009, CAP-016, CAP-021, CAP-026, CAP-049, CAP-059 |
| NEED-026 | Field workers: voice-based quoting, job records, customer scheduling and payment follow-up | سرکار هستم و دستم بنده؛ می‌خوام با صدا برآورد، فاکتور و ثبت کار انجام بدم | daily | later | D | 1 | 3 | 2 | CAP-011, CAP-021, CAP-026, CAP-041, CAP-052 |

## DOM-06 — Career development (توسعهٔ شغلی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-027 | Build and tailor a CV and cover letter (Persian and English) to each job or program | رزومه‌م رو حرفه‌ای بسازم و برای هر آگهی جداگانه تنظیمش کنم | monthly | P1 | B | 1 | 3 | 6 | CAP-009, CAP-021, CAP-022, CAP-023 |
| NEED-028 | Search for suitable jobs and track applications, follow-ups and deadlines | دنبال کار می‌گردم و می‌خوام آگهی‌های مناسب پیدا کنم و پیگیری‌هام یادم بمونه | weekly | P2 | C | 1 | 3 | 4 | CAP-006, CAP-009, CAP-026, CAP-052 |
| NEED-029 | Practise job and admission interviews, including voice mock interviews and feedback | برای مصاحبه تمرین کنم و بدونم چی بپرسن و چطور جواب بدم | occasional | P2 | D | 1 | 2 | 4 | CAP-007, CAP-011, CAP-012, CAP-021 |
| NEED-030 | Understand my employment contract, labour-law rights, benefits and market salary | قرارداد کار، حقوق و مزایا و حق‌وحقوقم رو بفهمم و بدونم حقوق بازار چقدره | occasional | P2 | D | 3 | 4 | 2 | CAP-001, CAP-006, CAP-010, CAP-016, CAP-059 |
| NEED-031 | Plan a career path and learn the next skill: skill gaps, curriculum, courses, projects | نمی‌دونم مسیر شغلیم چیه؛ چه مهارتی یاد بگیرم و از کجا شروع کنم | monthly | P2 | C | 1 | 2 | 7 | CAP-006, CAP-007, CAP-023, CAP-028 |
| NEED-032 | Manage a migration or study-abroad pipeline: programs, documents, tests, SOP/CV, deadlines | می‌خوام مهاجرت یا اپلای کنم و مدارک، آزمون‌ها و مهلت‌ها رو منظم پیش ببرم | weekly | P1 | B | 3 | 4 | 5 | CAP-008, CAP-009, CAP-016, CAP-021, CAP-026, CAP-032, CAP-059 |

## DOM-07 — Money and personal finance (پول و مالی شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-033 | Make the monthly budget work under high inflation: plan, track and adjust spending | با این تورم می‌خوام بدونم حقوقم تا آخر ماه می‌رسه و چطور خرجم رو مدیریت کنم | weekly | P1 | B | 3 | 4 | 18 | CAP-017, CAP-018, CAP-026, CAP-028, CAP-049, CAP-056, CAP-059 |
| NEED-034 | Capture expenses automatically from bank SMS, receipts and card-to-card notes, with minimal typing | نمی‌خوام خرجم رو دستی ثبت کنم؛ خودش از پیامک بانک و فاکتور بفهمه | daily | P2 | C | 2 | 4 | 8 | CAP-014, CAP-017, CAP-018, CAP-049 |
| NEED-035 | Decide on a major purchase under volatile prices: buy now or wait, which option, financing choices | می‌خوام یه خرید بزرگ (ماشین، لپ‌تاپ، خونه، جهیزیه) بکنم؛ الان بخرم یا صبر کنم؟ | monthly | P2 | B | 3 | 3 | 10 | CAP-006, CAP-007, CAP-018, CAP-026, CAP-059 |
| NEED-036 | Track gold, currency and coin prices and get alerts at chosen thresholds | قیمت طلا و دلار و سکه رو دنبال کنم و وقتی به عددی رسید خبرم کنن | daily | P1 | C | 2 | 2 | 5 | CAP-026, CAP-033, CAP-036, CAP-052, CAP-057 |
| NEED-037 | Manage debts, instalments, cheques and loans: due dates, cash-flow gaps and a repayment plan | قسط‌ها، چک‌ها و بدهی‌هام زیاده؛ می‌خوام سررسیدها رو ببینم و برنامه بدم | weekly | P1 | C | 3 | 4 | 9 | CAP-018, CAP-026, CAP-036, CAP-052, CAP-053, CAP-056, CAP-059 |
| NEED-038 | Understand investing basics and market claims safely; avoid rumours and scams | می‌خوام بفهمم سرمایه‌گذاری (بورس، صندوق، طلا، رمزارز) چطوره و فریب شایعه‌ها رو نخورم | monthly | later | C | 4 | 4 | 3 | CAP-001, CAP-006, CAP-007, CAP-018, CAP-057, CAP-058, CAP-059 |
| NEED-039 | Handle personal tax basics: income tax, rental income, freelancer declaration, deadlines | مالیات و اظهارنامه و درآمد اجاره/فریلنسی رو بفهمم و در موعد انجام بدم | seasonal | P2 | C | 3 | 4 | 4 | CAP-010, CAP-016, CAP-018, CAP-026, CAP-054, CAP-056, CAP-059 |
| NEED-040 | Receive and manage foreign-currency or foreign-client income despite payment blocks | درآمد دلاری یا از مشتری خارجی دارم و گرفتنش پولش دردسره | monthly | later | C | 4 | 4 | 3 | CAP-018, CAP-021, CAP-026, CAP-041, CAP-059 |

## DOM-08 — Health and wellbeing (سلامت و بهزیستی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-041 | Understand a symptom or health worry and decide when and which doctor to see (triage information, not diagnosis) | یه علامتی دارم و می‌خوام بدونم جدیه یا نه و نزد کدوم متخصص برم | monthly | P1 | B | 4 | 4 | 12 | CAP-001, CAP-007, CAP-010, CAP-049, CAP-050, CAP-059 |
| NEED-042 | Find a doctor, book appointments and remember visits, tests and follow-ups | نوبت دکتر بگیرم و ویزیت‌ها و آزمایش‌هام یادم بمونه | monthly | P2 | C | 2 | 4 | 9 | CAP-023, CAP-026, CAP-027, CAP-052 |
| NEED-043 | Understand lab results, prescriptions and drugs, and keep a personal health record for me and my family | جواب آزمایش، نسخه و دارو رو بفهمم و سوابق درمانی خودم و خانواده رو یه جا داشته باشم | monthly | P2 | C | 4 | 4 | 5 | CAP-014, CAP-016, CAP-017, CAP-032, CAP-049, CAP-059 |
| NEED-044 | Take medication on time: reminders, refill tracking, caregiver visibility | یادم بمونه داروهام رو سر وقت بخورم، یا داروی پدر و مادرم رو یادآوری کنم | daily | P1 | C | 4 | 4 | 4 | CAP-012, CAP-026, CAP-036, CAP-047, CAP-052, CAP-059 |
| NEED-045 | Emotional support and wellbeing: someone to talk to, anxiety and sleep coping tools, finding professional help | خسته و مضطربم و می‌خوام حرف بزنم و کمکم کنن بهتر بشم | weekly | P1 | B | 4 | 4 | 13 | CAP-001, CAP-007, CAP-023, CAP-044, CAP-050, CAP-059 |

## DOM-09 — Fitness and nutrition (تناسب اندام و تغذیه)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-100 | A realistic weekly workout plan I can stick to | برنامهٔ ورزشی هفتگی که واقعاً بتوانم ادامه‌اش بدهم | weekly | P2 | D | 3 | 3 | 1 | CAP-001, CAP-023, CAP-026, CAP-028, CAP-059 |
| NEED-101 | Healthy eating and weight management on a tight budget with Iranian food | تغذیهٔ سالم و کاهش وزن با بودجهٔ محدود و غذاهای ایرانی | daily | P2 | C | 3 | 3 | 4 | CAP-001, CAP-014, CAP-023, CAP-025, CAP-026, CAP-059, CAP-060 |
| NEED-102 | Checking diet, supplement and fitness claims before I try them | این رژیم یا مکمل واقعاً کار می‌کند یا شایعه است؟ | monthly | P3 | D | 4 | 3 | 5 | CAP-001, CAP-006, CAP-010, CAP-059 |

## DOM-10 — Family and parenting (خانواده و فرزندپروری)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-103 | Coordinating with school and supporting my child's homework | هماهنگی با مدرسه و کمک به تکلیف بچه‌ها | daily | P1 | C | 3 | 4 | 3 | CAP-001, CAP-010, CAP-026, CAP-027, CAP-050, CAP-059 |
| NEED-104 | Child health record: vaccines, doctor visits and growth | پوشهٔ سلامت بچه: واکسن، نوبت دکتر و رشد | monthly | P2 | D | 4 | 4 | 2 | CAP-017, CAP-025, CAP-026, CAP-032, CAP-049, CAP-059 |
| NEED-105 | Managing an elderly parent's medicines and appointments | مدیریت دارو و نوبت‌های پدر و مادر سالمند | daily | P1 | B | 4 | 4 | 4 | CAP-016, CAP-026, CAP-047, CAP-049, CAP-052, CAP-059 |
| NEED-106 | Shared family calendar, tasks and logistics | برنامهٔ مشترک خانواده: کارها، رفت‌وآمدها و قرارها | daily | P1 | C | 1 | 3 | 4 | CAP-026, CAP-027, CAP-047, CAP-052 |
| NEED-107 | Keeping my children safe online and managing screen time | امنیت بچه‌ها در اینترنت و گوشی | weekly | P2 | D | 4 | 4 | 5 | CAP-001, CAP-044, CAP-050, CAP-052, CAP-059 |
| NEED-108 | A simple voice helper for older adults' daily needs | دستیار صوتی ساده برای پدربزرگ و مادربزرگ | daily | later | D | 3 | 4 | 3 | CAP-011, CAP-012, CAP-013, CAP-026, CAP-052, CAP-059 |
| NEED-109 | Planning hosting, family occasions and seasonal household cycles | میزبانی و مناسبت‌های خانوادگی و فصلی (مهمانی، عیدی، خانه‌تکانی، ذخیرهٔ زمستان) | seasonal | P2 | D | 1 | 2 | 4 | CAP-001, CAP-009, CAP-026, CAP-027, CAP-036, CAP-060 |

## DOM-11 — Household management (مدیریت خانه)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-110 | Meal planning from what I have, plus a shared grocery list | امشب چی بپزم؟ برنامهٔ غذایی از مواد موجود و لیست خرید مشترک | daily | P1 | C | 2 | 2 | 7 | CAP-001, CAP-014, CAP-025, CAP-026 |
| NEED-111 | Tracking utility bills and recurring household payments | قبض‌ها و پرداخت‌های ماهانهٔ خانه (آب، برق، گاز، اینترنت، شارژ ساختمان) | monthly | P1 | C | 2 | 3 | 6 | CAP-016, CAP-017, CAP-026, CAP-036, CAP-049, CAP-053 |
| NEED-112 | Home and appliance repair: first troubleshooting and finding a technician | خرابی وسیله یا ساختمان: عیب‌یابی اولیه و پیدا کردن تعمیرکار | occasional | P3 | D | 3 | 2 | 4 | CAP-001, CAP-006, CAP-014, CAP-025, CAP-059 |

## DOM-12 — Shopping and consumption (خرید و مصرف)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-113 | Price comparison and 'buy now or wait' under inflation | گرانی: بخرم یا صبر کنم؟ مقایسهٔ قیمت و هزینه | weekly | P1 | B | 3 | 2 | 16 | CAP-001, CAP-006, CAP-007, CAP-026, CAP-036, CAP-059 |
| NEED-114 | Choosing a product: specs, reviews and a recommendation within budget | انتخاب محصول: مشخصات، نظرات و پیشنهاد متناسب با بودجه | occasional | P2 | C | 2 | 1 | 11 | CAP-001, CAP-006, CAP-010, CAP-030 |
| NEED-115 | Buying and selling second-hand safely (Divar-style marketplaces) | خرید و فروش دست‌دوم (دیوار): ایمنی، چانه‌زنی و کلاهبرداری | monthly | P2 | C | 3 | 2 | 6 | CAP-001, CAP-006, CAP-009, CAP-014, CAP-058, CAP-059 |
| NEED-116 | Tracking warranties, receipts and return windows | گارانتی، فاکتور و مهلت مرجوعی کالا | occasional | P2 | D | 1 | 2 | 4 | CAP-016, CAP-017, CAP-026, CAP-032 |
| NEED-117 | Instalment (BNPL) purchases: affordable or a debt trap? | خرید اقساطی: به صرفه است یا دام بدهی؟ | monthly | P1 | A | 3 | 4 | 9 | CAP-001, CAP-007, CAP-018, CAP-026, CAP-049, CAP-053, CAP-056, CAP-059 |

## DOM-13 — Transportation and travel (سفر و حمل‌ونقل)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-118 | Planning my daily route and commute | مسیر و زمان رفت‌وآمد روزانه (ترافیک، اسنپ، مترو) | daily | P2 | A | 2 | 4 | 16 | CAP-001, CAP-026, CAP-034, CAP-047, CAP-051 |
| NEED-119 | Planning domestic trips: itinerary, lodging, budget | برنامه‌ریزی سفر داخلی (مسیر، اقامت، بودجه، سفرهای نوروزی) | seasonal | P2 | B | 1 | 2 | 14 | CAP-001, CAP-006, CAP-009, CAP-026, CAP-029 |
| NEED-120 | Vehicle paperwork reminders: insurance, inspection, tax, fines | یادآوری مدارک خودرو و موتور (بیمه، معاینهٔ فنی، عوارض، جریمه) | monthly | P1 | C | 2 | 3 | 13 | CAP-016, CAP-017, CAP-026, CAP-032, CAP-036, CAP-049, CAP-053 |
| NEED-121 | Car maintenance schedule and fault understanding | نگهداری و عیب‌یابی خودرو | monthly | P3 | D | 3 | 2 | 4 | CAP-001, CAP-025, CAP-026, CAP-059 |
| NEED-122 | Changing/cancelling tickets, refunds and travel documents | تغییر یا لغو بلیت، استرداد و مدارک سفر خارجی | occasional | P3 | B | 2 | 4 | 9 | CAP-001, CAP-008, CAP-009, CAP-026 |

## DOM-14 — Government and administrative services (خدمات دولتی و اداری)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-123 | Step-by-step guidance through government e-services | کدوم سامانهٔ دولتی؟ راهنمای قدم‌به‌قدم کارهای اداری | monthly | P1 | C | 3 | 3 | 19 | CAP-001, CAP-006, CAP-010, CAP-026, CAP-031, CAP-054, CAP-059 |
| NEED-124 | Sana (judicial e-notification): registration, notices and case follow-up | ثنا: ثبت‌نام، ابلاغیه‌ها و پیگیری پرونده | occasional | P3 | B | 4 | 4 | 5 | CAP-001, CAP-010, CAP-016, CAP-026, CAP-049, CAP-059 |
| NEED-125 | Military service status and procedure | وضعیت سربازی و مراحل آن | occasional | later | D | 4 | 4 | 8 | CAP-001, CAP-006, CAP-026, CAP-054, CAP-059 |
| NEED-126 | Personal tax declaration, deadlines and rental tax | اظهارنامهٔ مالیاتی شخصی، مهلت‌ها و مالیات اجاره | seasonal | P2 | C | 3 | 4 | 6 | CAP-001, CAP-018, CAP-021, CAP-026, CAP-053, CAP-056, CAP-059 |
| NEED-127 | Drafting official letters and formal requests | نوشتن نامه و درخواست اداری (شکایت، تقاضا، استعلام) | monthly | P1 | C | 2 | 3 | 9 | CAP-009, CAP-021, CAP-022 |
| NEED-128 | Loans and state benefits: am I eligible and how to apply | وام و کمک‌های دولتی: واجد شرایطم؟ چطور؟ | occasional | P2 | C | 3 | 4 | 13 | CAP-001, CAP-006, CAP-010, CAP-026, CAP-054, CAP-059 |

## DOM-15 — Legal and contractual needs (حقوقی و قراردادی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-129 | Understanding a contract in plain language before signing | قبل از امضا بفهمم این قرارداد چی میگه و کجاش خطرناکه | occasional | P2 | C | 4 | 4 | 15 | CAP-010, CAP-016, CAP-017, CAP-026, CAP-049, CAP-059 |
| NEED-130 | Rental agreement and tracking code (tenant and landlord) | اجاره‌نامه و کد رهگیری (برای مستأجر و موجر) | seasonal | P1 | B | 3 | 4 | 14 | CAP-001, CAP-010, CAP-016, CAP-021, CAP-026, CAP-054, CAP-059 |
| NEED-131 | Basic legal rights Q&A (labour, consumer, family, traffic) | حقوق من چیه؟ پرسش و پاسخ حقوقی ساده (کار، مصرف‌کننده، خانواده، رانندگی) | occasional | P3 | C | 4 | 4 | 15 | CAP-001, CAP-006, CAP-007, CAP-010, CAP-059 |
| NEED-132 | Drafting declarations, consent forms and powers-of-attorney drafts | نوشتن تعهدنامه، رضایت‌نامه، وکالت‌نامه و اظهارنامه | occasional | P3 | D | 4 | 4 | 11 | CAP-009, CAP-016, CAP-021, CAP-059 |
| NEED-133 | Filing and escalating a complaint (consumer, bank, operator) | شکایت از فروشنده، بانک یا اپراتور: چطور پیگیری کنم؟ | occasional | P2 | D | 2 | 3 | 14 | CAP-009, CAP-025, CAP-026, CAP-029, CAP-054 |
| NEED-134 | Understanding cheque, promissory note and guarantor risks | چک و سفته و ضمانت: ریسک‌ها را بفهمم | occasional | later | D | 4 | 4 | 9 | CAP-001, CAP-010, CAP-018, CAP-026, CAP-053, CAP-059 |

## DOM-16 — Creativity and content creation (خلاقیت و تولید محتوا)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-135 | Writing Persian social posts, captions and hashtags | نوشتن پست، کپشن و هشتگ فارسی برای اینستاگرام، بله و ایتا | daily | P1 | B | 2 | 2 | 5 | CAP-009, CAP-023, CAP-026, CAP-036, CAP-052 |
| NEED-136 | Editing and creating images and designs (posters, invitations, logos, retouch) | ویرایش یا ساخت عکس و تصویر (پوستر، دعوت‌نامه، لوگو، رتوش) | weekly | P2 | B | 2 | 3 | 9 | CAP-014, CAP-015, CAP-021, CAP-032 |
| NEED-137 | Creative writing: poems, greetings, toasts, speeches and stories | نوشتن خلاق: شعر، متن تبریک، سخنرانی و داستان | monthly | P2 | C | 2 | 1 | 8 | CAP-001, CAP-009, CAP-027, CAP-031, CAP-062 |
| NEED-138 | Product listings and catalogue text for small online sellers | معرفی محصول و کاتالوگ برای فروشندهٔ کوچک آنلاین | weekly | P2 | B | 1 | 2 | 6 | CAP-009, CAP-014, CAP-021, CAP-047 |
| NEED-139 | Transcripts, subtitles and text from voice and video content | پیاده‌سازی، زیرنویس و متن‌سازی از صدا و ویدیو | weekly | P2 | C | 1 | 3 | 8 | CAP-010, CAP-011, CAP-019, CAP-032 |

## DOM-17 — Entertainment and leisure (سرگرمی و اوقات فراغت)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-140 | What to watch, read or listen to tonight | امشب چی ببینم، بخونم یا گوش بدم؟ | weekly | P3 | C | 1 | 2 | 13 | CAP-001, CAP-023, CAP-030, CAP-034 |
| NEED-141 | Casual chat, word games and trivia for fun | گپ دوستانه، بازی کلامی و معما برای سرگرمی | daily | later | C | 3 | 2 | 5 | CAP-001, CAP-013, CAP-050, CAP-059 |
| NEED-142 | Planning outings, events and weekends within budget | برنامهٔ بیرون‌رفتن و تفریح (کافه، سینما، رویداد، آخر هفته) با بودجه | weekly | P3 | D | 1 | 3 | 9 | CAP-001, CAP-026, CAP-034, CAP-047 |

## DOM-18 — Time management and planning (مدیریت زمان و برنامه‌ریزی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-200 | Do not forget what I must do (reminders and tasks) | چیزی از یادم نره؛ یادآوری به‌موقع | daily | P0 | C | 1 | 2 | 23 | CAP-004, CAP-026, CAP-027, CAP-036, CAP-052 |
| NEED-201 | One view of my day and week with Jalali calendar and Iranian holidays | یک نمای واحد از روز و هفته‌ام با تقویم شمسی و مناسبت‌ها | daily | P1 | C | 1 | 2 | 20 | CAP-004, CAP-026, CAP-027, CAP-033, CAP-060 |
| NEED-202 | Never miss official and recurring deadlines (instalments, insurance, cheque dates, renewals) | مهلت‌های رسمی و تعهدات از دستم نره | monthly | P1 | C | 1 | 3 | 20 | CAP-016, CAP-017, CAP-026, CAP-036, CAP-052, CAP-053 |
| NEED-203 | Plan study or work time around fixed constraints (exam dates, shifts, outages) | برنامه‌ریزی مطالعه و کار با توجه به محدودیت‌های واقعی | weekly | P2 | C | 1 | 2 | 8 | CAP-007, CAP-026, CAP-027, CAP-028, CAP-036 |

## DOM-19 — Goals and personal development (اهداف و رشد فردی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-204 | Set goals and be followed up until they are done | هدف‌هایم را تعریف کنم و تا نتیجه پیگیری شوم | weekly | P2 | D | 2 | 3 | 16 | CAP-001, CAP-023, CAP-026, CAP-028, CAP-033 |
| NEED-205 | Build and keep habits (sleep, exercise, reading, study) | عادت‌های خوب بسازم و نگه دارم | daily | P3 | D | 1 | 2 | 14 | CAP-026, CAP-028, CAP-036, CAP-052 |
| NEED-206 | A private place to reflect, journal and be heard | جایی برای گفتن دغدغه‌ها و مرور حال خودم | daily | P2 | C | 4 | 4 | 21 | CAP-001, CAP-007, CAP-023, CAP-025, CAP-044, CAP-059 |
| NEED-207 | Think through big life decisions (migrate or stay, change job, buy now or wait) | برای تصمیم‌های بزرگ زندگی کمک بگیرم | occasional | P2 | C | 3 | 4 | 18 | CAP-001, CAP-007, CAP-010, CAP-023, CAP-059 |
| NEED-208 | Know what to learn next for my skills and career | مسیر رشد مهارت و شغل خودم را بدانم | monthly | P3 | D | 1 | 2 | 12 | CAP-006, CAP-007, CAP-023, CAP-028 |

## DOM-20 — Personal documents and records (اسناد و سوابق شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-209 | Find any personal document fast | هر مدرکی را سریع پیدا کنم | monthly | P1 | C | 3 | 4 | 18 | CAP-016, CAP-017, CAP-031, CAP-032, CAP-049, CAP-059, CAP-063 |
| NEED-210 | Track expiry and renewal of IDs and cards (passport, licence, insurance, car documents) | تاریخ انقضای مدارک و کارت‌هایم را زیر نظر داشته باشم | seasonal | P1 | C | 1 | 3 | 18 | CAP-016, CAP-017, CAP-026, CAP-032, CAP-036, CAP-053, CAP-063 |
| NEED-211 | Keep receipts, warranties and proofs of purchase | رسید و ضمانت‌نامه‌ها را نگه دارم | occasional | P3 | D | 1 | 2 | 8 | CAP-016, CAP-017, CAP-026, CAP-032, CAP-063 |
| NEED-212 | Understand an official, legal or medical document in plain language | نامه یا سند رسمی را به زبان ساده بفهمم | monthly | P1 | C | 3 | 4 | 17 | CAP-001, CAP-010, CAP-016, CAP-017, CAP-049, CAP-059 |
| NEED-213 | Keep education and work credentials ready for applications | مدارک تحصیلی و شغلی‌ام برای هر درخواستی آماده باشد | occasional | P2 | C | 2 | 3 | 9 | CAP-008, CAP-016, CAP-021, CAP-032, CAP-063 |
| NEED-214 | Share ID copies and sensitive documents without misuse | مدارک حساس را بدون خطر برای دیگران بفرستم | monthly | P3 | D | 3 | 4 | 16 | CAP-016, CAP-032, CAP-038, CAP-047, CAP-059, CAP-063 |

## DOM-21 — Personal knowledge management (مدیریت دانش شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-215 | Capture notes and ideas and find them later | یادداشت و ایده‌هایم را بگیرم و بعداً پیدا کنم | daily | P1 | C | 1 | 2 | 22 | CAP-011, CAP-019, CAP-025, CAP-031, CAP-051 |
| NEED-216 | Save and organise links, articles and files that arrive in messengers | لینک‌ها و فایل‌های مهمِ پیام‌رسان‌ها را جمع و مرتب کنم | weekly | P2 | D | 1 | 2 | 17 | CAP-010, CAP-030, CAP-031, CAP-052 |
| NEED-217 | Ask my own life memory: what did I say, decide or promise, and who said what | از «حافظهٔ زندگی‌ام» بپرسم: چه گفتم، چه قرار شد، چه کسی | weekly | P1 | C | 2 | 4 | 18 | CAP-001, CAP-023, CAP-024, CAP-031, CAP-044 |
| NEED-218 | See and control what the assistant knows and remembers about me | بدانم دستیار دربارهٔ من چه می‌داند و آن را کنترل کنم | monthly | P0 | B | 2 | 4 | 20 | CAP-023, CAP-038, CAP-044, CAP-045, CAP-046 |

## DOM-22 — Digital life and online services (زندگی دیجیتال و خدمات آنلاین)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-219 | Get unstuck when SMS codes, logins or e-government portals fail | وقتی کد پیامکی یا ورود کار نمی‌کند، راه را بدانم | monthly | P1 | B | 2 | 3 | 20 | CAP-001, CAP-014, CAP-049, CAP-051, CAP-052, CAP-054 |
| NEED-220 | Step-by-step help using apps and online services I do not fully understand | برای کار با اپ‌ها و سرویس‌های آنلاین راهنمای قدم‌به‌قدم داشته باشم | weekly | P2 | C | 2 | 3 | 16 | CAP-001, CAP-004, CAP-011, CAP-012, CAP-014, CAP-054 |
| NEED-221 | Choose safe connectivity tools and know what works under filtering | اتصال و ابزارهای امن را انتخاب کنم (فیلترشکن و ابزار) | weekly | P3 | C | 3 | 2 | 18 | CAP-001, CAP-006, CAP-051, CAP-054, CAP-059 |
| NEED-222 | Keep an inventory of subscriptions and online accounts | اشتراک‌ها و حساب‌های آنلاینم را بشناسم | monthly | P3 | D | 1 | 3 | 17 | CAP-017, CAP-018, CAP-026, CAP-049 |

## DOM-23 — Social and community participation (مشارکت اجتماعی و اجتماعات)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-223 | Keep up with overloaded group chats (family, class, work, building) | پیام‌های شلوغ گروه‌ها را خلاصه کنم | daily | P2 | C | 2 | 4 | 19 | CAP-009, CAP-010, CAP-049, CAP-052 |
| NEED-224 | Plan and coordinate gatherings and family ceremonies (dorehami, guests, nazri, birthdays) | دورهمی و مراسم را برنامه‌ریزی و هماهنگ کنم | seasonal | P2 | D | 1 | 2 | 13 | CAP-009, CAP-026, CAP-027, CAP-029, CAP-052, CAP-060 |
| NEED-225 | Write the right message for social obligations (condolences, congratulations, polite refusals) | در موقعیت‌های اجتماعی (تسلیت، تبریک، تعارف) پیام درست بنویسم | weekly | P2 | C | 1 | 2 | 18 | CAP-001, CAP-004, CAP-009, CAP-023 |
| NEED-226 | Run a community group, class, building or neighbourhood association | گروه، کلاس یا انجمن محلی را اداره کنم | weekly | P3 | D | 1 | 3 | 9 | CAP-026, CAP-029, CAP-047, CAP-052 |

## DOM-24 — Safety, privacy and security (امنیت، حریم خصوصی و ایمنی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-227 | Check whether a message, link or call is a scam | بفهمم یک پیام، لینک یا تماس کلاه‌برداری است یا نه | weekly | P1 | B | 4 | 3 | 22 | CAP-001, CAP-010, CAP-014, CAP-049, CAP-052, CAP-058, CAP-059 |
| NEED-228 | Know exactly what to do now if my account is hijacked or I was defrauded | اگر حسابم هک یا پولم کلاه‌برداری شد، فوری بدانم چه کنم | occasional | P2 | C | 4 | 4 | 22 | CAP-001, CAP-010, CAP-026, CAP-052, CAP-054, CAP-058, CAP-059 |
| NEED-229 | Manage passwords and two-factor safely | رمزها و ورود دومرحله‌ای را بدون خطر مدیریت کنم | occasional | P3 | D | 4 | 4 | 17 | CAP-001, CAP-048, CAP-059 |
| NEED-230 | Get help when harassed or blackmailed online | در برابر آزار و باج‌گیری آنلاین کمک و پناه داشته باشم | occasional | P2 | D | 4 | 4 | 8 | CAP-001, CAP-010, CAP-038, CAP-050, CAP-059 |
| NEED-231 | Let trusted people know I am safe or need help in an emergency | خانواده بتواند در مواقع اضطراری از وضعیت من باخبر شود | occasional | P3 | C | 4 | 4 | 16 | CAP-026, CAP-047, CAP-051, CAP-052, CAP-055, CAP-059 |
| NEED-335 | Know where my sensitive data goes and who can see it | مطمئن شوم داده‌های حساسم کجا می‌روند و چه کسی می‌بیند | weekly | P0 | B | 3 | 4 | 19 | CAP-044, CAP-047, CAP-049, CAP-051, CAP-059 |
| NEED-336 | Export and delete all my data and account | می‌خواهم همهٔ داده‌ام را بگیرم یا حساب و داده‌ام را کامل پاک کنم | occasional | P1 | B | 1 | 4 | 12 | CAP-038, CAP-044, CAP-045, CAP-046 |
| NEED-337 | Honest uncertainty: hallucination warnings, sources, and "I don't know" | می‌خواهم بدانم کی دستیار مطمئن نیست یا اشتباه می‌کند | daily | P0 | A | 4 | 2 | 21 | CAP-001, CAP-006, CAP-007, CAP-031, CAP-059 |
| NEED-340 | Resilient sign-in and recovery when SMS codes fail | می‌خواهم ورود و بازیابی حسابم بدون وابستگی به پیامک شکننده باشد | monthly | P1 | B | 2 | 3 | 13 | CAP-040, CAP-047, CAP-048, CAP-052, CAP-058 |
| NEED-341 | Visible log of what the assistant did on my behalf, with undo and kill switch | می‌خواهم بدانم دستیار به‌جای من چه کردهاست و بتوانم متوقفش کنم | weekly | P1 | B | 3 | 3 | 12 | CAP-037, CAP-038, CAP-043, CAP-047, CAP-059 |

## DOM-25 — Housing and property (مسکن و املاک)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-232 | Complete the rental contract and tracking-code process without confusion (کد رهگیری، اجاره‌نامه) | کد رهگیری و اجاره‌نامه را بدون سردرگمی بگیرم | occasional | P1 | B | 3 | 4 | 17 | CAP-001, CAP-010, CAP-016, CAP-026, CAP-032, CAP-054, CAP-059 |
| NEED-233 | Find and compare homes to rent or buy | خانه یا اجاره مناسب را پیدا و مقایسه کنم | occasional | P3 | C | 3 | 3 | 16 | CAP-001, CAP-006, CAP-014, CAP-018, CAP-059 |
| NEED-234 | Manage my tenancy: dates, rent increases and deposit | قرارداد اجاره‌ام را مدیریت کنم (تاریخ‌ها، افزایش اجاره، ودیعه) | seasonal | P2 | C | 2 | 3 | 17 | CAP-009, CAP-010, CAP-016, CAP-026 |
| NEED-235 | As a landlord, organise rental income, tax declaration and tenant records | به‌عنوان مالک، درآمد اجاره و مالیات و سوابق مستاجر را سامان بدهم | monthly | P3 | D | 3 | 3 | 12 | CAP-016, CAP-018, CAP-021, CAP-026, CAP-054, CAP-059 |
| NEED-236 | Do due diligence before buying or selling property or a car | قبل از خرید یا فروش ملک و خودرو همه‌چیز را بررسی کنم | occasional | P3 | D | 3 | 4 | 14 | CAP-001, CAP-006, CAP-010, CAP-016, CAP-059 |
| NEED-237 | Handle home repairs and shared building costs (شارژ ساختمان) | تعمیرات خانه و هزینه‌های مشترک ساختمان را پیگیری کنم | monthly | P3 | D | 1 | 2 | 14 | CAP-009, CAP-018, CAP-025, CAP-026 |

## DOM-26 — Personal projects (پروژه‌های شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-238 | Plan a wedding or large event (budget, vendors, guests, timeline) | عروسی یا مراسم بزرگ را برنامه‌ریزی کنم | occasional | P3 | D | 1 | 3 | 15 | CAP-018, CAP-026, CAP-029, CAP-052 |
| NEED-239 | Manage a home renovation or construction project | بازسازی یا تعمیر بزرگ خانه را مدیریت کنم | occasional | P3 | D | 2 | 3 | 15 | CAP-014, CAP-016, CAP-018, CAP-029 |
| NEED-240 | Move a personal long-running project forward (thesis, book, app, side income) | پروژه شخصی بلندمدت خودم را پیش ببرم | weekly | P2 | C | 1 | 3 | 18 | CAP-001, CAP-025, CAP-028, CAP-029, CAP-031 |

## DOM-27 — Business and income generation (کسب‌وکار و کسب درآمد)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-300 | Find clients and write winning proposals / bids | می‌خواهم مشتری یا پروژهٔ تازه پیدا کنم و پیشنهاد حرفه‌ای بنویسم | weekly | P1 | C | 1 | 2 | 3 | CAP-008, CAP-009, CAP-021, CAP-023, CAP-026 |
| NEED-301 | Receive foreign-client payments despite sanctions friction | می‌خواهم پول کار خارجی‌ام را بدون دردسر و ریسک دریافت کنم | monthly | P2 | C | 3 | 3 | 3 | CAP-001, CAP-006, CAP-018, CAP-023, CAP-026, CAP-059 |
| NEED-302 | Issue invoices and keep tax/e-invoice obligations in order | می‌خواهم فاکتور بدهم و مالیات و مودیان‌ام را درست نگه دارم | monthly | P1 | C | 2 | 3 | 4 | CAP-018, CAP-021, CAP-026, CAP-027, CAP-032 |
| NEED-303 | Price my work and renew rates under high inflation | می‌خواهم قیمت کارم را درست و متناسب با تورم تعیین کنم | monthly | P2 | C | 1 | 2 | 4 | CAP-006, CAP-007, CAP-018, CAP-026, CAP-056, CAP-057 |
| NEED-304 | Sell products or services via social channels (listings, captions, replies, orders) | می‌خواهم محصول یا کارم را در اینستاگرام و بله بفروشم و جواب مشتری‌ها را بدهم | daily | P1 | C | 1 | 2 | 2 | CAP-009, CAP-014, CAP-025, CAP-029, CAP-052 |
| NEED-305 | Discover and evaluate a realistic side-income option | دنبال یک درآمد جانبی مناسب خودم می‌گردم | occasional | P2 | C | 3 | 2 | 3 | CAP-001, CAP-006, CAP-007, CAP-028, CAP-059 |
| NEED-306 | Track jobs, estimates and cash payments on the move (field/trade work) | می‌خواهم کارهای میدانی، برآورد هزینه و دریافتی‌هایم را بی‌دردسر ثبت کنم | daily | P2 | D | 1 | 2 | 3 | CAP-011, CAP-018, CAP-025, CAP-026, CAP-052 |
| NEED-307 | Remember and prepare personal tax and licence deadlines | می‌خواهم موعد اظهارنامه و مالیات شخصی را یادم نرود | seasonal | P2 | C | 3 | 3 | 3 | CAP-010, CAP-026, CAP-027, CAP-032, CAP-053, CAP-059 |

## DOM-28 — Spiritual, cultural and religious life (زندگی معنوی، فرهنگی و دینی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-308 | Accurate prayer times, qibla and adhan, offline | اوقات شرعی، قبله و اذان را درست و بدون اینترنت می‌خواهم | daily | P1 | C | 1 | 1 | 8 | CAP-026, CAP-027, CAP-051, CAP-052, CAP-060 |
| NEED-309 | Jalali calendar with official holidays and religious/national occasions | تقویم جلالی با مناسبت‌ها و تعطیلات رسمی و مذهبی را کنار برنامه‌ام می‌خواهم | daily | P0 | B | 1 | 1 | 24 | CAP-004, CAP-026, CAP-027, CAP-060 |
| NEED-310 | Persian poetry, Hafez omen (fal) and literary companionship | شعر، فال حافظ و ادبیات فارسی را همراهم می‌خواهم | weekly | P2 | C | 1 | 1 | 4 | CAP-004, CAP-009, CAP-030, CAP-031, CAP-062 |
| NEED-311 | Careful answers to religious questions with proper sourcing | دربارهٔ احکام و مسائل دینی پاسخ قابل‌اتکا و محتاطانه می‌خواهم | occasional | P2 | D | 4 | 4 | 1 | CAP-001, CAP-023, CAP-031, CAP-044, CAP-059 |
| NEED-312 | Etiquette and customs: congratulations, condolences, gifts, ta'arof messages | می‌خواهم آداب و رسوم، تبریک، تسلیت و هدیه را درست و مؤدب انجام دهم | monthly | P1 | C | 1 | 2 | 6 | CAP-009, CAP-023, CAP-026, CAP-027, CAP-052 |
| NEED-313 | Plan seasonal rituals and gatherings (Nowruz, Yalda, Ramadan, Muharram, nazri) | می‌خواهم برای نوروز، یلدا، رمضان و محرم و مراسم نذری و دعوت برنامه‌ریزی کنم | seasonal | P2 | C | 1 | 1 | 4 | CAP-001, CAP-018, CAP-025, CAP-026, CAP-027, CAP-060 |
| NEED-314 | Track and calculate religious obligations (qaza, khums, zakat, vows) | وظایف دینی و مالی مثل قضا، خمس، زکات و نذر را حساب و پیگیری کنم | occasional | later | D | 3 | 4 | 1 | CAP-018, CAP-025, CAP-026, CAP-044, CAP-059, CAP-060 |

## DOM-29 — Personal automation (اتوماسیون شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-315 | Automate recurring daily/weekly routines | می‌خواهم کارهای تکراری روزانه و هفتگی خودکار انجام شوند | daily | P0 | B | 1 | 1 | 14 | CAP-026, CAP-027, CAP-033, CAP-036, CAP-052 |
| NEED-316 | Build simple if-this-then-that rules in plain Persian | می‌خواهم قانون «اگر این شد، آن را انجام بده» بسازم | weekly | P2 | C | 2 | 2 | 4 | CAP-036, CAP-037, CAP-039, CAP-043, CAP-047 |
| NEED-317 | Watch things for me and alert on change (price, ad, slot, result) | می‌خواهم تغییرها و فرصت‌ها را برایم زیر نظر بگیرد و خبر دهد | daily | P3 | D | 1 | 2 | 3 | CAP-006, CAP-035, CAP-036, CAP-052 |
| NEED-318 | Delegate multi-step tasks with approval before consequential steps | می‌خواهم کاری چندمرحله‌ای را به دستیار بسپارم و فقط تأیید کنم | weekly | P3 | C | 3 | 3 | 4 | CAP-035, CAP-037, CAP-038, CAP-043, CAP-047, CAP-059 |
| NEED-319 | Bulk processing: sort files, extract data from receipts, messages, PDFs | می‌خواهم فایل‌ها و پیام‌های انبوه را سریع مرتب و استخراج کنم | monthly | P2 | C | 1 | 3 | 4 | CAP-016, CAP-017, CAP-018, CAP-021, CAP-032 |

## DOM-30 — Personal software and custom applications (نرم‌افزار و اپلیکیشن شخصی)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-320 | Describe a small personal tool and get it built (calculator, tracker, form) | می‌خواهم ابزار کوچکی را که فقط خودم لازمش دارم با توصیف بسازم | occasional | later | D | 2 | 2 | 5 | CAP-001, CAP-007, CAP-029, CAP-039, CAP-047 |
| NEED-321 | Personal trackers shaped to me (expenses, habits, study, health) | می‌خواهم ردیاب شخصی (هزینه، عادت، مطالعه، سلامت) به‌شکل خودم داشته باشم | daily | P1 | C | 1 | 3 | 8 | CAP-018, CAP-025, CAP-026, CAP-028, CAP-029 |
| NEED-322 | Customise assistant behaviour: tone, templates, shortcuts, personas | می‌خواهم رفتار دستیار را (لحن، قالب، میان‌بر) مطابق خودم تنظیم کنم | weekly | P1 | B | 1 | 1 | 11 | CAP-005, CAP-009, CAP-022, CAP-023, CAP-029 |

## DOM-31 — Everyday calculation and reference (محاسبه و اطلاعات روزمره)

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-323 | Quick exact conversions: Jalali/Gregorian/Hijri dates, units, rial/toman, currency | تبدیل تاریخ، واحد، ریال و تومان را سریع و بی‌اشتباه می‌خواهم | daily | P0 | B | 1 | 1 | 12 | CAP-004, CAP-007, CAP-027, CAP-060, CAP-061 |
| NEED-324 | Everyday calculators: instalments, interest, percentages, salary, discounts, splitting costs | می‌خواهم محاسبات روزمره مثل قسط، سود، درصد و حقوق را درست حساب کنم | weekly | P1 | C | 2 | 2 | 9 | CAP-007, CAP-018, CAP-026, CAP-056, CAP-061 |
| NEED-325 | Validate and format IDs and amounts: national ID, IBAN/Sheba, card, amount in words | می‌خواهم کدملی، شبا، شمارهٔ کارت و مبلغ حروفی را صحت‌سنجی یا بنویسم | monthly | P1 | C | 1 | 3 | 7 | CAP-004, CAP-049, CAP-051, CAP-056, CAP-061 |
| NEED-326 | Quick everyday facts with a stated source and date | پاسخ سریع و درست به پرسش‌های مرجع روزمره (ساعت کار، مسافت، قانون ساده، تعطیلی) می‌خواهم | daily | P1 | B | 2 | 1 | 21 | CAP-001, CAP-006, CAP-010, CAP-031 |

## DOM-32 — Crisis and resilience (outage, emergency) (بحران و تاب‌آوری (قطعی، اضطرار))

| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |
|---|---|---|---|---|---|---|---|---|---|
| NEED-327 | Keep a useful assistant when only the national network works | وقتی اینترنت بین‌الملل قطع است هم باید دستیار حداقل کار کند | occasional | P0 | B | 3 | 2 | 18 | CAP-001, CAP-005, CAP-025, CAP-051, CAP-052, CAP-059 |
| NEED-328 | Offline emergency kit: contacts, documents, medication, notes, maps | اطلاعات حیاتی‌ام (شماره‌ها، مدارک، دارو) را آفلاین دم‌دست داشته باشم | occasional | P1 | C | 2 | 4 | 6 | CAP-025, CAP-026, CAP-032, CAP-044, CAP-051, CAP-055, CAP-061 |
| NEED-329 | Calm, reliable emergency guidance (earthquake, strike, accident, first aid) | در شرایط اضطرار (زلزله، جنگ، حادثه) راهنمایی ساده و مطمئن می‌خواهم | occasional | P1 | D | 4 | 3 | 7 | CAP-001, CAP-010, CAP-051, CAP-052, CAP-059 |
| NEED-330 | Stay in touch with family during outages: queued messages and safety check-ins | وقتی ارتباط قطع است باز هم بتوانم پیام خانواده و خبر سلامتی بدهم | occasional | P2 | C | 2 | 3 | 4 | CAP-009, CAP-026, CAP-051, CAP-052, CAP-055 |
| NEED-331 | Low-bandwidth, data-cost-aware mode | با اینترنت کم‌حجم و گران هم بتوانم از دستیار استفاده کنم | daily | P1 | C | 1 | 1 | 3 | CAP-002, CAP-003, CAP-043, CAP-051, CAP-061 |
| NEED-332 | Plan around electricity/water/gas cuts and utility schedules | قطعی برق، آب و گاز و برنامهٔ خاموشی را پیش‌بینی و مدیریت کنم | weekly | later | D | 1 | 2 | 2 | CAP-026, CAP-051, CAP-052 |

## Summary

- Confidence: A 6, B 41, C 77, D 47 — **most of the catalog is reasoned (C) or hypothetical (D)**; only 27% is backed by a named source with data (A/B).
- Priority: P0 18, P1 56, P2 60, P3 26, later 11

## Open questions

- Which D-grade needs deserve a validation interview first? See [validation-plan.md](validation-plan.md).
- Several needs overlap across domains (e.g. rental tracking code, BNPL, family calendar); keep one canonical row and link others.

## Sources

Research files A–E (see [sources.md](sources.md)); every need row carries its own `sources` cell.