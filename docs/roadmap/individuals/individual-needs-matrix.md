# Individual Needs Matrix (ماتریس نیازهای افراد)

Compact segment × life-domain coverage matrix. Cell = **mean score (0-4)** of the needs in that domain for that segment. Scoring: 0 no meaningful relevance · 1 occasionally useful · 2 regularly useful · 3 highly important · 4 essential · **?** unknown (kept separate from 0, never averaged as 0). Every score is a **hypothesis** until validated (see [validation-plan.md](validation-plan.md)); unlike the business matrix (0/1/2), a 5-level scale is used because individuals rarely have a binary 'core / not needed' relationship to a domain.

Full data: [`data/segment-needs.csv`](data/segment-needs.csv) (4275 rows = 171 needs × 25 segments).

Segment columns are the numeric part of IND-xx (01 secondary student … 25 child via parent). See [individual-taxonomy.md](individual-taxonomy.md).

| Domain | n | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| DOM-01 Personal identity and profile | 8 | 2.2 | 2.4 | 2.5 | 2.4 | 2.4 | 2.4 | 2.4 | 2.6 | 2.5 | 2.8 | 2.4 | 2.5 | 2.4 | 2.8 | 2.6 | 2.8 | 2.8 | 2.2 | 2.8 | 3.1 | 2.5 | 2.4 | 2.2 | 3.1 | 0.2 |
| DOM-02 Communication and relationships | 5 | 1.4 | 1.0 | 2.8 | 2.6 | 2.6 | 2.4 | 2.6 | 3.0 | 2.2 | 2.2 | 2.6 | 2.4 | 2.2 | 1.4 | 0.8 | 2.4 | 2.6 | 2.4 | 1.8 | 1.8 | 1.6 | 2.2 | 2.2 | 1.6 | 0.0 |
| DOM-03 Knowledge and information | 3 | 2.0 | 2.0 | 3.0 | 3.0 | 3.0 | 2.7 | 2.7 | 3.0 | 3.0 | 2.7 | 3.0 | 2.7 | 2.3 | 2.0 | 2.0 | 3.0 | 3.0 | 3.0 | 3.3 | 3.0 | 2.7 | 2.7 | 2.3 | 3.0 | 0.3 |
| DOM-04 Education and learning | 7 | 1.7 | 2.1 | 2.1 | 2.3 | 1.9 | 1.3 | 0.7 | 0.4 | 1.4 | 1.3 | 0.9 | 0.6 | 2.0 | 0.1 | 0.1 | 0.3 | 1.1 | 0.4 | 0.1 | 0.3 | 0.3 | 0.9 | 2.0 | 1.6 | 0.1 |
| DOM-05 Work and productivity | 7 | 0.3 | 0.3 | 1.9 | 2.1 | 0.7 | 1.3 | 2.4 | 3.1 | 2.6 | 2.6 | 2.6 | 1.7 | 1.6 | 1.4 | 0.4 | 0.9 | 0.7 | 0.6 | 0.4 | 0.3 | 1.0 | 0.6 | 0.4 | 1.1 | 0.0 |
| DOM-06 Career development | 6 | 0.2 | 0.2 | 2.5 | 2.2 | 3.0 | 3.7 | 2.5 | 1.0 | 2.5 | 1.5 | 2.5 | 1.5 | 0.8 | 1.0 | 0.0 | 0.5 | 0.0 | 0.7 | 0.0 | 0.2 | 0.2 | 1.3 | 0.7 | 1.8 | 0.0 |
| DOM-07 Money and personal finance | 8 | 0.0 | 0.0 | 1.5 | 0.5 | 0.6 | 1.6 | 2.5 | 2.9 | 2.5 | 2.4 | 3.1 | 2.6 | 0.4 | 1.5 | 0.6 | 2.5 | 1.9 | 2.5 | 1.1 | 1.8 | 2.8 | 1.5 | 0.2 | 1.0 | 0.0 |
| DOM-08 Health and wellbeing | 5 | 0.8 | 1.0 | 1.6 | 1.6 | 1.4 | 1.4 | 2.2 | 2.2 | 2.2 | 1.8 | 2.2 | 1.4 | 1.2 | 1.8 | 2.0 | 3.4 | 3.2 | 2.0 | 4.0 | 3.6 | 1.4 | 2.4 | 1.2 | 2.8 | 0.0 |
| DOM-09 Fitness and nutrition | 3 | 1.0 | 1.0 | 2.0 | 1.3 | 1.0 | 1.3 | 2.0 | 1.0 | 1.7 | 1.7 | 1.7 | 1.3 | 1.3 | 1.0 | 0.7 | 2.7 | 2.3 | 2.0 | 1.7 | 2.7 | 0.3 | 3.3 | 2.0 | 2.0 | 0.0 |
| DOM-10 Family and parenting | 7 | 0.9 | 0.6 | 0.3 | 0.3 | 0.3 | 0.3 | 1.0 | 1.0 | 1.0 | 0.9 | 1.0 | 1.0 | 1.6 | 1.0 | 1.0 | 3.0 | 3.0 | 1.6 | 2.3 | 2.1 | 0.3 | 0.7 | 1.0 | 2.1 | 0.4 |
| DOM-11 Household management | 3 | 0.3 | 0.3 | 1.7 | 1.3 | 0.7 | 0.7 | 1.7 | 1.7 | 1.7 | 1.3 | 1.7 | 1.3 | 1.3 | 1.7 | 1.7 | 4.0 | 3.0 | 3.0 | 2.7 | 3.3 | 0.3 | 2.0 | 0.3 | 2.3 | 0.0 |
| DOM-12 Shopping and consumption | 5 | 0.6 | 0.6 | 2.4 | 1.6 | 0.8 | 1.8 | 2.4 | 2.4 | 2.4 | 2.0 | 2.4 | 3.0 | 2.2 | 2.6 | 2.0 | 3.6 | 3.2 | 3.6 | 1.8 | 2.2 | 1.6 | 2.6 | 1.6 | 1.8 | 0.0 |
| DOM-13 Transportation and travel | 5 | 0.6 | 0.2 | 1.8 | 1.8 | 1.6 | 1.2 | 2.8 | 3.2 | 2.8 | 2.8 | 2.8 | 2.4 | 2.8 | 2.8 | 2.0 | 2.4 | 3.2 | 3.0 | 1.8 | 2.2 | 1.6 | 3.2 | 1.4 | 2.0 | 0.0 |
| DOM-14 Government and administrative services | 6 | 0.5 | 0.8 | 2.0 | 2.0 | 1.8 | 2.2 | 2.5 | 2.8 | 2.2 | 2.8 | 2.7 | 2.5 | 2.2 | 2.7 | 2.3 | 2.5 | 2.7 | 2.5 | 2.2 | 2.5 | 1.8 | 1.0 | 0.7 | 2.5 | 0.0 |
| DOM-15 Legal and contractual needs | 6 | 0.0 | 0.0 | 1.7 | 2.0 | 1.8 | 2.2 | 2.7 | 3.5 | 2.7 | 2.7 | 3.2 | 3.0 | 2.0 | 3.2 | 2.3 | 3.0 | 3.0 | 3.5 | 2.3 | 2.8 | 3.0 | 1.3 | 0.2 | 2.5 | 0.0 |
| DOM-16 Creativity and content creation | 5 | 1.2 | 0.2 | 2.2 | 1.6 | 1.2 | 1.2 | 1.6 | 2.6 | 1.4 | 1.8 | 2.8 | 3.8 | 2.4 | 1.8 | 1.4 | 2.0 | 1.8 | 2.2 | 0.8 | 1.6 | 0.6 | 3.2 | 2.6 | 2.0 | 0.4 |
| DOM-17 Entertainment and leisure | 3 | 2.0 | 0.7 | 3.0 | 2.0 | 1.7 | 1.7 | 2.7 | 1.7 | 2.7 | 1.7 | 2.3 | 2.3 | 2.3 | 1.7 | 1.3 | 2.7 | 3.0 | 3.0 | 2.0 | 3.0 | 1.3 | 4.0 | 3.7 | 2.7 | 1.7 |
| DOM-18 Time management and planning | 4 | 2.5 | 3.0 | 3.8 | 3.2 | 3.0 | 2.8 | 3.5 | 3.5 | 2.8 | 3.2 | 3.2 | 3.0 | 3.2 | 2.5 | 2.0 | 3.2 | 3.5 | 3.0 | 3.0 | 2.2 | 2.5 | 3.0 | 2.5 | 2.5 | 1.0 |
| DOM-19 Goals and personal development | 5 | 1.6 | 2.8 | 3.0 | 3.0 | 3.0 | 3.4 | 3.0 | 3.2 | 3.2 | 3.0 | 3.2 | 3.0 | 2.4 | 2.0 | 1.6 | 2.8 | 2.2 | 2.8 | 2.4 | 2.6 | 2.8 | 3.6 | 2.8 | 1.8 | 1.0 |
| DOM-20 Personal documents and records | 6 | 1.2 | 1.2 | 2.8 | 3.2 | 3.7 | 3.2 | 2.8 | 3.2 | 3.0 | 3.3 | 3.3 | 3.0 | 2.5 | 2.0 | 1.7 | 3.5 | 3.0 | 3.2 | 2.8 | 2.5 | 2.3 | 2.3 | 1.5 | 2.2 | 1.0 |
| DOM-21 Personal knowledge management | 4 | 2.2 | 2.2 | 3.5 | 3.8 | 3.0 | 3.0 | 3.5 | 3.5 | 4.0 | 3.8 | 4.0 | 3.2 | 3.2 | 2.2 | 1.2 | 3.0 | 3.2 | 2.8 | 3.0 | 2.2 | 3.0 | 3.5 | 2.8 | 3.2 | 1.0 |
| DOM-22 Digital life and online services | 4 | 1.5 | 1.5 | 3.2 | 3.0 | 3.5 | 3.0 | 3.8 | 3.8 | 3.2 | 3.5 | 3.8 | 3.2 | 3.0 | 2.8 | 2.2 | 3.8 | 3.2 | 3.0 | 3.0 | 3.0 | 3.0 | 3.0 | 2.2 | 3.0 | 1.0 |
| DOM-23 Social and community participation | 4 | 1.8 | 1.5 | 3.0 | 2.5 | 2.0 | 2.2 | 3.5 | 3.8 | 2.5 | 2.5 | 2.5 | 3.5 | 3.5 | 2.2 | 2.5 | 3.8 | 4.0 | 3.0 | 2.8 | 3.2 | 2.0 | 3.5 | 3.0 | 1.8 | 1.0 |
| DOM-24 Safety, privacy and security | 10 | 1.9 | 1.9 | 2.9 | 2.9 | 2.9 | 2.5 | 3.1 | 3.2 | 3.2 | 3.4 | 3.2 | 3.2 | 2.4 | 2.1 | 2.0 | 3.0 | 3.4 | 2.6 | 3.3 | 2.9 | 3.2 | 2.5 | 3.1 | 3.3 | 0.5 |
| DOM-25 Housing and property | 6 | 1.0 | 1.0 | 2.3 | 2.3 | 2.3 | 2.3 | 3.5 | 3.7 | 2.8 | 3.2 | 3.0 | 3.0 | 2.0 | 2.7 | 2.0 | 3.7 | 3.5 | 3.7 | 3.0 | 3.0 | 3.0 | 2.7 | 1.5 | 1.8 | 1.0 |
| DOM-26 Personal projects | 3 | 1.3 | 1.7 | 3.0 | 2.7 | 2.3 | 2.3 | 3.0 | 3.7 | 3.3 | 3.0 | 3.3 | 3.3 | 2.3 | 2.3 | 2.7 | 3.7 | 3.3 | 3.7 | 2.7 | 3.0 | 2.7 | 3.3 | 2.3 | 2.0 | 1.0 |
| DOM-27 Business and income generation | 8 | 0.0 | 0.0 | 0.8 | 0.5 | 0.5 | 0.9 | 0.6 | 2.4 | 1.4 | 1.4 | 2.9 | 2.6 | 0.8 | 2.0 | 1.4 | 0.9 | 0.4 | 0.2 | 0.1 | 0.5 | 0.8 | 1.0 | 0.0 | 0.4 | 0.0 |
| DOM-28 Spiritual, cultural and religious life | 7 | 1.4 | 1.4 | 1.6 | 1.4 | 1.3 | 1.4 | 1.7 | 1.7 | 1.3 | 1.4 | 1.4 | 1.4 | 2.0 | 1.6 | 1.6 | 3.0 | 2.3 | 2.3 | 2.0 | 3.1 | 1.6 | 1.9 | 1.6 | 1.6 | 0.0 |
| DOM-29 Personal automation | 5 | 0.6 | 1.4 | 1.2 | 1.4 | 1.8 | 1.6 | 2.0 | 2.6 | 2.4 | 1.8 | 2.8 | 2.6 | 0.8 | 0.8 | 0.6 | 1.8 | 1.6 | 1.4 | 1.4 | 0.6 | 2.4 | 1.8 | 0.6 | 0.8 | 0.2 |
| DOM-30 Personal software and custom applications | 3 | 1.0 | 1.3 | 2.7 | 2.3 | 1.0 | 2.0 | 2.3 | 2.7 | 3.7 | 2.3 | 3.0 | 2.7 | 2.3 | 1.3 | 1.0 | 2.0 | 1.3 | 1.7 | 1.0 | 1.0 | 1.7 | 3.0 | 1.3 | 1.7 | 0.3 |
| DOM-31 Everyday calculation and reference | 4 | 2.0 | 1.8 | 2.8 | 2.2 | 2.2 | 2.0 | 3.0 | 3.0 | 2.2 | 2.8 | 3.0 | 3.0 | 2.0 | 2.2 | 1.8 | 3.2 | 2.2 | 3.0 | 2.0 | 2.0 | 3.2 | 1.8 | 2.0 | 1.8 | 0.0 |
| DOM-32 Crisis and resilience (outage, emergency) | 6 | 1.7 | 1.8 | 2.3 | 1.8 | 2.0 | 1.5 | 2.2 | 2.0 | 1.8 | 1.8 | 1.8 | 1.8 | 1.8 | 2.2 | 2.5 | 3.0 | 3.0 | 1.8 | 3.0 | 2.7 | 1.8 | 1.7 | 1.8 | 2.7 | 0.0 |

## Segments by number of highly important needs (score ≥ 3)

| Segment | Name | High needs | Essential (4) |
|---|---|---|---|
| IND-16 | Household manager | 107 | 46 |
| IND-08 | Manager and small-business owner | 107 | 35 |
| IND-11 | Freelancer and remote worker | 107 | 27 |
| IND-17 | Parents of children and teens | 105 | 37 |
| IND-12 | Content creator and online seller | 98 | 16 |
| IND-07 | Salaried employee | 89 | 25 |
| IND-09 | Technical professional (developer, engineer) | 86 | 18 |
| IND-18 | Couples preparing marriage and newlyweds | 85 | 30 |
| IND-03 | Undergraduate student | 85 | 13 |
| IND-10 | Licensed professional (doctor, lawyer, accountant, architect) | 83 | 21 |
| IND-20 | Retired and older adult | 77 | 23 |
| IND-19 | Family caregiver | 71 | 24 |
| IND-22 | Lifestyle and hobby enthusiast | 70 | 21 |
| IND-04 | Graduate student and researcher | 68 | 13 |
| IND-05 | Migration and study-abroad applicant | 65 | 18 |
| IND-06 | Job seeker and new graduate | 63 | 9 |
| IND-21 | Saver and retail investor | 61 | 14 |
| IND-13 | Teacher and tutor | 61 | 6 |
| IND-24 | Person with accessibility needs | 57 | 13 |
| IND-14 | Tradesperson and field worker | 49 | 10 |
| IND-23 | Teenager (13-17) | 48 | 12 |
| IND-15 | Farmer and rural resident | 35 | 3 |
| IND-02 | Konkur candidate | 27 | 4 |
| IND-01 | Secondary school student | 15 | 1 |
| IND-25 | Child under 13 (via parent) | 1 | 0 |

## Needs shared by most segments (reach)

| Need | English | Segments scoring ≥3 | Segments scoring ≥2 |
|---|---|---|---|
| NEED-309 | Jalali calendar with official holidays and religious/national occasions | 23/23 | 23/23 |
| NEED-003 | Be understood and answered in my own register: colloquial Persian, mixed Finglish/English, and non-Persian mother tongues | 22/23 | 23/23 |
| NEED-200 | Do not forget what I must do (reminders and tasks) | 22/23 | 23/23 |
| NEED-334 | Transparent costs and spending caps in toman | 22/23 | 23/23 |
| NEED-338 | Natural Persian register: formal, colloquial, mixed English, and local languages | 22/23 | 23/23 |
| NEED-215 | Capture notes and ideas and find them later | 21/23 | 23/23 |
| NEED-227 | Check whether a message, link or call is a scam | 21/23 | 23/23 |
| NEED-228 | Know exactly what to do now if my account is hijacked or I was defrauded | 21/23 | 23/23 |
| NEED-333 | See, edit and delete what the assistant remembers about me | 21/23 | 23/23 |
| NEED-010 | Get a trustworthy, current, sourced answer to an everyday question and compare options before deciding | 20/23 | 23/23 |
| NEED-201 | One view of my day and week with Jalali calendar and Iranian holidays | 20/23 | 23/23 |
| NEED-206 | A private place to reflect, journal and be heard | 20/23 | 23/23 |
| NEED-326 | Quick everyday facts with a stated source and date | 20/23 | 23/23 |
| NEED-337 | Honest uncertainty: hallucination warnings, sources, and "I don't know" | 20/23 | 23/23 |
| NEED-202 | Never miss official and recurring deadlines (instalments, insurance, cheque dates, renewals) | 20/23 | 20/23 |
| NEED-223 | Keep up with overloaded group chats (family, class, work, building) | 19/23 | 23/23 |
| NEED-218 | See and control what the assistant knows and remembers about me | 19/23 | 22/23 |
| NEED-219 | Get unstuck when SMS codes, logins or e-government portals fail | 19/23 | 20/23 |
| NEED-225 | Write the right message for social obligations (condolences, congratulations, polite refusals) | 18/23 | 23/23 |
| NEED-240 | Move a personal long-running project forward (thesis, book, app, side income) | 18/23 | 23/23 |
| NEED-335 | Know where my sensitive data goes and who can see it | 18/23 | 23/23 |
| NEED-207 | Think through big life decisions (migrate or stay, change job, buy now or wait) | 18/23 | 22/23 |
| NEED-123 | Step-by-step guidance through government e-services | 18/23 | 21/23 |
| NEED-210 | Track expiry and renewal of IDs and cards (passport, licence, insurance, car documents) | 18/23 | 21/23 |
| NEED-033 | Make the monthly budget work under high inflation: plan, track and adjust spending | 18/23 | 20/23 |

## Open questions

- Scores were assigned by structured judgement from research files and segment definitions, not measured: which segments' columns should be validated first?
- Should IND-24 (accessibility) stay a segment or become only an attribute (ATT-ACC)?

## Sources

See [methodology.md](methodology.md) and [sources.md](sources.md).