# Progressive disclosure and navigation (نمایش تدریجی امکانات)

Status: PROPOSAL. No UI exists: the consumer chat surface is absent today (capabilities.csv, CAP-001 note) and the project's UI catalog rules (FD-27) would govern any real build. #344 (personal AI assistant for individuals in Iran) and #381 (personal OS vision) are on hold. Companions: [onboarding.md](onboarding.md), [personalization.md](personalization.md).

Why: the registry holds 63 capabilities and 36 packs. Showing them all would overwhelm the users the research expects (only 32-42% use AI at all; 35.6% have not even heard what it is [VERIFIED/SECONDARY, research-E]; older, rural and low-education groups are far lower). Yet the same capabilities serve everyone, so the answer is to reveal, not to build different products [INFERENCE].

## 1. Visibility tiers

capabilities.csv already carries a `default_visibility` value per capability (default, onboarding, contextual, manual). This doc extends it into eight tiers that a UI can implement.

| Tier | Meaning | Examples (IDs from the registry) |
|---|---|---|
| 1. Everyone, from first visit | Needed for the first useful minute | CAP-001 chat; CAP-004 Persian/English handling; CAP-024 history (if saving enabled); CAP-040 sign-in; CAP-044 privacy centre link; CAP-043 usage visibility |
| 2. After onboarding | Appears once the user answered a card or completed a task | CAP-022 profile; CAP-026 reminders; CAP-027 Jalali calendar; CAP-025 notes; CAP-028 goals (from ONB-024) |
| 3. Only when relevant | Surfaces from the user's own request or content | CAP-016 document understanding when a file is attached; CAP-006 web search when facts are needed; CAP-058 scam check when a suspicious link is pasted; CAP-011 voice when the mic is tapped |
| 4. Manual activation | Present in a "More" list, off until the user switches it on | Packs: PACK-02, 05, 06, 09, 12, 14, 18, 20, 22, 27, 28; CAP-013 natural voice conversation; CAP-015 image generation |
| 5. AI-recommended | Suggested with a reason and a dismiss option, at most once per week per item | A pack matching repeated requests (for example PACK-14 after three money questions); CAP-033 daily briefing; PACK-36 offline kit after failures |
| 6. Explicit permission required | Needs a consent step with scope and expiry | CAP-037 agents with approval; CAP-039 automations; CAP-047 integrations and permissions; CAP-055 check-in and SOS; CAP-041 wallet top-up |
| 7. Hidden but available | Advanced, reachable by search or Settings only | CAP-005 model choice and routing; CAP-029 projects; CAP-031 personal knowledge base; CAP-045 export; CAP-048 devices and sessions; PACK-32 app builder (wave W6) |
| 8. Never auto-activate | Opt-in only, never suggested by inference alone | PACK-21 health organisation; PACK-33 cultural and spiritual; PACK-35 elder care; PACK-15 investment research; any child profile (CAP-050); sensitive memory (health, religion) |

Rule: a tier-5 suggestion never targets a tier-8 item. Tier 8 appears only if the user opens it themselves or asks directly (contextual trigger in the question bank).

## 2. Surface-by-surface evaluation

| Surface | What it is | Visible to | Role in progressive disclosure | Notes |
|---|---|---|---|---|
| Chat (گفتگو) | Primary, always available | Everyone | The universal entry (CAP-001 reaches ~41% of weighted need) | Must work first; others are optional |
| Home / Today (امروز) | Tasks, reminders, calendar, open threads, briefing | After first reminder or goal | Default home for returning users; builds from CAP-026, 027, 033, 053 | Hidden for guests; empty state shows examples |
| Projects (پروژه‌ها) | Named bundles of chats, files, tasks | Advanced tier 7 | Only once a user has two or more threads on a topic | CAP-029 is only proposed |
| Personal tools (ابزارها) | Calculators, converters, checks (CAP-056, 058, 061) and packs' small tools | After onboarding, "Tools" entry | Gateway to deterministic capabilities that work without a model (offline-friendly) | Good for low-connectivity use (CAP-051) |
| Personal apps (اپ‌های شخصی) | Generated personal apps (PACK-32, CAP-039) | Hidden, advanced | Revealed late, never to first-time users | W6 wave; hold per founder decision on #380/#381 |
| Library (کتابخانه) | Notes, saved answers, files, bookmarks | After first save | CAP-025, 030, 031, 032 | Only appears once something is saved |
| Activity (فعالیت) | What the assistant did on the user's behalf (CAP-038) | After first agent or automation | Trust surface; implemented as an event log today | Not shown before any action exists |
| Notifications (اعلان‌ها) | Reminders and briefings by channel (CAP-052) | After first reminder or channel choice | Channel set via ONB-006; quiet hours | Respect cost: SMS costs money |
| Profile / Settings (پروفایل و تنظیمات) | Profile, privacy centre, memory, permissions, accessibility | Everyone (a single icon) | Where tier 7 lives; the control point for CAP-044 | Never more than two taps from chat |

## 3. Navigation model (proposal)

Principle: ordinary users see one screen (chat) plus at most three tabs; advanced users get the rest through a "More" sheet and search; no feature gets a permanent slot until the user has used it.

Ordinary mode (default, ATT-DIG-02/03): Chat, Today (after first reminder), Library (after first save), plus a profile icon. Advanced mode (ATT-DIG-04/05, chosen in Settings or discovered by use): adds Projects, Tools, Activity, Packs and Apps through More; keyboard shortcuts and model choice. Simple mode (ATT-DIG-01/02, ATT-ACC-*): one big voice-first chat with large text and two tabs only.

```mermaid
flowchart TD
    subgraph Ordinary[Ordinary mode: at most 3 tabs plus profile]
        C[Chat]
        T[Today: appears after first reminder or goal]
        L[Library: appears after first save]
        PR[Profile icon: settings and privacy centre]
    end
    subgraph More[More sheet: reached from chat or search]
        PK[Packs: activate or deactivate]
        TL[Tools: calculators and checks]
        PJ[Projects]
        AC[Activity]
        AP[Personal apps]
        N[Notifications settings]
    end
    C --> T
    C --> L
    C --> PR
    C -. contextual suggestion .-> PK
    PR --> More
    T --> N
    PR --> AC
    More --> AP
    subgraph Never[Opt-in only, never suggested by inference]
        H[Health]
        R[Religious and cultural]
        E[Elder care]
        I[Investment]
    end
    PK -. user opens explicitly .-> Never
```

How a surface appears: (1) data trigger (the first reminder shows Today; the first saved item shows Library); (2) the user picks an interest (the pack becomes offered, not active); (3) the user asks for it in chat; (4) search or More. A surface that has never been used is never promoted in the main navigation.

## 4. Rules

1. Add before you hide: never remove an element a user is using; collapse only after prolonged non-use and say where it went.
2. One new thing per session after day 1 (matches the onboarding cap).
3. Every revealed feature has a plain "what is this" and a one-tap turn-off.
4. Suggestions explain why ("because you asked about X twice") and can be dismissed forever.
5. Degraded mode: when the connection is poor or international access is cut, the UI shows offline-capable tiles first (reminders, notes, calculators; CAP-051, 061, PACK-36) and greys out model features with an honest explanation. CAP-051 is absent today (no service worker), so this is a requirement, not a claim.
6. Accessibility modes are navigation modes, not separate products; voice-first users (ATT-ACC-01) get the same capabilities.

## 5. Open items for validation

- Which tabs actually appear for the top segments? Needs prototype tests with students (IND-03), parents (IND-17), creators (IND-12) and older users (IND-20); the segment ranking is hypothesis-driven (analysis_summary.md).
- Is "More" discoverable for low-literacy users, or should packs appear as cards on Today?
- Are the eight tiers too many to maintain? A simpler three-level scheme (default, contextual, advanced) may suffice [HYPOTHESIS].

## Open questions

- Which surfaces ship in the first prototype, given no consumer chat UI exists and #344/#381 are on hold?
- Should the Today view be the default home even for chat-first users?
- How should the app handle PACK-33 (cultural and spiritual), which many users may want but which is sensitive (tier 8)?
- Do projects and personal apps belong in the core product or in a later "power" layer?
- How is progress through tiers measured without profiling users beyond what they consent to?
- What is the web, PWA or native decision? Not made; this model assumes a responsive web or PWA surface only.

## Sources

- data/capabilities.csv (default_visibility, karbaft_status), feature-packs.csv, attributes.csv (ATT-DIG, ATT-ACC), segments.csv.
- research-E-needs-evidence.md and research-A-demographics.md (AI usage by age, education, region).
- gen/analysis_summary.md (capability reach and coverage).
