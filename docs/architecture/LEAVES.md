# What leaves the server and the kernel

A direction, no leave to move anything: every move is asked for on its own ([`KERNEL.md`](../../KERNEL.md)).

Two numbers per row. **Lines**: what is still at the old place. **Doors**: names the row uses that a module may not use, that is kernel names outside `core::sdk` and names of server files in another row. A row is done only when both are zero: code moved to a new folder that still reaches back through closed doors has moved in name only.

`scripts/leaves-map` counts both and refuses a file that stands in no row or in two. `--doors ROW` lists the doors of a row. A name reached through a method or a macro is not seen, so doors is a lower bound. Not counted either: who calls the row from outside. `shop_facts.rs` needs no closed door, yet the server calls it to read the shop's own tables, and that call has to go too.

Nothing runs the script by itself yet; the numbers are those of the day they were last written.

| Row | Where it goes | Lines | Doors |
|---|---|---|---|
| Booking | the `appointments` module | 1,727 | 23 |
| Shop | the `shop` module | 94 | 0 |
| Content plan | the `content` module | 532 | 9 |
| Offers and demo links | the `crm` module | 179 | 8 |
| Tasks and colleagues' work | the `work` module | 226 | 6 |
| Studio | the `studio` module | 619 | 18 |
| Keys and MCP | the `mcp` module | 1,438 | 17 |
| Search engines | the `seo` module | 435 | 9 |
| Control room | the `fleet` module | 2,616 | 23 |
| Agent and brief | a consumer of the kernel: the agent loop | 7,252 | 107 |
| Page builder and look | a shared program | 18,837 | 85 |
| Visitor numbers | a shared program | 2,845 | 9 |
| Members and plans | a shared program | 3,286 | 49 |
| Sign-in and staff | a shared program | 2,200 | 43 |
| Files | a shared program | 4,233 | 32 |
| Languages | a shared program | 2,591 | 37 |
| Notices and inbox | a shared program | 747 | 21 |
| Wallet's shop front | a shared program | 232 | 15 |
| Packs and samples | a tool beside the server | 5,694 | 39 |
| Dashboard shell | a shared program | 5,456 | 65 |
| Stays: server | the program that starts, listens and hands out | 7,945 | – |
| Stays: kernel | the eleven parts and what they stand on | 21,349 | – |

## Files

- **Booking** `server/booking.rs`, `server/booking_facts.rs`
- **Shop** `server/shop_facts.rs`
- **Content plan** `server/content_plan.rs`, `server/content_deliver.rs`
- **Offers and demo links** `server/api/offer_preview.rs`, `server/demo_link.rs`
- **Tasks and colleagues' work** `server/work_rules.rs`
- **Studio** `server/api/studio.rs`, `server/studio_brand.rs`
- **Keys and MCP** `server/api/keyed.rs`, `server/api/mcp.rs`, `server/api/partial.rs`
- **Search engines** `server/seo.rs`
- **Control room** `server/fleet/`, `server/api/fleet.rs`
- **Agent and brief** `server/api/agent.rs`, `server/api/bot.rs`, `server/api/brief.rs`, `server/brief.rs`, `server/chat_files.rs`, `server/engine.rs`, `server/engine_alerts.rs`, `server/proactive.rs`, `server/views_assistant.json`, `core/agent/`, `core/bot_link.rs`, `core/changeset.rs`, `core/changeset_op.rs`, `server/api/changesets.rs`
- **Page builder and look** `server/api/compositions.rs`, `server/api/theme.rs`, `server/brand.rs`, `server/forms.rs`, `server/action.rs`, `server/header_ui.rs`, `server/phone_ui.rs`, `server/markdown.rs`, `server/mathml.rs`, `server/pages_cli.rs`, `server/posts_source.rs`, `server/public.rs`, `server/render.rs`, `server/style.rs`, `server/tokens.rs`, `core/document.rs`, `core/document/`, `core/settings/layout.rs`, `core/settings/site.rs`, `core/site/`, `core/theme/`
- **Visitor numbers** `server/analytics.rs`, `server/api/analytics.rs`, `server/api/bazdid.rs`, `server/bazdid/`
- **Members and plans** `server/api/end_users.rs`, `server/api/plans.rs`, `server/end_users.rs`, `server/plans.rs`, `core/end_user.rs`, `core/plans.rs`
- **Sign-in and staff** `server/api/auth.rs`, `server/api/colleagues.rs`, `server/colleagues.rs`, `server/phone_codes.rs`, `core/otp.rs`, `core/phone_signin.rs`, `core/staff.rs`
- **Files** `server/api/storage.rs`, `server/storage.rs`, `core/storage/`, `core/storage_config.rs`
- **Languages** `server/api/translations.rs`, `server/dates.rs`, `server/language.rs`, `server/translations_import.rs`, `server/translations_view.rs`, `server/wording.rs`, `server/wording_pt.rs`, `core/base_lang.rs`, `core/portuguese.rs`, `core/settings/languages.rs`, `core/translation.rs`, `core/translation_text.rs`, `core/wording.rs`
- **Notices and inbox** `server/api/inbox.rs`, `server/api/outbox.rs`, `server/sms_alarm.rs`, `core/inbox.rs`, `core/inbox_item.rs`, `core/notify.rs`
- **Wallet's shop front** `server/api/wallet.rs`, `server/pay.rs`
- **Packs and samples** `server/home.rs`, `server/home_links.rs`, `server/opening.rs`, `server/pack.rs`, `server/pack_demo.rs`, `server/pack_demo_remove.rs`, `server/recipe.rs`, `server/sample_site.rs`, `server/sample_text.rs`
- **Dashboard shell** `server/admin.rs`, `server/api/daftar.rs`, `server/api/onboarding.rs`, `server/api/overview.rs`, `server/api/views.rs`, `server/views.rs`, `server/views/`, `server/whats_new.rs`, `core/view.rs`
- **Stays: server** `server/api/ai_usage.rs`, `server/api/commands.rs`, `server/api/entities.rs`, `server/api/inbound.rs`, `server/api/mod.rs`, `server/api/modules.rs`, `server/api/settings.rs`, `server/api/site.rs`, `server/app.rs`, `server/app_mounts.rs`, `server/contract.rs`, `server/flash.rs`, `server/health.rs`, `server/hooks.rs`, `server/inbound_work.rs`, `server/lib.rs`, `server/live.rs`, `server/main.rs`, `server/maintenance.rs`, `server/module_pages.rs`, `server/origin.rs`, `server/problem.rs`, `server/readiness.rs`, `server/status.rs`, `server/supervise.rs`
- **Stays: kernel** `core/ai_usage.rs`, `core/auth.rs`, `core/backup.rs`, `core/capability/`, `core/clock.rs`, `core/command.rs`, `core/command_error.rs`, `core/config.rs`, `core/ctx.rs`, `core/db.rs`, `core/definition.rs`, `core/entitlement.rs`, `core/entity/`, `core/eventlog.rs`, `core/events.rs`, `core/hash.rs`, `core/ids.rs`, `core/inbound.rs`, `core/jalali.rs`, `core/jobs.rs`, `core/jobs/`, `core/lane.rs`, `core/lib.rs`, `core/module.rs`, `core/module_db.rs`, `core/money.rs`, `core/outbox.rs`, `core/payment.rs`, `core/policy.rs`, `core/proposal.rs`, `core/proposal/`, `core/public_page.rs`, `core/reserved.rs`, `core/retention.rs`, `core/sdk.rs`, `core/settings/commands.rs`, `core/settings/mod.rs`, `core/stored_shapes.rs`, `core/subscription.rs`, `core/subscription/`, `core/testkit.rs`, `core/text.rs`, `core/types/`, `core/validate.rs`, `core/wallet.rs`
