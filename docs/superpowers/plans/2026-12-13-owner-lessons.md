# Plain-Language Lessons for Owners Implementation Plan

> **Status: executed, merged in #232.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Five short lessons on a «راهنما» page in every site's dashboard, linked from the screens where each idea is set up.

**Architecture:** A lesson is a typed data file in the dashboard's source; one component draws any lesson; two routes (`/guide`, `/guide/<id>`) list and show them. Optional media lives next to the lessons and ships in the build, under a size budget enforced by a unit test. Nothing on the server changes.

**Tech Stack:** SvelteKit 5 + TypeScript in `web/dashboard` (vitest, Playwright in Docker). `pnpm`, never `npm`.

**Spec:** `docs/superpowers/specs/2026-12-13-owner-lessons-design.md` (approved 2026-12-13, FD-45). Issue #202.

**Starts after** PR #225 (the first-run checklist) is merged into `dev`: Task 3 edits its card. Build in the warm worktree `.worktrees/onboarding-checklist` after that lane is cleaned, or a fresh one off `dev` if disk allows (check `df -h` first; reuse beats a cold build).

## Global Constraints

- No kernel change, no server change: every file is under `web/dashboard`.
- No new dependencies; nothing loaded from another host.
- Persian, right to left, usable at 360 px; the lesson view is a catalog entry (FD-27); kit tokens only (`pnpm lint:styles`).
- Every lesson has, in order: the question (title), a one-sentence answer, an everyday comparison, 3–5 steps, "your part" and "our part" lists, 2–4 words each with one plain line, optional media, optional link to the real screen.
- No media → nothing drawn for it (no empty frame). Media has a text alternative.
- Media budget: at most 400 KB per lesson and 2 MB in total, checked by a test.
- A moving picture does not play on its own when the visitor's device asks for reduced motion.
- Lessons show no data of the site and are the same for every role.
- Every "our part" line is true of the product on the day it ships. The founder reads the five texts in the PR.
- Gates: `pnpm test`, `pnpm check`, `pnpm lint:styles`, `pnpm e2e:docker`; `pnpm build` at the end (the server embeds it).
- Commits are conventional and end with `(#202)`.

## Review Focus

1. **An unknown lesson address** (`/guide/xyz`): a plain «این درس پیدا نشد» with a link back to the guide, never a blank page or an error panel. Test in Task 1.
2. **Reduced motion:** a video lesson shows a still first frame with play controls instead of playing. Test in Task 1.
3. **A long Persian line at 360 px:** no horizontal scroll on the guide or a lesson. Test in Task 3.
4. **A lesson with neither media nor a screen link** draws no empty frame and no dead link. Test in Task 1.
5. **A new lesson file that breaks the shape** (2 steps, 6 words, missing alt text): a unit test fails, so it cannot ship. Test in Task 1.

---

### Task 1: The lesson model, the view and the guide pages

**Files:**
- Create: `web/dashboard/src/lib/lessons/types.ts`, `web/dashboard/src/lib/lessons/index.ts`, `web/dashboard/src/lib/lessons/website.ts`, `web/dashboard/src/lib/lessons/media/.gitkeep`
- Create: `web/dashboard/src/lib/lessons/lessons.test.ts` (shape and budget)
- Create: `web/dashboard/src/lib/components/patterns/Lesson.svelte`, `Lesson.catalog.ts`, `Lesson.test.ts`; export from `patterns/index.ts`
- Create: `web/dashboard/src/lib/messages/guide.ts`
- Create: `web/dashboard/src/routes/guide/menu.ts`, `routes/guide/+page.svelte`, `routes/guide/[id]/+page.svelte` (follow how `routes/e/[type]` is served by the static build)

**Interfaces — Produces:**

```ts
// $lib/lessons/types.ts
export type LessonId = 'website' | 'domain' | 'payment' | 'sms' | 'ai';
export interface LessonMedia { src: string; kind: 'image' | 'video'; alt: string; bytes: number }
export interface Lesson {
  id: LessonId;
  title: string;          // the question
  short: string;          // a two-or-three-word label for links, e.g. «دامنه»
  answer: string;         // one sentence
  comparison: string;     // the everyday comparison
  steps: string[];        // 3–5
  yours: string[];        // what the owner does
  ours: string[];         // what Karbaft does
  words: { term: string; meaning: string }[]; // 2–4
  media?: LessonMedia;
  screen?: { href: string; label: string };   // dashboard path without base
}
// $lib/lessons/index.ts
export const LESSONS: Lesson[];                 // in the order of the spec's table
export function lessonById(id: string): Lesson | undefined;
// patterns/Lesson.svelte — props: { lesson: Lesson }
```

`bytes` is the file's size, written by hand when the file is added; the budget test checks it against the real file on disk so it cannot drift.

Menu entry: `{ label: GUIDE.nav ('راهنما'), href: '/guide', icon: <a kit icon for help or a book>, order: 5, section: 'home' }`, no permission.

The `website` lesson's fixed copy (the rest of its fields are written to the rules in Global Constraints and checked against the product):

| field | text |
|---|---|
| title | `سایت چطور کار می‌کند؟` |
| short | `سایت` |
| answer | `سایت شما چند صفحه است که روی یک رایانهٔ همیشه‌روشن نگه داشته می‌شود و هر کس نشانی آن را بزند، آن صفحه‌ها را می‌بیند.` |
| comparison | `مثل یک مغازه: رایانه همان مغازه است، صفحه‌ها ویترین‌اند و نشانی سایت پلاک سر در.` |
| screen | `{ href: '/settings/site', label: 'تنظیمات سایت' }` |

- [ ] **Step 1: Write the failing tests.**
  - `lessons.test.ts`: `every lesson has the shape the spec fixes` (for each of `LESSONS`: non-empty `title`, `short`, `answer`, `comparison`; `steps.length` 3–5; `yours` and `ours` non-empty; `words.length` 2–4; `media` absent or with non-empty `alt`; ids unique); `the shape check rejects a broken lesson` (a hand-made lesson with 2 steps and one with 6 words fail the same check, exported as `lessonProblems(l: Lesson): string[]` from `types.ts`); `media stays within the budget` (for each lesson with media, the file under `src/lib/lessons/media/` exists, its size equals `bytes`, is ≤ 400 KB; the sum is ≤ 2 MB).
  - `Lesson.test.ts`: `draws the parts in order` (title, answer, comparison, steps as an ordered list, the two lists under «کار شما» and «کار کارباف», the words); `no media and no screen draw nothing for them` (no `figure`, no `video`, no `img`, no link); `a screen link points at base + href`; `a video does not play by itself under reduced motion` (with `matchMedia('(prefers-reduced-motion: reduce)')` true: `video` has `controls` and no `autoplay`; with it false: `autoplay`, `muted`, `loop`, `playsinline`).
  - Route test beside the guide page, in the style of `src/routes/overview.test.ts`: `the guide lists every lesson with a link to it`; `an unknown lesson says so and links back` (text `این درس پیدا نشد`, a link to `/guide`).
- [ ] **Step 2: Run them and see them fail.** `pnpm test lessons Lesson guide`. Expected: fail, modules missing.
- [ ] **Step 3: Implement** the types, `lessonProblems`, the `website` lesson, `LESSONS` (only `website` for now), the component, the two routes, the menu entry, the messages (`nav: 'راهنما'`, page description `چیزهایی که خوب است دربارهٔ سایتتان بدانید. هر کدام دو دقیقه.`, headings `کار شما`, `کار کارباف`, `واژه‌هایی که می‌شنوید`, `برو به {label}`, not-found `این درس پیدا نشد`, back `بازگشت به راهنما`), and the catalog entry (`id: 'lesson'`, `kind: 'pattern'`, fixtures `plain` and `with-media` — the second uses a small image fixture under `src/lib/components/patterns/fixtures` or the existing fixtures folder, never under `lessons/media`).
- [ ] **Step 4: Run the tests and checks.** `pnpm test && pnpm check && pnpm lint:styles`. Expected: pass.
- [ ] **Step 5: Commit.** `feat(dashboard): a guide page with lessons, the first one on how a site works (#202)`

### Task 2: The other four lessons

**Files:**
- Create: `web/dashboard/src/lib/lessons/domain.ts`, `payment.ts`, `sms.ts`, `ai.ts`
- Modify: `web/dashboard/src/lib/lessons/index.ts` (add them in the spec's order)

**Interfaces — Consumes:** `Lesson` and `lessonProblems` from Task 1.

Fixed copy; every other field follows the Global Constraints rules:

| id | title | short | answer | comparison | screen |
|---|---|---|---|---|---|
| `domain` | `دامنه چیست و چطور خریده می‌شود؟` | `دامنه` | `دامنه نشانی سایت شماست، مثل example.ir، که سالانه اجاره می‌شود و به سایتتان وصل می‌شود.` | `مثل پلاک و نشانی مغازه: مردم با آن پیدایتان می‌کنند و هر سال باید تمدیدش کنید.` | `{ href: '/settings/site', label: 'تنظیمات سایت' }` |
| `payment` | `پرداخت آنلاین چطور کار می‌کند؟` | `پرداخت` | `مشتری در صفحهٔ امن بانک پول می‌دهد و بانک نتیجه را به سایت شما خبر می‌دهد.` | `مثل کارت‌خوان روی پیشخوان: شما کارت مشتری را نمی‌بینید، فقط می‌فهمید پرداخت شد یا نه.` | `{ href: '/wallet', label: 'کیف پول' }` |
| `sms` | `پیامک چطور کار می‌کند؟` | `پیامک` | `سایت متن پیامک را به یک سامانهٔ پیامک می‌دهد و آن سامانه آن را به گوشی مشتری می‌رساند.` | `مثل پست: شما نامه را می‌نویسید و ادارهٔ پست آن را به در خانه می‌برد، و برای هر نامه هزینه‌ای می‌گیرد.` | `{ href: '/settings/notify', label: 'تنظیمات اعلان‌ها' }` |
| `ai` | `دستیار هوشمند چطور کار می‌کند؟` | `دستیار` | `دستیار پرسش شما را همراه با اطلاعاتی که اجازه داده‌اید به یک مدل هوش مصنوعی می‌فرستد و پاسخ را برایتان می‌آورد.` | `مثل یک منشی تازه‌کار که فقط پرونده‌هایی را می‌بیند که شما به او می‌دهید.` | `{ href: '/settings/brain', label: 'تنظیمات دستیار' }` |

What the "our part" lines may say is bounded by the product; check each against the code and write the file:line in the report. What is known: payments go through Zibal (`crates/providers/zibal`); usage is paid from a prepaid wallet per business (FD-20); SMS goes through Kavenegar (`crates/providers/kavenegar`) with one gateway today; the AI goes through AvalAI or a local model over an OpenAI-compatible contract (`crates/providers/openai_compat`), and personal data is redacted before an AI call (project constraint). For the domain lesson, say only what Karbaft does today: a new site lives at `<name>.karbaft.ir`; whether connecting an owner's own domain is done for them must be checked (deploy docs, `deploy/`), and if it is a manual step by us, say «ما آن را برایتان وصل می‌کنیم» only if that is the practice; otherwise ask the controller. Never name prices.

- [ ] **Step 1: Extend the shape test** `every lesson has the shape the spec fixes` to require exactly the five ids, in the order `website, domain, payment, sms, ai`. Run `pnpm test lessons`: fails (four missing).
- [ ] **Step 2: Write the four files** and add them to `LESSONS`.
- [ ] **Step 3: Run the tests and checks.** `pnpm test && pnpm check`. Expected: pass.
- [ ] **Step 4: Commit.** `feat(dashboard): lessons on domains, payment, SMS and the assistant (#202)`

### Task 3: Links from the screens, the checklist and the end-to-end views

**Files:**
- Create: `web/dashboard/src/lib/components/patterns/LessonLinks.svelte` (and its catalog entry and test)
- Modify: `web/dashboard/src/routes/settings/[group]/+page.svelte` (in `PageHeader`'s `actions`), `web/dashboard/src/routes/wallet/+page.svelte` (same), `web/dashboard/src/lib/components/patterns/OnboardingChecklist.svelte` (one line)
- Create: `web/dashboard/e2e/guide.spec.ts` and its screenshots

**Interfaces — Consumes:** `LESSONS`, `lessonById`. **Produces:**

```ts
// $lib/lessons/index.ts
export const SCREEN_LESSONS: Record<'site' | 'notify' | 'brain' | 'wallet', LessonId[]>;
// = { site: ['website', 'domain'], notify: [], brain: ['ai'], wallet: ['payment'] }  (notify is the Bale alerts screen, not SMS; ruled 2026-12-13)
// patterns/LessonLinks.svelte — props: { ids: LessonId[] }
```

`LessonLinks` draws nothing for an empty list; one id → one link `این چیست؟` to `base + '/guide/' + id`; several ids → one link per lesson labelled with its `short`, after a muted `راهنما:`. The settings page passes `SCREEN_LESSONS[group]` when the group has an entry, otherwise nothing. The checklist card gets one line under its progress: `راهنمای ساده: سایت، دامنه، پرداخت، پیامک و دستیار` as a link to `/guide`, shown only while the list is drawn (not with the finished line).

- [ ] **Step 1: Write the failing unit tests** (`LessonLinks.test.ts`): `one lesson reads «این چیست؟»`; `two lessons read their short names`; `no lessons draw nothing`. In `OnboardingChecklist.test.ts`: `the open list links to the guide` and `the finished line does not`.
- [ ] **Step 2: Run them and see them fail.** `pnpm test LessonLinks OnboardingChecklist`.
- [ ] **Step 3: Implement** `SCREEN_LESSONS`, `LessonLinks` (+ catalog entry `lesson-links`), the two page changes and the checklist line.
- [ ] **Step 4: Write `e2e/guide.spec.ts`** in the style of `e2e/overview.spec.ts`: screenshots `guide-<width>-<mode>.png` of the guide and `lesson-domain-<width>-<mode>.png` at 360 and 1280, light and dark; axe clean on both pages in both modes; `nothing scrolls sideways at 360` (`document.documentElement.scrollWidth <= innerWidth` on the guide and on every lesson); `the settings page for the site links to two lessons` (mock the settings API as `e2e/settings.spec.ts` does).
- [ ] **Step 5: Produce the screenshots and run the suite.** `pnpm e2e:update`, look at each new image, then `pnpm e2e:docker`. Expected: all pass; the only changed existing screenshots are those of the settings pages, the wallet page and the checklist (new link), each named in the report.
- [ ] **Step 6: Build and commit.** `pnpm build`, then `feat(dashboard): screens and the checklist link to their lessons (#202)`

## After the last task

Run every gate once more, open the PR against `dev` with "Refs #202", and list the five lessons' texts in the PR description for the founder's one read.
