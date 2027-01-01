# Old open issues and pull requests (created before 20 December 2026)

**۳۱ دسامبر: هر بیست موردِ «Close» به حکمِ بنیان‌گذار بسته شد (FD-136).**  
۱۶۱ موردِ باز: ۱۶۰ issue و یک pull request.  
پیشنهادِ بستن: ۲۰. «هنوز مفید»: ۱۴۱. هنگامِ ساختنِ فهرست هیچ‌چیز بسته، برچسب‌خورده یا کامنت‌خورده نشد.  
بیش از همه نگاهِ شما را می‌خواهد: [#561](https://github.com/mbaneshi/karbaft/pull/561) (PR ادغام‌نشده: ادغام، از نو یا رد) و [#265](https://github.com/mbaneshi/karbaft/issues/265) (تصمیمِ دموها و خانواده‌ها).  
بعد: [#175](https://github.com/mbaneshi/karbaft/issues/175)، [#319](https://github.com/mbaneshi/karbaft/issues/319)، [#429](https://github.com/mbaneshi/karbaft/issues/429) (کارهای پیش از فروش و راه‌اندازی، با تاریخِ گذشته) و [#545](https://github.com/mbaneshi/karbaft/issues/545)، [#570](https://github.com/mbaneshi/karbaft/issues/570) (مسیرِ مشتری‌های اول، منتظرِ «بله»).  
سپس: [#178](https://github.com/mbaneshi/karbaft/issues/178)، [#359](https://github.com/mbaneshi/karbaft/issues/359)، [#421](https://github.com/mbaneshi/karbaft/issues/421) (هدفِ بزرگ، انتخابِ صدا و عکس، انتقالِ سایت‌های خودمان).

How this was made: each item's text and comments were read and checked against `dev` `c014ad5f6` by searching code and docs; nothing was built or run, and live servers were not looked at. "Not found" means not found by search. #813 and #883 are newer than the cut and stay open. A close holds only while the issue it lives on in stays open.

## Close (20)

- [#3](https://github.com/mbaneshi/karbaft/issues/3) First version of the website system: pages, posts, SEO, admin: close, because consolidated: scope is built (crates/core, crates/modules/seo, deploy/karb-ctl); the unmet live test on one own site lives on in #550.
- [#189](https://github.com/mbaneshi/karbaft/issues/189) Umbrella: customer websites as a product: close, because consolidated: its remaining parts live on in #190, #193, #194, #195 and #196; the direction is recorded as FD-40 in docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md.
- [#202](https://github.com/mbaneshi/karbaft/issues/202) Owner onboarding, in-product help and an academy: close, because consolidated: checklist and help are built (crates/server/src/api/onboarding.rs, #675); the academy lives on in #458 and portal progress in #198.
- [#235](https://github.com/mbaneshi/karbaft/issues/235) Let assistant roles write inside the business without false blocking: close, because completed: internal_writes in crates/engine/src/config.rs, tests in crates/engine/tests/config.rs, recorded in docs/adr/0051-runs-with-an-owner.md (#628).
- [#257](https://github.com/mbaneshi/karbaft/issues/257) Umbrella: a demo for every licensed business type: close, because consolidated: the open work lives on in #259, #260, #261, #262, #263, #264 and #265.
- [#283](https://github.com/mbaneshi/karbaft/issues/283) Research prompt: business classification standards: close, because consolidated: the survey, backbone choice and crosswalk live on in #280.
- [#284](https://github.com/mbaneshi/karbaft/issues/284) Research prompt: profiles of the first five business families: close, because consolidated: the business profiles for the first five families live on in #280.
- [#285](https://github.com/mbaneshi/karbaft/issues/285) Research prompt: how global platforms structure modules and packs: close, because consolidated: the architecture comparison of leading platforms lives on in #281.
- [#286](https://github.com/mbaneshi/karbaft/issues/286) Research prompt: Iranian market for small-business software: close, because consolidated: the Iranian market entries and price notes of the radar live on in #281.
- [#288](https://github.com/mbaneshi/karbaft/issues/288) Research prompt: AI-generated interfaces compared with our catalogue: close, because deferred: research not run, no comments; the full prompt lives on in docs/research/chatgpt-prompts.md (prompt 1).
- [#289](https://github.com/mbaneshi/karbaft/issues/289) Research prompt: a Persian and right-to-left design language: close, because deferred: research not run, no comments; the full prompt lives on in docs/research/chatgpt-prompts.md (prompt 2).
- [#290](https://github.com/mbaneshi/karbaft/issues/290) Research prompt: modern experience patterns for the owner dashboard: close, because deferred: research not run, no comments; the full prompt lives on in docs/research/chatgpt-prompts.md (prompt 3).
- [#291](https://github.com/mbaneshi/karbaft/issues/291) Research prompt: split the five-year design list into issues: close, because deferred: the prompt lives on in docs/research/chatgpt-prompts.md (prompt 4) and the list in docs/ui-five-year-features.md.
- [#292](https://github.com/mbaneshi/karbaft/issues/292) Research prompt: fill gaps in the design award research: close, because deferred: research not run, no comments; the full prompt lives on in docs/research/chatgpt-prompts.md (prompt 5).
- [#337](https://github.com/mbaneshi/karbaft/issues/337) Parked idea: phone app for messaging and notification capture: close, because deferred: not built; lives on in docs/superpowers/specs/2026-12-17-android-owner-app-design.md, listed in PARKING.md; PARKING.md would then point at a closed issue.
- [#361](https://github.com/mbaneshi/karbaft/issues/361) Umbrella for the content engine: plan, write, publish, measure: close, because consolidated: design direction is FD-49 and every slice has its own open issue; lives on in #387, #388, #389, #390, #391.
- [#422](https://github.com/mbaneshi/karbaft/issues/422) Repeatable way to rebuild a copied site as editable pages: close, because completed: docs/guides/native-rebuild.md and scripts/site-parity.cjs; the pilot site's preview swap and parity report live on in #425.
- [#447](https://github.com/mbaneshi/karbaft/issues/447) Large file sharing as its own module: close, because deferred: not built; lives on in docs/superpowers/specs/2026-12-17-transfer-module-design.md (design, slices, cost spike, open founder questions in section 8).
- [#459](https://github.com/mbaneshi/karbaft/issues/459) Design for letting outside AI agents use a site: close, because completed: docs/superpowers/specs/2026-12-22-mcp-door-design.md answers both questions and proposes slices; slices 1 and 3 are in crates/modules/mcp.
- [#547](https://github.com/mbaneshi/karbaft/issues/547) Translate list items and a dashboard translation screen: close, because completed: crates/core/src/site/translatable.rs and web/dashboard/src/routes/translations (ADR 0028 slice 2b).

## Still useful (141)

### accounts and keys (5)

- [#117](https://github.com/mbaneshi/karbaft/issues/117) Connect signed-in members to file storage and paid plans: still useful, because sign-in and erasure are wired (crates/server/src/end_users.rs), but member storage quota is fixed, not taken from the bought plan; purchase-field cleanup and plans link not found.
- [#193](https://github.com/mbaneshi/karbaft/issues/193) One account across brands, sign in to own site admin: still useful, because single sign-on and visible operator sessions are not built.
- [#199](https://github.com/mbaneshi/karbaft/issues/199) Connections page: our services by default, or your own keys: still useful, because there is no Connections page yet (docs/PRIMITIVES.md, row 18).
- [#263](https://github.com/mbaneshi/karbaft/issues/263) Let visitors explore a demo's admin without signing up: still useful, because it is not built and the read-only or sandbox choice is open (#265).
- [#448](https://github.com/mbaneshi/karbaft/issues/448) Sign-in page for a site's members, in its own look: still useful, because the sign-in and account pages are built (crates/server/src/end_users.rs); unclear whether 'member area' meant more.

### assistant and engine (16)

- [#13](https://github.com/mbaneshi/karbaft/issues/13) Leftover small fixes from the early assistant reviews: still useful, because some items are built (web/dashboard/src/lib/ChangesetCard.svelte shows removed and moved blocks), but others in the checklist are not and have no other home.
- [#179](https://github.com/mbaneshi/karbaft/issues/179) Assistant proposes changes to any record, not only pages: still useful, because only some record types are offered (docs/adr/0037-proposals-and-the-inbox.md, point 13); CRM, posts and grouped all-or-nothing changes are not.
- [#181](https://github.com/mbaneshi/karbaft/issues/181) Hide personal data from AI behind placeholders, restore on approval: still useful, because the core is built (crates/core/src/capability/redact.rs, test in crates/engine/tests/agent_turn.rs); a small piece of hardening work remains with no other home.
- [#183](https://github.com/mbaneshi/karbaft/issues/183) Show who, which model and why behind each AI change: still useful, because model calls and cost are recorded (ai_invocation table), but prompt version, sources, a per-record 'why did this change' and undo are not.
- [#238](https://github.com/mbaneshi/karbaft/issues/238) Small follow-ups from the approval reviews: still useful, because its checklist is not all done (for example no newer-database warning in crates/engine/src/schema.rs) and has no other home.
- [#297](https://github.com/mbaneshi/karbaft/issues/297) Voice, pictures and files in the assistant chat: still useful, because pictures and documents can be attached (Conversation.svelte, merge #1016), but voice notes were not found.
- [#326](https://github.com/mbaneshi/karbaft/issues/326) Business goals and a background assistant that proposes work: still useful, because no goals record or goal-driven run was found; docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md still points here.
- [#333](https://github.com/mbaneshi/karbaft/issues/333) Assistant interviews the business to build profile and site: still useful, because no interview flow or question sets were found.
- [#334](https://github.com/mbaneshi/karbaft/issues/334) Read invoices and payment receipts from the phone camera: still useful, because not built, and the commerce spec covers supplier photos but not payment receipts.
- [#359](https://github.com/mbaneshi/karbaft/issues/359) AI reads voice, photos, PDFs and searches by meaning: still useful, because no transcribe, OCR or embedding capability is in dev (only text documents in chat, crates/docs); the online-versus-local choice for voice and photos is still open.
- [#387](https://github.com/mbaneshi/karbaft/issues/387) AI can read business data safely; posts gain sharing basics: still useful, because RSS, link cards and article data exist (crates/modules/seo), but the analytics summary, service reads and post cover, tags and category were not found.
- [#389](https://github.com/mbaneshi/karbaft/issues/389) AI drafts posts from real business data, with quality tests: still useful, because only the Persian case set exists (evals/); no content writer or prompt packs.
- [#392](https://github.com/mbaneshi/karbaft/issues/392) Industry packs suggest default goals and measures: still useful, because crates/server/src/pack.rs has no goals or metrics fields.
- [#393](https://github.com/mbaneshi/karbaft/issues/393) First trial: agent helps reduce missed appointments: still useful, because no goal-driven agent or trial exists; the autonomy plan package only names it as a first user.
- [#539](https://github.com/mbaneshi/karbaft/issues/539) Architecture of agents, workflows and autonomy (planning): still useful, because the first version is only on the closed PR #519 branch (docs/KNOWLEDGE_MAP.md).
- [#575](https://github.com/mbaneshi/karbaft/issues/575) Parked: envelope code for incoming files and messages: still useful, because no code exists; design and plans are in docs/superpowers, but the founder's three open choices are only here.

### booking (3)

- [#383](https://github.com/mbaneshi/karbaft/issues/383) Ready demo for counselling and consulting businesses: still useful, because packs/ has no counselling pack.
- [#384](https://github.com/mbaneshi/karbaft/issues/384) Ready demo for tutoring and classes: still useful, because packs/ has no tutoring pack.
- [#385](https://github.com/mbaneshi/karbaft/issues/385) Booking wording fits halls, stations or rooms, not only doctors: still useful, because the provider label and question are built (crates/modules/appointments/src/switches.rs, restaurant pack), but the word for booking itself is not settable through to the confirmation pages.

### channels and messages (10)

- [#172](https://github.com/mbaneshi/karbaft/issues/172) Bale assistant: stray symbols and inaccurate self-description: still useful, because the symbols are fixed (crates/hub/src/plain.rs), but the self-description is not built from the real tool list and has no test.
- [#180](https://github.com/mbaneshi/karbaft/issues/180) Send photos, files and voice notes to the Bale assistant: still useful, because the hub does not take media yet; #575 and #297 cover parts but not document intake or business-card registration.
- [#182](https://github.com/mbaneshi/karbaft/issues/182) Short Bale summary and approval link for every proposal: still useful, because page changes get a link (crates/hub/src/handler.rs) and approval stays in the dashboard (FD-56), but record proposals get no link and there is no page picture.
- [#324](https://github.com/mbaneshi/karbaft/issues/324) One inbox for two-way customer messages on all channels: still useful, because crates/modules/channels holds text and Bale threads but is not in the default build; other channels are not built.
- [#341](https://github.com/mbaneshi/karbaft/issues/341) Connect a business's Google account for invites and calendar: still useful, because not built and no doc found that holds these requirements.
- [#343](https://github.com/mbaneshi/karbaft/issues/343) Log of every text message and per-customer counting: still useful, because delivery status is now kept per message (crates/core/src/outbox.rs), but no log page or monthly count was found.
- [#356](https://github.com/mbaneshi/karbaft/issues/356) More reliable text delivery and alerts by other channels: still useful, because shorter first cooldown and a retry exist (crates/providers/smsgate), but two paths and regular health checks were not found.
- [#388](https://github.com/mbaneshi/karbaft/issues/388) Publish one post to site and Bale channel on approval: still useful, because hand publishing and a week plan are built (crates/modules/content), but timed sending, withdrawal and picture posts were not found.
- [#391](https://github.com/mbaneshi/karbaft/issues/391) Design for publishing to foreign social networks: still useful, because the accepted foreign-channel documents cover messaging; no approved design for publishing posts was found.
- [#499](https://github.com/mbaneshi/karbaft/issues/499) Cancel a queued message before it is sent: still useful, because no cancel was found in crates/core/src/outbox.rs.

### content and seo (15)

- [#203](https://github.com/mbaneshi/karbaft/issues/203) Showcase customer sites, case studies and a footer credit: still useful, because only the hideable footer credit exists (themes/default/blocks/footer.html); showcase and case studies are not built.
- [#264](https://github.com/mbaneshi/karbaft/issues/264) Find-your-licence search leading to a demo and trial: still useful, because crates/modules/licenses has Persian search, but sites/karbaft.ir/pack.json has no licence search to demo to trial path.
- [#271](https://github.com/mbaneshi/karbaft/issues/271) A starter sheet, page and link for every licence type: still useful, because no family sheets or per-licence start pages found; crates/modules/licenses lists licences and derives its own families.
- [#390](https://github.com/mbaneshi/karbaft/issues/390) Content runs started by goals, results measured per post: still useful, because no goal-started content runs or per-post results view exist.
- [#423](https://github.com/mbaneshi/karbaft/issues/423) Rebuild the knowledge site natively with a comparison report: still useful, because the importer exists (scripts/course_site_to_pack.py, laptop trial), but the atlas, look and reviewed preview are not done.
- [#426](https://github.com/mbaneshi/karbaft/issues/426) Licences catalogue site rebuilt as a module, in stages: still useful, because the module, search, sectors and guided flow exist (crates/modules/licenses, journeys) and memory was measured, but no article import was found and preview checks are unconfirmed.
- [#438](https://github.com/mbaneshi/karbaft/issues/438) Old page addresses redirect to new ones, with bulk import: still useful, because redirects are built (crates/modules/redirects, PR #587), but no bulk import command or address-list check was found.
- [#439](https://github.com/mbaneshi/karbaft/issues/439) Search titles, descriptions and structured data per page: still useful, because it is nearly all built (crates/modules/seo), but the FAQ structured data it asks for is not; small remainder.
- [#440](https://github.com/mbaneshi/karbaft/issues/440) Richer text: callouts, contents, footnotes, maths, code: still useful, because nearly all is built (crates/markdown), but code colouring was not found; small remainder.
- [#441](https://github.com/mbaneshi/karbaft/issues/441) Post series with chapters and previous/next links: still useful, because no series feature exists; the importer only carries over a source site's pager links.
- [#442](https://github.com/mbaneshi/karbaft/issues/442) Licence, source and translator fields on each page: still useful, because no such structured fields were found.
- [#443](https://github.com/mbaneshi/karbaft/issues/443) Knowledge library module with relations and filtered search: still useful, because only the draft design exists (docs/superpowers/specs/2026-12-17-knowledge-library-design.md), with no module.
- [#444](https://github.com/mbaneshi/karbaft/issues/444) Re-runnable import of markdown or JSON content: still useful, because scripts/course_site_to_pack.py imports a live static site, not a markdown or JSON folder with updates on re-run.
- [#449](https://github.com/mbaneshi/karbaft/issues/449) Better blog list: summaries, tags, signer, editable heading, hiding: still useful, because only date and summary are in (crates/server/src/posts_source.rs); tags, signer, editable heading, hide-from-list and coverage check not found.
- [#546](https://github.com/mbaneshi/karbaft/issues/546) Small leftover fixes in the two-language feature: still useful, because the no-language delete case is gone (crates/core/src/translation.rs), but the other minors are not all shown fixed or dropped.

### crm and sales (9)

- [#194](https://github.com/mbaneshi/karbaft/issues/194) Make a demo site for a prospect and send the link: still useful, because demo requests and tracked demo links exist (crates/modules/crm, crates/modules/fleet), but expiry and sending by both SMS and Bale as one record were not found.
- [#331](https://github.com/mbaneshi/karbaft/issues/331) Import contacts from phone, Google, spreadsheets and messengers: still useful, because no contact-file upload, column mapping or phone contact picker was found; only fixed-format import.
- [#338](https://github.com/mbaneshi/karbaft/issues/338) Parked idea: browser extension that captures leads: still useful, because the Android app spec only mentions it by number and no doc holds the extension's requirements.
- [#377](https://github.com/mbaneshi/karbaft/issues/377) Sales pipeline, numbers board and demo-from-lead in own dashboard: still useful, because most is built (web/dashboard/src/routes/sales, sales/numbers, crm demo link); the AI helper that drafts personal messages is not, and #415 S8 only partly describes it.
- [#415](https://github.com/mbaneshi/karbaft/issues/415) One sales loop from finding a prospect to referral: still useful, because slices up to close and referral are largely built (crates/modules/crm), but content in the pipeline, AI wording and the added outcome-report criteria are not.
- [#498](https://github.com/mbaneshi/karbaft/issues/498) Data-care work for outreach drafts and leads: still useful, because part of it is not built yet (crates/modules/crm) and it has no other home.
- [#545](https://github.com/mbaneshi/karbaft/issues/545) Single roadmap for the first dental customers and delivery: still useful, because FD-58 makes it the coordination point, and the first-customer steps in it are not done; its status lines are dated.
- [#548](https://github.com/mbaneshi/karbaft/issues/548) Accept foreign phone numbers on the contact form: still useful, because the form and redactor are built (ADR 0028 slice 2c), but the 'no SMS' mark on such a lead was not found.
- [#567](https://github.com/mbaneshi/karbaft/issues/567) Handoff of the sales loop and three founder decisions: still useful, because the close and referral step now exists (crates/modules/crm/src/referral.rs), but the three founder decisions are not recorded as made.

### dashboard (4)

- [#147](https://github.com/mbaneshi/karbaft/issues/147) Count likely bot visits separately in visitor statistics: still useful, because known bots are still only dropped (crates/server/src/analytics.rs); no separate count or dashboard toggle.
- [#198](https://github.com/mbaneshi/karbaft/issues/198) Customer's own account area on karbaft.ir: still useful, because the portal is not built.
- [#342](https://github.com/mbaneshi/karbaft/issues/342) Owner phone app released in Iranian app stores: still useful, because not built; the Android app spec covers much of it but leaves the iOS route to this issue.
- [#404](https://github.com/mbaneshi/karbaft/issues/404) Upgrade the dashboard to the next SvelteKit major version: still useful, because web/dashboard/package.json is still on SvelteKit 2.

### data and storage (4)

- [#293](https://github.com/mbaneshi/karbaft/issues/293) Stronger file and media handling for every site: still useful, because docs/superpowers/specs/2026-12-17-file-module-design.md is a draft and does not clearly hold the cost and speed view or charts.
- [#323](https://github.com/mbaneshi/karbaft/issues/323) Import existing data and export everything a business owns: still useful, because karb home export covers the site definition without personal data; a full export and import wizards were not found.
- [#451](https://github.com/mbaneshi/karbaft/issues/451) Safe SVG image uploads: still useful, because it is not built: crates/core/src/storage/content.rs and crates/core/tests/storage.rs do not accept SVG as a safe image.
- [#565](https://github.com/mbaneshi/karbaft/issues/565) Move provider settings out of the kernel: still useful, because crates/core/src/config.rs still names providers; the line budget now only prints, so its urgency may have changed.

### fleet and studio (11)

- [#190](https://github.com/mbaneshi/karbaft/issues/190) Control room list of customer sites with live status: still useful, because the list and status are built (crates/server/src/fleet, merged in #206), but plan, wallet and go-live fields are missing and live use is unverified.
- [#195](https://github.com/mbaneshi/karbaft/issues/195) Brand landing pages where visitors create their own site: still useful, because only the first landing step is built (#231); visitor self-serve sign-up and trial are not.
- [#201](https://github.com/mbaneshi/karbaft/issues/201) Create a site from a specification: trade, modules, tier: still useful, because site requests with pack and look are built (crates/modules/fleet/src/request.rs), but choosing modules and tier limits is not.
- [#260](https://github.com/mbaneshi/karbaft/issues/260) One ready-made site pack per business family: still useful, because several trade packs and pack variables exist (packs/, crates/server/src/pack.rs), but not generated from an approved family list.
- [#261](https://github.com/mbaneshi/karbaft/issues/261) Realistic made-up Persian data for demo sites: still useful, because packs carry safe sample rows (crates/server/src/pack_demo.rs), but not the months of history, visits and appointments asked for.
- [#262](https://github.com/mbaneshi/karbaft/issues/262) One live demo per business family, reset every night: still useful, because the public demo door and health check exist (crates/server/src/fleet/demos.rs), but nightly reset and memory figures do not.
- [#340](https://github.com/mbaneshi/karbaft/issues/340) Public demos and a see-it-working section on the home page: still useful, because sites/karbaft.ir/pack.json links four demos of the seven asked; whether they are live was not checked.
- [#353](https://github.com/mbaneshi/karbaft/issues/353) Push-based site provisioning with live progress: still useful, because approval wakes the sender at once, but live pushed progress and the timing measurement are not done.
- [#355](https://github.com/mbaneshi/karbaft/issues/355) Resend the owner setup link when the text failed: still useful, because timeouts and the agent's relink action are built (crates/agent/src/verbs.rs), but the reissue step and resend button are not.
- [#363](https://github.com/mbaneshi/karbaft/issues/363) Easier demo request form with choices and checks: still useful, because the form is mostly built (web/dashboard/src/routes/fleet/requests/form.ts), but the pack list is fixed in code: hosts do not report installed packs or free places.
- [#378](https://github.com/mbaneshi/karbaft/issues/378) Live health, charts, logs and alerts for every server: still useful, because only the operator home and per-site care numbers exist; no host charts, log viewer or host alerts found in dev.

### founder decisions (23)

- [#175](https://github.com/mbaneshi/karbaft/issues/175) Founder's checklist before selling: legal texts, payments, SMS: still useful, because these are founder steps; several were decided or became obsolete since it was written, so it needs a refresh.
- [#178](https://github.com/mbaneshi/karbaft/issues/178) Big goal: run a business by conversation, with approval: still useful, because it also holds the founder's deferred need from the rejected #171 draft, which has no other home.
- [#184](https://github.com/mbaneshi/karbaft/issues/184) Long-range roadmap by customer type, place and market: still useful, because no such roadmap or public 'what's coming' page exists; docs/roadmap covers only business types.
- [#234](https://github.com/mbaneshi/karbaft/issues/234) Hardening decision for the assistant engine: still useful, because the decision is still recorded as open (docs/adr/0025-engine-approvals-approver-executes.md).
- [#259](https://github.com/mbaneshi/karbaft/issues/259) Group every business licence into a few business families: still useful, because the licence list exists (data/licenses) but no family mapping or approved spec is in the repo.
- [#265](https://github.com/mbaneshi/karbaft/issues/265) Founder decisions on families, demos and explore mode: still useful, because no recorded answer found for the family list, explore model or demo memory; demo links in sites/karbaft.ir/pack.json suggest part is settled.
- [#319](https://github.com/mbaneshi/karbaft/issues/319) Turn on text messages, visitor sign-in and payments on karbaft.ir: still useful, because it waits on founder provider steps and live state cannot be checked from the code; its activation window date has passed.
- [#320](https://github.com/mbaneshi/karbaft/issues/320) Get karbaft.ir ready for the payment gateway review: still useful, because terms, refund, privacy and contact pages are in sites/karbaft.ir/pack.json, but publishing and the founder blanks are unconfirmed.
- [#330](https://github.com/mbaneshi/karbaft/issues/330) Decide when to connect to national e-invoicing: still useful, because no decision or adapter was found and it blocks many licence types.
- [#380](https://github.com/mbaneshi/karbaft/issues/380) Parked product: personal AI assistant for individuals: still useful, because nothing is built, it is on hold, and its full requirements and open brand and voice decisions have no home in dev docs or PARKING.md.
- [#381](https://github.com/mbaneshi/karbaft/issues/381) Parked long-term vision: a personal digital operating system: still useful, because it is on hold and no page in dev docs or PARKING.md holds the vision.
- [#421](https://github.com/mbaneshi/karbaft/issues/421) Move all own sites onto Karbaft, in order: still useful, because cut-over and several child ports are unfinished.
- [#424](https://github.com/mbaneshi/karbaft/issues/424) Rebuild one own brand site natively: still useful, because it is parked on the founder's word and nothing is built; the hosting decision is open.
- [#427](https://github.com/mbaneshi/karbaft/issues/427) Decide site versus product for one own brand, then port: still useful, because the founder's decision is not recorded.
- [#428](https://github.com/mbaneshi/karbaft/issues/428) Decide site versus product for the file-transfer site: still useful, because the founder's decision is not recorded.
- [#446](https://github.com/mbaneshi/karbaft/issues/446) Paid tool runs for a site's members, charged per use: still useful, because it is not built; docs/superpowers/specs/2026-12-17-native-coverage-design.md (NC-30, question 1) holds all but the prompt pack; could be deferred once that has a home.
- [#520](https://github.com/mbaneshi/karbaft/issues/520) Tracking the planning program: content, tiers, modules, agents: still useful, because most workstreams are unticked and their documents sit only on the closed PR #519 branch (docs/KNOWLEDGE_MAP.md).
- [#521](https://github.com/mbaneshi/karbaft/issues/521) Product tiers and commercial pages plan: still useful, because tier pages, taxonomy and entitlement table are not on dev; only the tier ids are recorded (FD-53).
- [#524](https://github.com/mbaneshi/karbaft/issues/524) Pricing standard and its research assignments: still useful, because pricing is deferred and this issue is the only home of the research assignments folded into it from #526-#532 and #170.
- [#525](https://github.com/mbaneshi/karbaft/issues/525) Database of competitor prices: still useful, because the first pass exists only on the closed PR #519 branch, and gaps for a second pass remain.
- [#540](https://github.com/mbaneshi/karbaft/issues/540) Karbaft delivering solutions by itself (the solution factory): still useful, because FD-55 approved it in principle, but the proposal document is only on the closed PR #519 branch and nothing names another home.
- [#570](https://github.com/mbaneshi/karbaft/issues/570) Parked clinic sales push waiting on three founder yeses: still useful, because no decision on the three items was found and no other open home holds them.
- [#574](https://github.com/mbaneshi/karbaft/issues/574) English text and preview for one ported site: still useful, because docs/guides/native-rebuild.md still lists its English text as to build; needs the founder's choice.

### money and wallet (3)

- [#197](https://github.com/mbaneshi/karbaft/issues/197) How customers pay: plans, trial, wallet, invoices: still useful, because wallet and plans exist (crates/core/src/wallet.rs, plans.rs), but trial, low-balance reminders, suspension and e-invoices do not.
- [#200](https://github.com/mbaneshi/karbaft/issues/200) Each plan decides which features and limits a site gets: still useful, because the module gate is built (crates/core/src/entitlement.rs), but plan quotas and sending them from the control room are not.
- [#394](https://github.com/mbaneshi/karbaft/issues/394) Research: charging per result on top of the wallet: still useful, because it is unanswered research; other documents only say it is out of their scope.

### operations and release (16)

- [#27](https://github.com/mbaneshi/karbaft/issues/27) Move public sites to their intended servers: still useful, because nothing in the repo shows the move happened (not checkable from code); only the target roles are recorded (docs/adr/0018-own-infra-cost.md).
- [#93](https://github.com/mbaneshi/karbaft/issues/93) Exit drills proving the system is safe for first customers: still useful, because the exit passed (FD-39), but two small follow-ups are still marked open on this issue (docs/architecture/ARCHITECTURE_BASELINE.md, H0 status).
- [#173](https://github.com/mbaneshi/karbaft/issues/173) Server housekeeping that waits for the founder's approval: still useful, because it needs the founder's approval, and the repo cannot show whether it was done.
- [#187](https://github.com/mbaneshi/karbaft/issues/187) Operations follow-up for one site: still useful, because it is operations work outside the repo, with no other home and no evidence it was done.
- [#196](https://github.com/mbaneshi/karbaft/issues/196) Certificates at scale and customers' own domains: still useful, because own domains are built (crates/server/src/fleet/domain.rs, karb-ctl set-host), but the per-brand wildcard certificate is not.
- [#317](https://github.com/mbaneshi/karbaft/issues/317) Production setup of the host agent as a few scripts: still useful, because #335 covers replacing the scripts, but the checks asked here have no named home and were not seen done.
- [#325](https://github.com/mbaneshi/karbaft/issues/325) A cached program per feature set for quick provisioning: still useful, because unclear: one default build with per-site module switches seems to have overtaken it, but no decision saying so was found.
- [#335](https://github.com/mbaneshi/karbaft/issues/335) Host operations from the dashboard, rewritten in Rust: still useful, because crates/agent has no upgrade, backup or log action and the host scripts are still shell.
- [#425](https://github.com/mbaneshi/karbaft/issues/425) Upgrade and natively rebuild three dental sites: still useful, because it is server and content work the code cannot show as done; it also holds the linked-cards follow-up.
- [#429](https://github.com/mbaneshi/karbaft/issues/429) Switch real domains site by site, with rollback: still useful, because docs/runbooks has no cut-over runbook; a date written in the issue has passed and may need a decision.
- [#430](https://github.com/mbaneshi/karbaft/issues/430) Port the remaining customer sites: still useful, because it is last in the port order and nothing in dev shows it done.
- [#458](https://github.com/mbaneshi/karbaft/issues/458) Academy, product docs, feature page and tidier release flow: still useful, because release notes exist (docs/releases) but no academy or feature-set page was found; no spec for the whole package.
- [#474](https://github.com/mbaneshi/karbaft/issues/474) Plan for the foreign lane and its first client: still useful, because the RFC is approved and recorded (docs/adr/0029-foreign-lane.md), but a later question to the founder has no answer and no other home.
- [#561](https://github.com/mbaneshi/karbaft/pull/561) Unmerged PR: guardrails for agent sessions and frontend-only checks: still useful, because none of it is on dev and no replacement was found; the founder should say merge, redo or reject.
- [#576](https://github.com/mbaneshi/karbaft/issues/576) Parked: swap two previews to their native versions: still useful, because the runbook is in docs/superpowers/plans, but the founder's per-site yes and current preview state are unclear.
- [#577](https://github.com/mbaneshi/karbaft/issues/577) Parked: apply the new licence import to a preview: still useful, because the code is on dev (PR #536 too), but no record shows the import was applied to the preview.

### pages and design (8)

- [#169](https://github.com/mbaneshi/karbaft/issues/169) Study competitors' screens, wording and components: still useful, because the planned teardown is not in the repo; a later benchmark under docs/research covers only part, and the founder's go was still open.
- [#434](https://github.com/mbaneshi/karbaft/issues/434) Video block that loads only when tapped: still useful, because themes/default/blocks has no video block; docs/superpowers/specs/2026-12-23-ui-shape-video-and-film.md is only the design.
- [#435](https://github.com/mbaneshi/karbaft/issues/435) Gallery zoom, rotating set and before/after slider: still useful, because a slider variant exists for rails, but gallery.html has no zoom or rotation and before_after.html no drag divider.
- [#445](https://github.com/mbaneshi/karbaft/issues/445) Interactive blocks like maps within page weight limits: still useful, because only a draft design exists (docs/superpowers/specs/2026-12-17-island-blocks-design.md); whether it is still wanted is an open founder question.
- [#450](https://github.com/mbaneshi/karbaft/issues/450) Multi-step form with choices and a photo upload: still useful, because only the owner's own questions are built (crates/core/line-budget/450-form-questions.txt); steps and upload are a draft spec, never explicitly deferred.
- [#515](https://github.com/mbaneshi/karbaft/issues/515) Exact-match theme for the foreign client, shop without prices: still useful, because price 0 now shows 'call us' (crates/modules/shop), but the theme pages are not in the repo and their state is unknown; where the package lives is undecided.
- [#550](https://github.com/mbaneshi/karbaft/issues/550) Move one own content site onto Karbaft with a comparison report: still useful, because no pack, preview report or redirect test for it was found.
- [#551](https://github.com/mbaneshi/karbaft/issues/551) Move the founder's own site onto Karbaft: still useful, because language support for it is built, but no parity report or cut-over record was found.

### shop (2)

- [#329](https://github.com/mbaneshi/karbaft/issues/329) Invoices, stock movements and simple bookkeeping for the shop: still useful, because crates/modules/shop has no invoices or stock ledger; the commerce spec holds the design but founder approval is not recorded.
- [#386](https://github.com/mbaneshi/karbaft/issues/386) Shop request form can read as food order or quote: still useful, because the request wording is fixed in crates/modules/shop/src/pages.rs with no per-site setting.

### tests and CI (3)

- [#249](https://github.com/mbaneshi/karbaft/issues/249) Make automated checks and releases much faster: still useful, because jobs now run in parallel and docs skip them (.github/workflows/ci.yml), but docs/operations/2026-12-28-time-from-change-to-release.md still measured hours.
- [#504](https://github.com/mbaneshi/karbaft/issues/504) Add three checking tools to CI: still useful, because .github/workflows has no zizmor, cargo-deny or nextest and there is no deny.toml.
- [#514](https://github.com/mbaneshi/karbaft/issues/514) Tool comparing a live site and our copy, page by page: still useful, because tools/pixel-check does screenshots and masks, but no sitemap input, one-side pages, facts check, HTML report or tests were found.

### other (9)

- [#280](https://github.com/mbaneshi/karbaft/issues/280) Map of how each type of business works: still useful, because no classification survey or business profiles found in docs or data; it also holds the needs of the research prompts under it.
- [#281](https://github.com/mbaneshi/karbaft/issues/281) Survey of other products that model businesses and modules: still useful, because no prior-art radar found under docs/research; other research prompts point back to it.
- [#287](https://github.com/mbaneshi/karbaft/issues/287) Research prompt: critical review of the licence families: still useful, because the outside review is not recorded and #259 asks only for founder approval; unclear whether the draft families are still the plan.
- [#316](https://github.com/mbaneshi/karbaft/issues/316) Tracking research on gaps against the WordPress ecosystem: still useful, because it is the only home of the eighteen deferred research areas; none was found in docs.
- [#327](https://github.com/mbaneshi/karbaft/issues/327) Live updates, notes, video calls and content generation: still useful, because no notes, video call or live update channel was found, and no other home holds all four.
- [#534](https://github.com/mbaneshi/karbaft/issues/534) Ongoing market and competitor watch (planning): still useful, because its work items are unstarted and the specs are only on the closed PR #519 branch.
- [#537](https://github.com/mbaneshi/karbaft/issues/537) Map of modules and how they compose (planning): still useful, because the first version is only on the closed PR #519 branch, not on dev.
- [#538](https://github.com/mbaneshi/karbaft/issues/538) Model of organisations, roles and authority (planning): still useful, because the first version is only on the closed PR #519 branch; roles design on dev covers only a part.
- [#557](https://github.com/mbaneshi/karbaft/issues/557) Audit of the foundation, core and engine (research): still useful, because only batch A was done (docs/KNOWLEDGE_MAP.md); batches B to D have no other home.
