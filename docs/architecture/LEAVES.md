# What leaves the server and the kernel

A direction, no leave to move anything: every move is asked for on its own ([`KERNEL.md`](../../KERNEL.md)).

## What the words mean

- **Lines**: what is still at the old place.
- **Doors**: names the row uses that a module may not use, that is kernel names outside `core::sdk` and names of server files in another row.
- **Calls**: names of the row that files outside it use, each once per file.

A file that moves into a library has left its row, but not what we carry: its lines stand in a "Stays: …, library" row that says whether the library is under the kernel or only under the server, and a fall is reported together with that row.

A row is done only when lines and doors are both zero: code moved to a new folder that still reaches back through closed doors has moved in name only. Calls say what a move breaks for others: each needs a door of its own first.

"Page builder and look" counts as finished only when the kernel itself no longer calls `karb-theme`; the counter does not see names of a library under the kernel.

**A shared program** (proposed by F and 5, the founder confirms) is a crate of its own, always built in, not switchable per site, that uses only what the kernel offers in public. What can be switched off is a module.

- It registers through the same doors as a module. It has no private way to register, and the server does not know its name except in the build list.
- It depends on no module.
- A module reaches it only through a declared contract, and those names are counted; otherwise every shared program becomes a second `core::sdk`. No such crate exists today, so nothing counts them yet.

## How it is held

This page is a map: which file belongs to which row. It holds no numbers. [`leaves_map.rs`](../../crates/core/tests/leaves_map.rs) runs in `scripts/boundary-check` and is red when a file stands in no row or in two. `scripts/count-now` prints the lines, doors and calls of every row for any commit, and the difference between two.

`LEAVES_ROW="Booking" cargo test -p karb-core --test leaves_map -- --nocapture` lists the doors and the calls of a row. A name reached through a method or a macro is not seen, so doors and calls are lower bounds.

## The rows

| Row | Where it goes |
|---|---|
| Booking | the `appointments` module |
| Shop | the `shop` module |
| Content plan | the `content` module |
| Tasks and colleagues' work | the `work` module |
| Studio | the `studio` module |
| Keys and MCP | the `mcp` module |
| Search engines | the `seo` module |
| Control room | the `fleet` module |
| Agent and brief | a consumer of the kernel: the agent loop |
| Page builder and look | a shared program |
| Visitor numbers | a shared program |
| Members and plans | a shared program |
| Sign-in and staff | a shared program |
| Files | a shared program; its disk adapter (487 lines) is `karb-provider-disk` beside `s3`, not counted here; the kernel's own `end_user.rs` still asks the table `storage_object` whether an account has files |
| Languages | a shared program |
| Notices and inbox | `crates/notices`; settled as staying (`F`, 31 December, 05:29 and 09:13 UTC): `inbox.rs` and `notify.rs` in the kernel, about 550 lines, not gone; the founder is asked on 31 December |
| Wallet's shop front | a shared program |
| Packs and samples | `crates/packs`; closed (`F`, 31 December): its last 212 lines are counted elsewhere, in the row Public side, not gone |
| Public side | the crate of the public side: the sample site's layer around every public answer, counted under Packs until 31 December |
| Dashboard shell | a shared program |
| Stays: server | the program that starts, listens and hands out |
| Stays: kernel | the eleven parts and what they stand on |
| Stays: tree, pure | `karb-tree`, the pure part of the page tree, under the kernel beside `karb-theme`; it is not counted as gone |
| Stays: look, pure | `karb-look`, a library under the kernel |
| Stays: theme, pure | `karb-theme`, a library beside `karb-look`; it went under the kernel |
| Stays: markdown, pure | `karb-markdown`, a library beside `karb-look`; it went out of the server |
| Stays: words, library | `karb-words`, a library under the server only; it went out of the server |
| Stays: media, pure | `karb-media`, pictures made smaller and clean; it went under the kernel, and is not counted as gone |
| Stays: base, pure | `karb-base`, a library under the kernel; it left the kernel's row, not what we carry |
| Stays: files | `karb-files`, the service behind the server's addresses; it went out of the kernel, writes only its four old tables, and is not counted as gone |
| Stays: packs | `karb-packs`, a tool of the host that may see `karb-core` (F); it went out of the server |
| Stays: pages, the program | `karb-pages`, the shared program of the row "Page builder and look"; what moved there is counted here, not as gone |
| Dashboard views | part of Dashboard shell; `karb-views`, a crate of its own; it still asks the kernel through names no module may use |

## The fields of `AppState` that one row reads

The server's state has many fields (`scripts/count-now` counts them). These 14 are read by one row
alone. A row that leaves takes its own fields in the same commit. A field
marked with * is also read by the server itself, so it cannot go until that
read has gone too. Rows not named here have none.

- Booking: `booking_limiter`, `booking_limits`
- Control room: `bus` *
- Agent and brief: `bot_limits`, `agent` *, `assistant` *, `readers` *, `proposals` *
- Members and plans: `plans`
- Sign-in and staff: `passwords`, `login_by_ip`, `login_by_user`
- Notices and inbox: `inbox`
- Packs and samples: `sample_forms`

## Order of the moves

Proposed by F and 5. Each move still needs the founder's own yes.

1. The door with its new names (branch `refactor/owner-work-train`).
2. **Shop.** Done: its two setup steps are said through `Readiness::owner_steps`, and the delivery check reads every record type marked `x-sample-text`.
3. P1 (as `NOW.md` on the branch `supervisor` names it), then the buyer's limits in `action.rs` and `forms.rs`. They are the shop's, but stand in the row "Page builder and look" because the files do. The shop's file does not wait for them.
4. **Offers, tasks, search engines.** The calls agree with this order: 2, 3 and 5. Two things to know first:
   - Tasks asks leads and booking by name since 31 December (`named-read.md`). It still waits for its own settings and for a word on drafts that wait (`proposal`).
   - Offers and search engines use the server's own web parts (`AppState`, `server_error`), which no module may use today.
5. **Booking**, after P1: 23 doors and 18 calls.

## Files

- **Booking** `server/booking.rs`, `server/booking_facts.rs`
- **Shop** no file left in the server
- **Content plan** no file left in the server
- **Tasks and colleagues' work** no file left in the server
- **Studio** `server/api/studio.rs`, `server/studio_brand.rs`
- **Keys and MCP** no file left in the server
- **Search engines** no file left in the server
- **Control room** `server/fleet/`, `server/api/fleet.rs`
- **Agent and brief** `server/api/agent.rs`, `server/api/bot.rs`, `server/api/brief.rs`, `server/brief.rs`, `server/chat_files.rs`, `server/engine.rs`, `server/proactive.rs`, `core/bot_link.rs`, `core/changeset.rs`, `core/changeset_op.rs`, `server/api/changesets.rs`
- **Page builder and look** `server/api/compositions.rs`, `server/api/theme.rs`, `server/brand.rs`, `server/forms.rs`, `server/action.rs`, `server/header_ui.rs`, `server/phone_ui.rs`, `server/pages_cli.rs`, `server/posts_source.rs`, `server/public.rs`, `server/render.rs`, `server/style.rs`, `server/tokens.rs`, `core/document.rs`, `core/document/`, `core/settings/site.rs`, `core/site/`
- **Visitor numbers** no file left in the server
- **Members and plans** `server/api/end_users.rs`, `server/api/plans.rs`, `server/end_users.rs`, `server/plans.rs`, `core/end_user.rs`, `core/plans.rs`
- **Sign-in and staff** `server/api/auth.rs`, `server/api/colleagues.rs`, `server/colleagues.rs`, `server/phone_codes.rs`, `core/otp.rs`, `core/phone_signin.rs`, `core/staff.rs`
- **Files** `server/api/storage.rs`, `server/storage.rs`, `core/storage/`, `core/storage_config.rs`
- **Languages** `server/api/translations.rs`, `server/language.rs`, `server/translations_import.rs`, `server/translations_view.rs`, `core/base_lang.rs`, `core/portuguese.rs`, `core/settings/languages.rs`, `core/translation.rs`, `core/wording.rs`
- **Wallet's shop front** `server/api/wallet.rs`, `server/pay.rs`
- **Notices and inbox** no file left in the server, two in the kernel's own row
- **Packs and samples** no file left in the server
- **Public side** `server/sample_site.rs`
- **Dashboard shell** `server/admin.rs`, `server/api/daftar.rs`, `server/api/onboarding.rs`, `server/api/overview.rs`, `server/api/views.rs`, `server/module_reads.rs`, `server/whats_new.rs`
- **Stays: server** `server/addresses.rs`, `server/api/ai_usage.rs`, `server/api/commands.rs`, `server/api/entities.rs`, `server/api/inbound.rs`, `server/api/mod.rs`, `server/api/modules.rs`, `server/api/settings.rs`, `server/api/site.rs`, `server/api/visits.rs`, `server/app.rs`, `server/app_mounts.rs`, `server/contract.rs`, `server/faults.rs`, `server/flash.rs`, `server/health.rs`, `server/hooks.rs`, `server/inbound_work.rs`, `server/lib.rs`, `server/limiter.rs`, `server/live.rs`, `server/main.rs`, `server/maintenance.rs`, `server/module_pages.rs`, `server/origin.rs`, `server/problem.rs`, `server/readiness.rs`, `server/send_once.rs`, `server/status.rs`, `server/supervise.rs`, `server/to_the_end.rs`, `server/sms_alarm.rs`
- **Stays: kernel** `core/address/`, `core/asked.rs`, `core/inbox.rs`, `core/notify.rs`, `core/agent_door.rs`, `core/side_declaration.rs`, `core/manifest.rs`, `core/actor.rs`, `core/ai_usage.rs`, `core/auth.rs`, `core/backup.rs`, `core/came_from.rs`, `core/capability/`, `core/clock.rs`, `core/command.rs`, `core/command_error.rs`, `core/config.rs`, `core/ctx.rs`, `core/customer.rs`, `core/customer_checks.rs`, `core/customer_records.rs`, `core/db.rs`, `core/entitlement.rs`, `core/entity/`, `core/eventlog.rs`, `core/events.rs`, `core/hash.rs`, `core/ids.rs`, `core/inbound.rs`, `core/inbox_item.rs`, `core/jalali.rs`, `core/jobs.rs`, `core/jobs/`, `core/kernel_reads.rs`, `core/lane.rs`, `core/lib.rs`, `core/limits.rs`, `core/module/`, `core/module_db.rs`, `core/money.rs`, `core/named_read.rs`, `core/outbox.rs`, `core/owner_work.rs`, `core/payment.rs`, `core/policy.rs`, `core/proposal.rs`, `core/proposal/`, `core/public_page.rs`, `core/record_hook.rs`, `core/record_hook_calls.rs`, `core/records.rs`, `core/reserved.rs`, `core/retention.rs`, `core/sdk.rs`, `core/settings/commands.rs`, `core/settings/mod.rs`, `core/shape_stamp.rs`, `core/side_rows.rs`, `core/site_facts.rs`, `core/side_table.rs`, `core/subscription.rs`, `core/subscription/`, `core/testkit.rs`, `core/types/`, `core/wallet.rs`, `core/record_type.rs`, `core/command_tools.rs`
- **Stays: look, pure** `look/color.rs`, `look/lib.rs`, `look/style_use.rs`
- **Stays: base, pure** `base/field_errors.rs`, `base/hash.rs`, `base/lib.rs`, `base/slug.rs`, `base/text.rs`, `base/validate.rs`
- **Stays: tree, pure** `tree/action.rs`, `tree/blocks.rs`, `tree/change.rs`, `tree/composition.rs`, `tree/definition.rs`, `tree/expand.rs`, `tree/fixtures.json`, `tree/layout.rs`, `tree/lib.rs`, `tree/node.rs`, `tree/page.rs`, `tree/source.rs`, `tree/stored_shapes.rs`, `tree/translatable.rs`, `tree/translation_text.rs`, `tree/view.rs`
- **Stays: theme, pure** `theme/derive.rs`, `theme/lib.rs`, `theme/palette.rs`, `theme/presets.rs`, `theme/scale.rs`, `theme/settings.rs`, `theme/v1_snapshot.txt`
- **Stays: markdown, pure** `markdown/lib.rs`, `markdown/markdown.rs`, `markdown/mathml.rs`
- **Stays: words, library** `words/dates.rs`, `words/fa.rs`, `words/lib.rs`, `words/wording.rs`, `words/wording_pt.rs`
- **Stays: media, pure** `media/lib.rs`
- **Stays: files** `files/lib.rs`, `files/store/`
- **Stays: packs** `packs/`
- **Stays: pages, the program** `pages/lib.rs`, `pages/look.rs`, `pages/settings/`
- **Dashboard views** `views/`
