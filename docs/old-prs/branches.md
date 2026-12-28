# Old branches without an owner

By the steward, 2026-12-28, for sessions 5 and 13. Compared with `a76d408cc`, on a full copy of the history. **No branch was deleted or changed.** The steward only names candidates; deleting needs the founder's word ("Approve branch deletion: 0", 27 December).

**Counted again:** 762 branches: 363 in the history, 83 with nothing left to give, as session 5 counted. 316 have content of their own; without open pull requests, `gh-pages` and `archive/*`, 249. **147 of these had their last commit before 27 December** and are the list below. Session 5's 149 are these and, most likely, the two left out.

| Group | Branches | Candidate for deletion later |
|---|---|---|
| A. Merged as one commit, proven | 70 | yes |
| B. In `dev` in another form | 28 | yes; four keep a small piece first |
| C. Contained in a newer branch that is not decided yet | 18 | only after that branch is decided; one is no |
| D. Content that is nowhere else | 31 | no, except four |

**What the proof means.** A: the branch's last commit is exactly the last commit of a pull request that was merged, and its merge commit is in `a76d408cc`. The branch looks different only because it went in as one commit. B: the share of its added lines that were ever in `dev`, and a file or commit where the work is now. C: the share of its lines missing in `dev` that stand in the newer branch. Lines are compared as text: this doesn't prove that the behaviour is the same. Nothing was built or run.

## A. Merged as one commit (70, candidates: yes, nothing to keep)

| Family | Branch and its merged pull request |
|---|---|
| Page building, looks (session 2's area) | `content/packs-variety` #662 · `docs/page-model-rfc` #652 · `docs/render-service-note` #479 · `docs/site-theme-package` #507 · `docs/theme-storefront-font-parity` #648 · `feat/436-linked-cards` #664 · `feat/440-math` #714 · `feat/composer` #416 · `feat/conversation-first-editor` #654 · `feat/section-contract` #411 · `feat/site-typefaces` #669 · `feat/theme-looks` #414 · `feat/ui-binding` #699 · `feat/ui-binding-action` #704 · `feat/ui-catalog-foundation` #645 · `feat/ui-catalog-overlays` #676 · `feat/ui-catalogue-out` #706 · `feat/ui-change` #687 · `feat/ui-compositions` #711 · `feat/ui-definition` #679 · `feat/ui-layout` #709 · `feat/ui-layout-edit` #710 · `feat/ui-node-change` #683 · `feat/ui-proof` #722 · `feat/ui-scale` #689 · `feat/ui-scale-style` #695 · `feat/ui-views` #750 |
| Sales loop | `feat/415-revenue-s3` #472 · `feat/415-revenue-s4` #494 · `feat/415-revenue-s5` #516 · `feat/415-revenue-s6` #578 · `fix/415-revenue-leftovers-pr` #482 · `fix/566-pulse-bad-row` #583 |
| Dashboard, languages, help | `feat/177-menu-help` #675 · `feat/456-release-notes` #464 · `feat/457-guide-lessons` #465 · `feat/dashboard-english` #497 · `feat/dashboard-english-2` #506 · `feat/dashboard-english-3` #559 · `feat/dashboard-english-5` #571 · `feat/dashboard-english-6` #573 · `feat/dashboard-quality` #407 · `feat/language-layer-2c` #483 · `feat/language-layer-3` #484 · `feat/language-layer-4` #485 · `fix/176-dashboard-polish` #674 · `fix/docker-copy-release-notes` #475 |
| Kernel: jobs, proposals, documents, AI | `claude/ai-b-subscription` #766 · `docs/628-primitives-plan` #655 · `docs/628-stage2-proposal-plan` #686 · `docs/ai-lane-packages` #756 · `feat/382-engine-safety` #408 · `feat/656-jobs` #677 · `feat/685-proposals` #701 · `feat/700-inbox-one-tap` #760 · `feat/702-jobs-once` #721 · `feat/725-documents` #753 · `feat/stage7-doc-versions` #726 |
| Modules, providers, checks, rules | `ci/build-cad-feature` #455 · `claude/ci-draft-light` #843 · `docs/foreign-adapter-contracts` #724 · `docs/ger-lane-accepted` #492 · `docs/release-agent-rule` #468 · `feat/422-native-kit` #431 · `feat/438-redirects` #587 · `feat/app-mount-hardening` #480 · `feat/cad-app-mount` #406 · `feat/licenses-module` #419 · `feat/mellipayamak-provider` #505 · `worktree-agent-aef665aa411725929` #543 |

`worktree-agent-aef665aa411725929` is the ZarinPal provider; only its name is accidental.

## B. In `dev` in another form (28)

| Branch | What it was | In `dev`: proof | Keep | Area | Delete later |
|---|---|---|---|---|---|
| `feat/ui-compositions-edit`, `feat/ui-pieces`, `feat/ui-pieces-packs`, `feat/ui-motion`, `codex/ui-views-finalize` | steps of the page builder; #712 #713 #717 #727 were closed without a merge | at least 99.6% of the lines; last step #750 | nothing | looks and blocks | yes |
| `feat/ui-header-stay`, `feat/ui-header-stay-2` | a header that stays in view | other form: #979 | nothing | looks and blocks | yes |
| `feat/grid-span` | cards of unequal width | other form: `span`, `span_rows` in `site/node.rs` (`0fb28416`) | nothing | looks and blocks | yes |
| `feat/facts-line-on-j` | short facts in one row | other form: `e5f31f02` | a centred look with dots, 19 lines | looks and blocks | yes, after that |
| `fix/sales-desk-folds` | sales cards on a phone | other form: `47e23b6e` | another card layout and its test, 32 lines | nobody | yes, after that |
| `codex/stage7-final-review` | saved versions of pages | 99%; #753 | nothing | shared files, session 3 | yes |
| `claude/colleagues-on-dev` | colleagues and roles | 3 of its 4 commits are there; the fourth adds one line to a test | the line in `tests/roles.rs`, if that test still needs it | sign-in | yes, after that |
| `feat/439-seo-module` | search engine texts | 99%; `crates/modules/seo` | nothing | nobody | yes |
| `feat/content-l1-reads` | reading and feed of posts | 82%; `feed_posts` in `server/src/seo.rs`. That every later correction came in is **not proven** | compare `tests/rss_feed.rs` first | channels and content | yes, after that |
| `feat/dashboard-languages-setting`, `test/pt-join-v0.18.35` | languages a site offers; a trial for the Portuguese site | all lines but six; `0b464d4a` | nothing | nobody | yes |
| `feat/fleet-agent` | the host agent | 97%; #206 | nothing | release | yes |
| `feat/w1-sdk-kit` | the kit for modules | all but 4 lines; #165 | nothing | shared files, session 3 | yes |
| `docs/channels-module-spec`, `docs/shop-design`, `docs/theme-engine`, `docs/theme-storefront-package` | designs | 98 to 100%; `27779704`, #230, #407, #572 | nothing | documents | yes |
| `docs/working-agreement`, `docs/readme-current-state` | how we work; the front page of December 17 | the first 88%; the second was rewritten, its 27 lines are old | nothing | documents | yes |
| `ci/split-rust-tests` | tests in two parts | other form: `scripts/ci-legs.sh` | nothing | release | yes |
| `fix/h0-deploy-gate` | no release while visitor data is unsafe | other form: `deploy/deploy.sh` line 33 | nothing | release | yes |
| `fix/k1-shop-reads` | the shop's reads change nothing | other form: `kernel_invariants.rs` line 2493 | nothing | shop | yes |
| `fix/lead-scout-restricted-sources` | leave out sources that forbid reuse | other form: `tools/lead-scout/src/clinicdb.ts` line 45 | nothing | nobody | yes |

## C. Contained in a newer branch (18)

None of this is in `dev`. The newer branch decides; before that, delete nothing.

| Branch | What it was | Contained in | Area | Delete later |
|---|---|---|---|---|
| `claude/home-pack-on-dev` | reading a site's export back | 100% in `claude/old-prs-home` (28 December) | a site from its home | **no**: `NOW.md` asks to keep its tests until they are in `dev` |
| `claude/connector-on-dev` | the line that joins blocks | 99% in #950 | looks and blocks | after #950 |
| `feat/ui-motion-sequence`, `claude/motion-on-dev` | an opening that plays in order | 96% in #950 | looks and blocks | after #950 |
| `feat/ui-text-fill`, `feat/ui-palettes` | coloured letters, colour swatches | 97% and 91% in #1008 | looks and blocks | after #1008; the rest of `feat/ui-palettes` is not read |
| `claude/theme-mode-on-dev` | a site fixed to light or dark | 98% in `local/any-motion` (27 December); older form #876 | looks and blocks | after #876 |
| `feat/ui-footer-groups-fixes` | corrections of the grouped footer | 99% in `local/any-motion`; older form #986. **If #986 is taken alone, these corrections are missing** | looks and blocks | after #986 |
| `docs/ui-shapes-surface-footer-video` | one shape note | 86% in #912 | documents | after #912 |
| `claude/envelope-spine-next` | the shared envelope | 99% in #828 | shared files, session 3 | after #828 |
| `claude/relink-site-command-next`, `claude/relink-control-room-next` | sending the setup link again | 93% in #797, 100% in #801 | sign-in | after both |
| `feat/content-writer` | an agent that drafts posts | 99% in #1293 | channels and content | after #1293 |
| `claude/tender-tesla-k25k7k-notices` | signed notices to outside programs | 99% in #1296 | channels and content | after #1296 |
| `feat/telegram-adapter`, `feat/inbound-config`, `feat/personal-channels` | foreign channels | 100% in #893 | channels and content | after #893 |
| `feat/meta-adapters` | Instagram and WhatsApp | 100% in #1368 | channels and content | after #1368 |

## D. Nowhere else (31)

### Code (18)

| Branch | What it was | Keep: what exactly | Area | Delete later |
|---|---|---|---|---|
| `refactor/money-m4-open-currencies`, `refactor/608-write-queue` | the last step of money: a shop in euro. 99% the same missing lines; the write queue itself is in `dev` (#1388) | the opening of currencies and `euro_site_restart.rs`, `pack_currency.rs`; `dev` allows only rial. On session 5's waiting list | shop | first: no. Second: yes, after a comparison |
| `claude/public-files` | public files beyond pictures, part one (668 lines) | the storage part and its design | files | no |
| `claude/lead-follow-up-notes` | dated, signed notes on a request (165 lines) | all of it; `leads` in `dev` has no notes | nobody | no |
| `claude/demonstration-walkthrough` | one test that walks the first demonstration; holds the branch above | `tests/demonstration.rs`, 92 lines | nobody | no |
| `feat/site-work-log` | minutes worked per customer site (274 lines) | all of it: it gives the cost of care per site | nobody | no |
| `claude/look-from-site-name` | two demos of one trade look different by themselves (87 lines) | the choice by the site's name | looks and blocks | no |
| `claude/vector-drawings` | a check that an SVG is safe (200 lines, unfinished) | `storage/svg.rs`, for when owners upload drawings | files | no |
| `claude/tender-tesla-k25k7k-slice-a-backup` | the door for outside assistants, earlier form (133 lines) | the sentence on which rows a read returns, and the condition for switching on. Whether the later door covers it: **not proven** | channels and content | no |
| `claude/k1-repo-export` | export of a site to a repository, first attempt (595 lines) | `status`: did the site change since its export. The export itself is `karb home export` | a site from its home | no |
| `claude/cell-c1-genome-parked` | the same, second attempt (924 lines) | the engine's files, the theme package and the plans in the export | a site from its home | no |
| `claude/home-export-alt-813` | the same, third attempt (700 lines) | nothing in the code beyond the two above, by its titles (**not proven**); its document belongs to the founder's open #813 | a site from its home | no, while #813 is open |
| `pm/build-exp2b` | sample home pages for five trades | only older wording and pictures: session 13's list says all five pages have newer ones in `dev` (#917, closed) | shop, packs | no |
| `exp/dental-first-screen` | trial of the opening for the dentist's page | nothing: 92% is in the branch above | looks and blocks | yes, after the branch above |
| `exp/e1-boundary` | trial: record types made while running, 16 tried cases (798 lines) | the whole trial. The master reference names it, and #809 asks this question | shared files, session 3 | no |
| `measure/608-write-load` | measures waiting when many write at once (182 lines) | the test, for any later change to the write queue | shared files, session 3 | no |
| `feat/259-license-families` | 5,778 lines of data on licence families, #278 | the data; whether it is right was never confirmed | nobody | no |
| `claude/en-names-pictures` | eight pictures of the English dashboard, no code | the pictures: the text of #1356 shows them, and deleting the branch breaks them there | nobody | no |

### Documents (13)

| Branch | What it was | Keep: what exactly | Area | Delete later |
|---|---|---|---|---|
| `docs/opportunity-atlas-baseline` | market, prices, products and 1,000 article topics, #519 | all of it; `KNOWLEDGE_MAP.md` in `dev` points to this branch | documents | **no** |
| `docs/individuals-needs-matrix` | what private persons in Iran need, #586 | all of it, as unproven assumptions (the text says so) | documents | no |
| `docs/626-ai-infra-unknowns`, `docs/627-io-inventory`, `docs/628-coverage-audit` | three checks of the code against the plan, 20 December (#646 #647 #673) | the findings; the inventory of every way in and out is the most useful for #828. #626 and #627 are still open | documents | no |
| `docs/628-c0-plan` | plan for the first real run of an agent, #650 | the plan; whether it was carried out is **not proven** | documents | no |
| `claude/bold-albattani-vut6up` | one contract for all clients, #812 | stages 2 to 5, kept in #589 | documents | no |
| `claude/clever-mccarthy-x4ajum`, `docs/universal-home-design` | two of the six drafts of the Cell | #811 is taken into #816 by its closing comment; for the second that is **not proven** | documents | no, until the founder chooses the Cell |
| `docs/content-engine` | first design of the content engine, #362 | nothing: rewritten in #841 | documents | no, until #841 is decided |
| `docs/source-watch-spec` | watching sources for news, #55 | the design; its closing comment says parked | documents | no |
| `docs/revenue-circulation-plan-s4` | plan of a sales step | nothing: the step is built (#494) | documents | yes |
| `docs/now-page` | first form of the status page | nothing: `NOW.md` on branch `supervisor` replaced it | documents | yes |

## What to decide first

1. **Footer:** #986 is older than its corrections in `local/any-motion`. Whoever takes #986 should take those too.
2. **Four small features nobody owns:** notes on a request, the demonstration test, minutes per customer site, a look by the site's name. None is a fault, so they wait behind the debt; they need an owner or a line in an issue.
3. **Three attempts at one export** (`k1-repo-export`, `cell-c1-genome-parked`, `home-export-alt-813`): the owner of "a site from its home" can write down what is missing in `karb home export`, and then all three can go once #813 is decided.
