# Every table of a site

One line for each table a fresh site has, with all modules built in. `crates/server/tests/h0_safety.rs` reads
this file: a table with no line is red, and in the build with all features a line with no table is red. The shadow tables of a search index
(`_config`, `_data`, `_docsize`, `_idx`) go with the index's line.

- **Personal:** `yes` holds text about a person or a business, money of theirs, or access data; `points` holds ids
  that lead to a person; `no` neither. Judged from column names and writers, not from stored rows.
- **Export:** `karb home export` (the site's definition and its public records), and a person's own export. A backup
  copies every table.
- **Erased with:** what removes a row. `open`: nothing decided.

| Table | Owner | Personal | Export | Erased with |
| --- | --- | --- | --- | --- |
| `_sqlx_migrations` | database | no | no | never: the schema's own |
| `agent_message` | kernel | yes | no | retention: 90 days |
| `ai_invocation` | kernel | points | no | retention: 400 days |
| `aliases_alias` | aliases | no | yes: public rows | its record's deleting |
| `appointments_availability_override` | appointments | no | no | its record's deleting |
| `appointments_availability_rule` | appointments | no | no | its record's deleting |
| `appointments_booking` | appointments | yes | no | its record's deleting or erasing; retention 730 days |
| `appointments_booking_settings` | appointments | no | yes: public rows | its record's deleting |
| `appointments_hold_code` | appointments | points | no | the booking's confirming, release or end |
| `appointments_job_at` | appointments | no | no | replaced; swept when its booking is gone |
| `appointments_location` | appointments | no | yes: public rows | its record's deleting |
| `appointments_occupancy` | appointments | points | no | the booking's release |
| `appointments_provider` | appointments | yes | no | its record's deleting |
| `appointments_provider_service` | appointments | yes | no | its record's deleting |
| `appointments_resource_pool` | appointments | no | yes: public rows | its record's deleting |
| `appointments_resource_unit` | appointments | no | no | its record's deleting |
| `appointments_service` | appointments | no | yes: public rows | its record's deleting |
| `appointments_service_requirement` | appointments | no | yes: public rows | its record's deleting |
| `appointments_slot_alert` | appointments | no | no | never: days alerted |
| `audit` | kernel | points | no | open |
| `backup_mark` | kernel | no | no | replaced: one row |
| `bot_turn` | kernel | points | no | retention: 90 days |
| `changeset` | kernel | yes | no | retention: 365 days after decided |
| `channels_channels_message` | channels | yes | no | its record's deleting or erasing; retention 180 days |
| `channels_channels_thread` | channels | yes | no | its record's deleting or erasing; retention 180 days |
| `charges_charges_building` | charges | no | no | its record's deleting |
| `charges_charges_lease` | charges | points | no | its record's deleting |
| `charges_charges_tenant` | charges | yes | no | its record's deleting; retention blanks name and phone after 730 days |
| `charges_charges_unit` | charges | no | no | its record's deleting |
| `charges_expense` | charges | yes | no | never: append only |
| `charges_line` | charges | yes | no | never: append only; a tracking number is emptied |
| `charges_reminder` | charges | points | no | open |
| `charges_run` | charges | yes | no | never: append only |
| `chat_link` | kernel | yes | no | retention: 90 days after revoked or expired; cascade from users |
| `chat_link_code` | kernel | points | no | retention: days after use or expiry |
| `content_channel_profile` | content | no | no | its record's deleting |
| `content_plan` | content | points | no | the plan's removal |
| `content_publication` | content | yes | no | open |
| `crm_crm_activity` | crm | yes | no | its record's deleting |
| `crm_crm_business` | crm | yes | no | its record's deleting |
| `crm_crm_contact` | crm | yes | no | its record's deleting or erasing; retention 730 days |
| `crm_crm_growth_asset` | crm | yes | no | its record's deleting |
| `crm_crm_offer_reply` | crm | yes | no | its record's deleting |
| `crm_crm_opportunity` | crm | yes | no | its record's deleting |
| `crm_crm_outreach_draft` | crm | yes | no | its record's deleting or erasing; retention 365 days |
| `crm_crm_outreach_settings` | crm | no | no | its record's deleting |
| `crm_crm_site_audit` | crm | yes | no | its record's deleting |
| `crm_next_step` | crm | yes | no | its deal's deleting |
| `crm_no_backfill` | crm | no | no | never: marks and a price |
| `crm_notice` | crm | yes | no | open |
| `crm_notice_price` | crm | no | no | never: marks and a price |
| `crm_notice_to` | crm | points | no | open |
| `crm_offer` | crm | yes | no | its deal's or business's deleting; a draft's removal |
| `crm_offer_seen` | crm | points | no | its deal's or business's deleting |
| `crm_outreach_direct` | crm | no | no | never: marks and a price |
| `crm_outreach_draft_guard` | crm | no | no | with its draft |
| `crm_outreach_followup` | crm | no | no | with its draft |
| `crm_outreach_followup_opportunity` | crm | no | no | with its draft |
| `crm_outreach_seal` | crm | no | no | the same write (trigger) |
| `crm_payment` | crm | yes | no | open |
| `crm_stage_change` | crm | points | no | its deal's deleting or erasing |
| `crm_stage_seen` | crm | points | no | its deal's deleting or erasing |
| `crm_stage_since` | crm | no | no | never: marks and a price |
| `document` | kernel | yes | no | with its record |
| `document_pin` | kernel | points | no | with its record; unpinning |
| `document_version` | kernel | yes | no | with its record; pruned by age |
| `end_user` | kernel | yes | part: a person's own export | the person's erasing; retention when idle |
| `end_user_code` | kernel | yes | no | the person's erasing; at expiry |
| `end_user_session` | kernel | points | part: a person's own export | the person's erasing; at expiry |
| `engine_alert_sent` | engine | no | no | never: marks and versions |
| `engine_approval` | engine | yes | no | retention of the run |
| `engine_cap_raise` | engine | points | no | open |
| `engine_chat_turn` | engine | yes | no | retention of the run |
| `engine_config_version` | engine | no | no | never: marks and versions |
| `engine_control` | engine | points | no | replaced: one row per name |
| `engine_run` | engine | yes | no | retention of the run |
| `engine_run_key` | engine | no | no | never: a start is not repeated |
| `engine_schema_version` | engine | no | no | never: marks and versions |
| `engine_spend` | engine | points | no | open |
| `engine_step` | engine | yes | no | retention of the run |
| `engine_workflow` | engine | points | no | replaced: one row per name |
| `entitlement` | kernel | points | no | never: money history |
| `event_log` | kernel | yes | no | never: a hash chain, append only |
| `faq_faq_item` | faq | no | yes: public rows | its record's deleting |
| `fleet_demo_check` | fleet | no | no | with its demo, or a changed address |
| `fleet_fleet_customer_site` | fleet | yes | no | its record's deleting |
| `fleet_fleet_demo` | fleet | no | no | its record's deleting |
| `fleet_fleet_site_request` | fleet | yes | no | its record's deleting or erasing; retention 365 days |
| `fleet_host_report` | fleet | no | no | replaced: one row per host |
| `fleet_site_day` | fleet | no | no | retention: old days dropped |
| `heartbeat` | kernel | no | no | replaced: one row |
| `inbound_event` | kernel | yes | no | retention: body, then row |
| `job_once` | kernel | yes | no | retention: 30 days after ended |
| `job_state` | kernel | no | no | never: one row per declared job or subscription |
| `knowledge_chunk` | knowledge | yes | no | its source's deleting |
| `knowledge_chunk_fts` | knowledge | yes | no | its source's deleting |
| `knowledge_kb_source` | knowledge | yes | no | its record's deleting |
| `leads_follow_up` | leads | points | no | its lead's deleting |
| `leads_lead` | leads | yes | no | its record's deleting or erasing; retention 730 days |
| `ledger_entry` | kernel | points | no | never: money history |
| `licenses_check` | licenses | no | no | replaced by import or derive |
| `licenses_family` | licenses | no | no | replaced by import or derive |
| `licenses_finder` | licenses | no | no | replaced by import or derive |
| `licenses_item` | licenses | no | no | replaced by import or derive |
| `licenses_item_meta` | licenses | no | no | replaced by import or derive |
| `licenses_license` | licenses | no | no | never: written over by import |
| `licenses_license_meta` | licenses | no | no | replaced by import or derive |
| `licenses_sector` | licenses | no | no | never: written over by import |
| `mcp_api_grant` | mcp | points | no | open |
| `mcp_api_idempotency` | mcp | points | no | retention: by age |
| `mcp_api_request` | mcp | points | no | open |
| `mcp_key` | mcp | yes | no | open |
| `mcp_key_unpublished` | mcp | points | no | open |
| `mcp_key_used` | mcp | points | no | open |
| `notify_link_codes` | kernel | yes | no | replaced |
| `outbox` | kernel | yes | no | retention: body and recipient emptied; the row stays |
| `pack_seed` | kernel | no | no | with the sample's removal |
| `pageview_daily` | kernel | no | no | never: daily counts, no person |
| `payment_intent` | kernel | yes | no | open |
| `plan` | kernel | no | no | never: what is sold |
| `plan_purchase` | kernel | points | no | never: money history |
| `proactive_case` | server | points | no | retention: by day |
| `proposal` | kernel | yes | no | retention for the engine's own; others: open |
| `record_language` | kernel | no | no | with its record |
| `record_shape` | kernel | no | no | trigger, with its record |
| `redirects_redirects_rule` | redirects | no | yes: public rows | its record's deleting |
| `revisions` | kernel | yes | no | open |
| `roles` | kernel | no | no | never: rights, no person |
| `seo_seo_meta` | seo | no | yes: public rows | its record's deleting |
| `seo_seo_site` | seo | no | yes: public rows | its record's deleting |
| `seo_seo_tag` | seo | no | yes: public rows | its record's deleting |
| `sessions` | kernel | points | no | sign-out, access ended; cascade from users |
| `settings` | kernel | yes | part: five public groups | the owner's change of the value |
| `setup_link` | kernel | points | no | use, access ended; cascade from users |
| `shop_claim_noted` | shop | no | no | never: marks and a counter |
| `shop_order_counter` | shop | no | no | never: marks and a counter |
| `shop_order_move` | shop | no | no | the same write (trigger) |
| `shop_shop_category` | shop | no | yes: public rows | its record's deleting |
| `shop_shop_delivery_method` | shop | no | yes: public rows | its record's deleting |
| `shop_shop_order` | shop | yes | no | its record's deleting or erasing; retention 36500 days |
| `shop_shop_payment_claim` | shop | yes | no | its record's deleting |
| `shop_shop_product` | shop | no | yes: public rows | its record's deleting |
| `shop_shop_request` | shop | yes | no | its record's deleting |
| `shop_shop_settings` | shop | yes | no | its record's deleting |
| `site_composition` | site | no | yes: public rows | its record's deleting |
| `site_entitlement` | kernel | no | no | never: the history of what the site is entitled to |
| `site_modules` | kernel | no | yes: modules.json | never: one row per module |
| `site_page` | site | no | yes: public rows | its record's deleting |
| `site_post` | site | no | yes: public rows | its record's deleting |
| `sqlite_sequence` | database | no | no | never: the schema's own |
| `storage_object` | kernel | yes | no | the owner's deleting, then retention of the mark; at expiry |
| `storage_quota` | kernel | points | no | open |
| `storage_share` | kernel | points | no | retention after revoked or expired |
| `storage_variant` | kernel | yes | no | the owner's deleting, then retention of the mark; at expiry |
| `studio_studio_composition` | studio | no | no | its record's deleting |
| `subscription_bookmark` | kernel | no | no | never: one row per declared job or subscription |
| `toolshed_loan` | toolshed | yes | no | its record's deleting or erasing; retention 365 days |
| `toolshed_tool` | toolshed | no | no | its record's deleting |
| `toolshed_tool_request` | toolshed | yes | no | its record's deleting or erasing; retention 90 days |
| `translation` | kernel | no | part: of what is exported | with its record |
| `user_code` | kernel | yes | no | retention: at expiry; access ended |
| `user_roles` | kernel | points | no | cascade from users, roles; a colleague's removal |
| `users` | kernel | yes | no | open |
| `visit_daily` | kernel | no | no | never: daily counts, no person |
| `visit_daily_click` | kernel | no | no | never: daily counts, no person |
| `visit_daily_dim` | kernel | no | no | never: daily counts, no person |
| `visit_daily_flow` | kernel | no | no | never: daily counts, no person |
| `visit_daily_page` | kernel | no | no | never: daily counts, no person |
| `visit_daily_place` | kernel | no | no | never: daily counts, no person |
| `visit_daily_source` | kernel | no | no | never: daily counts, no person |
| `visit_session` | kernel | yes | no | retention: 30 days |
| `wallet` | kernel | no | no | never: money |
| `wallet_hold` | kernel | points | no | never: money history |
| `wallet_price_list` | kernel | no | no | never: money |
| `work_work_task` | work | yes | no | its record's deleting |
