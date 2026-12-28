# Server tests: whose are they, and what holds booking's (2026-12-28)

Base `origin/train/v0.18.36` (5e24f4c14). Sorted by reading each file's subject, with a word search as help; only the booking files were read closer. 186 files, 1617 tests.

| sort | files |
|---|---|
| the server itself | 109 |
| one module | 35 |
| several | 32 |
| reads the repository | 10 |

"One module" is about the subject. It does not mean the file can run without the server.

## Booking: fewer than ten files can move, so the work stops here

No file of booking's can move as it is without the server or a new name in `core::sdk`.

| file | tests | what holds it |
|---|---|---|
| `booking_flow` | 39 | drives the public booking routes, which are server code |
| `booking_language` | 7 | the same, in a second language |
| `booking_logs` | 1 | the same, watching the server's log lines |
| `working_hours` | 3 | what the public page offers |
| `services_block` | 4 | the public page draws the block |
| `appointments_retention` | 1 | calls `retention::sweep`; a module's tests may reach the kernel only through `core::sdk` (the same reason `channels_retention` gives) |

- The public flow is in `crates/server/src/booking.rs` (about 1,500 lines) and `booking_facts.rs` (about 220), not in the module. A test helper cannot free these five files: the code under test is the server's.
- For the code to move, a module would need from the SDK (described only; F reads it): public routes under a block; loading and drawing a published page of the site; what a visitor's form needs (who is asking, rate and size limits, the field messages, the page's language); sending the code by SMS from a route.
- `appointments_retention` alone needs one test-only name: the retention sweep over a test site.
- Three booking tests in `jobs.rs` check the server's job runner. The module already covers the same commands in `once_jobs.rs`, with a stand-in for the runner.
- The module has 16 test files of its own already (about 177 tests) that run without the server.

Because of the stop rule, nothing was moved, so the before-and-after timing and the planted fault were not run.

## All files

| file | sort | tests | doubt |
|---|---|---|---|
| `admin` | the server itself | 11 |  |
| `agent_answers` | the server itself | 9 |  |
| `agent_api` | the server itself | 19 |  |
| `agent_tools` | the server itself | 4 |  |
| `aliases` | one: aliases | 5 |  |
| `analytics` | the server itself | 4 |  |
| `answers` | the server itself | 6 |  |
| `api` | the server itself | 13 |  |
| `api_contract` | the server itself | 1 |  |
| `api_keyed` | several | 20 |  |
| `app_mounts` | the server itself | 19 |  |
| `appointments_retention` | one: appointments | 1 |  |
| `assistant_parity` | the server itself | 10 |  |
| `auto_menu` | the server itself | 3 |  |
| `bazdid` | the server itself | 8 |  |
| `binding_action` | several | 26 |  |
| `binding_snapshots` | several | 2 |  |
| `blocks_catalogue` | the server itself | 10 |  |
| `blog_memory` | the server itself | 1 |  |
| `booking_flow` | one: appointments | 39 | also makes a lead and checks that booking and lead-form limits stay apart |
| `booking_language` | one: appointments | 7 |  |
| `booking_logs` | one: appointments | 1 |  |
| `bot_api` | the server itself | 15 |  |
| `bot_logs` | the server itself | 1 |  |
| `boundary_ratchet` | reads the repository | 8 |  |
| `brand_cli` | the server itself | 2 |  |
| `brand_foreign` | the server itself | 1 |  |
| `brand_golden` | the server itself | 5 |  |
| `brand_only` | reads the repository | 1 |  |
| `brand_partner` | the server itself | 1 |  |
| `brand_zarinpal` | the server itself | 1 |  |
| `brief_api` | several | 7 |  |
| `catalogue_install` | the server itself | 1 |  |
| `catalogue_snapshots` | the server itself | 4 |  |
| `changesets_api` | the server itself | 6 |  |
| `channels_proposal` | one: channels | 2 |  |
| `channels_retention` | one: channels | 2 |  |
| `charges` | one: charges | 1 |  |
| `chat_documents` | the server itself | 16 |  |
| `cli` | the server itself | 42 |  |
| `client_loop` | one: crm | 1 |  |
| `client_notice` | one: crm | 7 | reads fleet's clients, but the rule under test is the CRM's |
| `client_templates` | one: shop | 4 | a rule about pack files (no price); shop is only where prices live |
| `colleague_limits` | the server itself | 6 |  |
| `commands_api` | the server itself | 3 |  |
| `compositions` | several | 21 |  |
| `content_delivery` | one: content | 2 |  |
| `content_job_only` | one: content | 1 |  |
| `content_plan` | one: content | 5 |  |
| `content_publish` | one: content | 2 |  |
| `contract` | the server itself | 2 |  |
| `contract_matches` | the server itself | 7 |  |
| `crm_direct_channels` | one: crm | 6 |  |
| `crm_module` | one: crm | 6 |  |
| `daftar` | the server itself | 15 |  |
| `demo_link` | one: crm | 10 | the address /d/<tag> is served by the server |
| `demo_packs` | several | 6 |  |
| `demo_remove` | several | 14 |  |
| `dial_links` | the server itself | 5 |  |
| `docker_embeds` | reads the repository | 1 |  |
| `document_boot` | the server itself | 1 |  |
| `drawing_sources` | reads the repository | 4 |  |
| `drawings` | reads the repository | 3 |  |
| `empty_section` | the server itself | 7 | a server page rule, shown with shop |
| `empty_shop` | one: shop | 3 |  |
| `end_users` | the server itself | 24 |  |
| `engine_approval` | several | 8 |  |
| `engine_boot` | the server itself | 8 |  |
| `english_names` | reads the repository | 3 |  |
| `entities_api` | the server itself | 11 |  |
| `entitlement` | several | 29 |  |
| `facts_line` | the server itself | 2 |  |
| `faq_module` | one: faq | 2 | meant to prove the server takes a module in, more than to test faq |
| `field_messages` | reads the repository | 3 | the server's one table of visitor messages |
| `fleet` | one: fleet | 27 |  |
| `fleet_checkin` | one: fleet | 13 |  |
| `fleet_demos` | one: fleet | 23 |  |
| `fleet_jobs` | one: fleet | 39 |  |
| `footer_member_link` | the server itself | 5 |  |
| `forms` | one: leads | 26 | the lead form is the leads module's; the form handling is the server's |
| `forms_closed_line` | several | 4 |  |
| `frame_pack` | the server itself | 1 |  |
| `grid_reverse` | the server itself | 3 |  |
| `h0_safety` | several | 18 |  |
| `header_chrome` | the server itself | 5 |  |
| `header_ui` | the server itself | 2 |  |
| `home_export` | several | 28 |  |
| `hooks` | the server itself | 14 |  |
| `hooks_logs` | the server itself | 1 |  |
| `inbound_work` | the server itself | 10 |  |
| `inbox_api` | several | 6 |  |
| `intake_lane` | the server itself | 1 |  |
| `jobs` | several | 18 | 3 of its 18 tests are booking's (a lapsed hold); they test the server's job runner wiring |
| `journeys_pages` | several | 5 |  |
| `kernel_invariants` | several | 13 |  |
| `language_public` | several | 52 |  |
| `layout_render` | several | 33 |  |
| `lead_follow_up` | several | 11 | crm and leads together |
| `licenses_pages` | one: licenses | 6 |  |
| `linked_cards` | the server itself | 3 |  |
| `live_reload` | the server itself | 2 |  |
| `login_throttle` | the server itself | 4 |  |
| `looks` | the server itself | 4 |  |
| `maintenance` | the server itself | 6 |  |
| `mcp_door` | one: mcp | 15 | the door is the module's and the server's; it uses faq and shop as data |
| `module_blocks` | the server itself | 3 |  |
| `module_form_errors` | the server itself | 1 |  |
| `module_pages` | the server itself | 11 | the server mechanism, shown with shop |
| `morning_brief` | several | 29 | server's brief; counts several modules |
| `motion` | the server itself | 4 |  |
| `names_list` | reads the repository | 4 |  |
| `node_style` | the server itself | 28 |  |
| `offer` | one: crm | 11 | mentions a booking only as one way a deal starts |
| `onboarding` | several | 24 |  |
| `only_read` | the server itself | 7 |  |
| `operator_home` | several | 3 |  |
| `outbox_failures` | the server itself | 7 |  |
| `outbox_worker` | the server itself | 3 |  |
| `overview` | the server itself | 4 |  |
| `pack_demo` | several | 19 |  |
| `pack_targets` | several | 27 |  |
| `pack_vars` | the server itself | 20 | pack variables, server; booking words only in a pack |
| `page_catalogue` | the server itself | 1 |  |
| `page_snapshots` | the server itself | 7 |  |
| `palette_render` | the server itself | 9 |  |
| `payment_blocks` | the server itself | 9 |  |
| `pending_proposal_v0_18_35` | the server itself | 1 |  |
| `phone_signin_api` | the server itself | 12 |  |
| `phone_ui` | the server itself | 7 |  |
| `piece_unread` | the server itself | 1 |  |
| `place` | the server itself | 12 |  |
| `plans` | the server itself | 6 |  |
| `portuguese` | the server itself | 18 | language of a whole site; booking is one part (server) |
| `privacy_links` | the server itself | 3 |  |
| `proactive` | several | 15 | server's follow-up rules over appointments, crm, leads |
| `proof_site` | the server itself | 10 |  |
| `proof_sources` | the server itself | 7 |  |
| `public` | the server itself | 9 |  |
| `public_fallback` | the server itself | 8 |  |
| `public_site` | the server itself | 19 |  |
| `read_document` | the server itself | 2 |  |
| `readyz` | the server itself | 13 |  |
| `recipe` | the server itself | 6 |  |
| `redirects` | one: redirects | 9 |  |
| `reserved_module_prefixes` | reads the repository | 1 |  |
| `restore_proof` | several | 6 |  |
| `role_reads` | several | 8 |  |
| `roles` | several | 7 |  |
| `rss_feed` | the server itself | 10 | posts are the kernel's; seo appears only as a setting |
| `s1_exit` | several | 7 |  |
| `s2_exit` | several | 1 |  |
| `sample_gate` | several | 6 |  |
| `sample_site` | the server itself | 9 |  |
| `scale_snapshots` | the server itself | 5 |  |
| `screens` | the server itself | 5 |  |
| `seo_head` | one: seo | 13 | the head is drawn by the server from seo's records |
| `services_block` | one: appointments | 4 | the block is the module's, drawn by the server's public page |
| `setup_link_api` | the server itself | 10 |  |
| `shop_order_path` | one: shop | 29 |  |
| `showcases` | the server itself | 1 |  |
| `site_info` | the server itself | 7 |  |
| `slider_pack` | the server itself | 1 |  |
| `slider_render` | the server itself | 4 |  |
| `sms_alarm` | the server itself | 2 |  |
| `staff` | the server itself | 8 |  |
| `stage_choose_pack` | the server itself | 1 |  |
| `stage_pack` | the server itself | 1 |  |
| `stage_render` | the server itself | 10 |  |
| `status` | the server itself | 8 |  |
| `steps_pack` | the server itself | 1 |  |
| `steps_render` | the server itself | 4 |  |
| `stop_kernel_chat` | the server itself | 7 |  |
| `storage_api` | the server itself | 30 |  |
| `studio_api` | one: studio | 11 |  |
| `studio_queue` | one: studio | 1 | about one shared drawing turn in the server |
| `supervision` | the server itself | 1 |  |
| `theme_preview` | the server itself | 7 |  |
| `toy_module` | the server itself | 2 |  |
| `twins` | the server itself | 8 | layout blocks in the server; booking appears as one block |
| `views` | the server itself | 6 |  |
| `vocabulary` | reads the repository | 1 |  |
| `wallet_api` | the server itself | 6 |  |
| `wallet_topup` | the server itself | 5 |  |
| `whats_new` | the server itself | 2 |  |
| `work_rules` | several | 4 | server's rules that make work tasks from other modules' events |
| `working_hours` | one: appointments | 3 | the owner's command is the module's; what it proves is what the public page offers |
