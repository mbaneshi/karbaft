# Tables modules create with their own SQL

For: session 5. Point 5 of the line for data (31 December): every table of a module is declared. This is the list by
name, on `train/b2` `d9f7a3ec9`. A list only: no code, no rename, no migration.

48 tables in 10 modules. Read from the source: the `CREATE TABLE` statements under `crates/modules` (tests left
out), their columns and the deletes written against them. Not run against a site. Tables of record types and of side
tables already declared are not listed, nor the engine's and the kernel's own.

- **Personal:** `yes` holds text about a person or a business, money of theirs, or access data · `points` holds only
  ids, one of which leads to a person · `no` neither. Judged from column names and writers, not from stored rows.
- **Who deletes today:** filled where Personal is `no`. For the rest ("with 5") it went to session 5, not here.
- **In the export:** `karb home export` writes listed record types and settings only, and the export for a person
  (`end_user`) holds the account and its sessions. So none of these is in either. A backup copies all of them.
- **Should become:** a side table holds ids, moments, days, numbers, flags, words and hashes, not free text; a row with
  free text is a `record` or stays.

| Table | Module | Holds | Personal | Who deletes today | In export | Should become |
| --- | --- | --- | --- | --- | --- | --- |
| `appointments_hold_code` | appointments | code hash of a hold | points | with 5 | no | side table |
| `appointments_job_at` | appointments | when a job is due | no | replaced on change; swept when its booking is gone | no | side table |
| `appointments_occupancy` | appointments | calendar cells a booking takes | points | with 5 | no | declared as it is (a taken cell must fail the write) |
| `appointments_slot_alert` | appointments | days already alerted on | no | nothing does | no | side table |
| `channels_seal` | channels | one-write seal for a trigger | no | the trigger path, and at start | no | declared as it is |
| `charges_expense` | charges | a building's expense lines | yes | with 5 | no | declared as it is (append-only triggers) |
| `charges_line` | charges | rent, charge and payment lines | yes | with 5 | no | declared as it is (append-only triggers) |
| `charges_reminder` | charges | who was reminded, and when | points | with 5 | no | side table |
| `charges_run` | charges | a month's posted charge run | points | with 5 | no | declared as it is (append-only triggers) |
| `content_plan` | content | which post goes out when | points | with 5 | no | side table |
| `content_publication` | content | what was sent to channels | yes | with 5 | no | record (long text) |
| `crm_next_step` | crm | a deal's chosen next step | yes | with 5 | no | record (long text) |
| `crm_no_backfill` | crm | one-time backfill done flag | no | nothing does | no | side table |
| `crm_notice` | crm | a notice's text to clients | yes | with 5 | no | record (long text) |
| `crm_notice_price` | crm | price of one SMS part | no | nothing does; one row | no | declared as it is (a setting) |
| `crm_notice_to` | crm | who a notice goes to | points | with 5 | no | side table (two keys) |
| `crm_offer` | crm | offers made to a business | yes | with 5 | no | record (long text) |
| `crm_offer_seen` | crm | when an offer was opened | points | with 5 | no | side table |
| `crm_outreach_direct` | crm | outreach decided without a draft | no | nothing does | no | side table |
| `crm_outreach_draft_guard` | crm | drafts still waiting a decision | no | with its draft | no | declared as it is (trigger) |
| `crm_outreach_followup` | crm | why a follow-up was drafted | no | with its draft | no | declared as it is (trigger) |
| `crm_outreach_followup_opportunity` | crm | the deal of a follow-up | no | with its draft | no | declared as it is (trigger) |
| `crm_outreach_seal` | crm | one-write seal for a trigger | no | the trigger path, and at start | no | declared as it is |
| `crm_payment` | crm | money received for a deal | yes | with 5 | no | record (money history) |
| `crm_stage_change` | crm | who moved a deal's stage | points | with 5 | no | side table |
| `crm_stage_seen` | crm | a deal's last seen stage | points | with 5 | no | side table |
| `crm_stage_since` | crm | when stage history began | no | nothing does; one row | no | side table |
| `fleet_demo_check` | fleet | last check of a demo | no | with its demo, or on a changed address | no | record (long text) |
| `fleet_host_report` | fleet | a host's last status report | no | nothing does; one row per host | no | declared as it is (JSON) |
| `fleet_site_day` | fleet | a site's daily usage line | no | the writer drops old days | no | declared as it is (JSON) |
| `knowledge_chunk` | knowledge | pieces of a source's text | yes | with 5 | no | declared as it is (feeds the search index) |
| `knowledge_chunk_fts` | knowledge | search index over the pieces | yes | with 5 | no | declared as it is (virtual table) |
| `licenses_check` | licenses | reference checks and who answers | no | rebuilt by derive | no | declared as it is (derived) |
| `licenses_family` | licenses | groups of similar licences | no | rebuilt by derive | no | declared as it is (derived) |
| `licenses_finder` | licenses | search fields of a licence | no | replaced by import | no | declared as it is (derived) |
| `licenses_item` | licenses | requirements and steps of licences | no | replaced by import | no | declared as it is (three keys, long text) |
| `licenses_item_meta` | licenses | extra facts of an item | no | replaced by import | no | declared as it is (three keys) |
| `licenses_license` | licenses | the licences themselves | no | nothing does; import writes over | no | record |
| `licenses_license_meta` | licenses | extra facts of a licence | no | replaced by import | no | record (with the licence) |
| `licenses_sector` | licenses | sector names | no | nothing does; import writes over | no | record |
| `mcp_api_grant` | mcp | commands a key may call | points | with 5 | no | side table (done on claude/mcp-side-tables) |
| `mcp_api_idempotency` | mcp | request keys seen lately | points | with 5 | no | side table (done on claude/mcp-side-tables) |
| `mcp_api_request` | mcp | which key filed which proposal | points | with 5 | no | side table (done on claude/mcp-side-tables) |
| `mcp_key` | mcp | keys and their hashes | yes | with 5 | no | declared as it is (access data, stays out of exports) |
| `mcp_key_unpublished` | mcp | keys that see drafts | points | with 5 | no | side table (done on claude/mcp-side-tables) |
| `shop_claim_noted` | shop | payment claims already noted | no | nothing does | no | side table |
| `shop_order_counter` | shop | last order number | no | nothing does; one row | no | declared as it is (counter) |
| `shop_order_move` | shop | one-write mark for a trigger | no | the writer, same write | no | declared as it is (trigger) |

Personal: 10 yes, 13 points, 25 no.
