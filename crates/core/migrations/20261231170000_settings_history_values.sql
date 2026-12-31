-- #603: the settings' history keeps a value only for the fields that the
-- group's AUDIT_VALUES names, as the event log does. This brings the rows
-- already there to the same rule: who, when and which version stay, every
-- other value becomes null. The lists are those of the day this was written; a
-- group or field not in them loses its value. It cannot be undone: the
-- upgrade's own backup holds the rows as they were.
PRAGMA secure_delete = ON;

DROP TRIGGER revisions_no_update;

WITH kept (grp, fields) AS (VALUES
    ('header', '["stay"]'),
    ('layout', '["enabled"]'),
    ('theme', '["preset","primary","accent","type_pair","roundness","density","motion","heading_face","body_face","scales","palette","derivation_version"]'),
    ('ai', '["mode","pictures"]'),
    ('languages', '["base","enabled"]'),
    ('site', '["name","tagline","primary_color","show_tagline","logo_file","favicon_file"]'),
    ('chrome', '["header_variant","menu","header_cta_label","header_cta_href","footer_variant","footer_note","footer_links","footer_enamad_id","footer_enamad_code","footer_credit_hidden"]'),
    ('public_sample', '["forms_closed"]'),
    ('brain', '["name","industry","services","area","hours","tone","audience","faqs"]'),
    ('phone', '["fold_menu","action_bar","bar_book_href","bar_call_label","bar_book_label"]'),
    ('brief', '["enabled","hour","quiet_line"]'),
    ('proactive', '["lead_enabled","lead_wait_hours","booking_enabled","booking_hour","offer_enabled","offer_days","daily_max"]'),
    ('control_room', '["provision_zone"]'),
    ('task_rules', '["new_request","confirm_bookings"]')
)
UPDATE revisions
SET value = CASE
    WHEN NOT json_valid(value) THEN '{}'
    WHEN json_type(value) <> 'object' THEN '{}'
    ELSE (
        SELECT json_group_object(
            field.key,
            CASE WHEN EXISTS (
                SELECT 1 FROM kept, json_each(kept.fields) AS name
                WHERE kept.grp = revisions.entity_id AND name.value = field.key
            ) THEN json(revisions.value -> field.fullkey) END
        )
        FROM json_each(revisions.value) AS field
    )
END
WHERE entity = 'settings';

CREATE TRIGGER revisions_no_update BEFORE UPDATE ON revisions
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
