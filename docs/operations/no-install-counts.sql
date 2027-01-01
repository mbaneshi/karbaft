-- Two counts before the set of the "no" goes onto a real site. Read only: it
-- writes nothing and prints numbers, no name, number or text of anybody.
--   sqlite3 -readonly <the site's database> < no-install-counts.sql
.timeout 5000
.mode list
.headers off
PRAGMA query_only = ON;

-- 1. Records nobody can go by: each holds every client's messages.
WITH r AS (
  SELECT 'business' AS kind, data FROM crm_crm_business
  UNION ALL SELECT 'contact', data FROM crm_crm_contact),
j AS (
  SELECT kind, CASE
    WHEN NOT json_valid(data) THEN 'no JSON'
    WHEN json_type(data) <> 'object' THEN 'no record'
    WHEN EXISTS (SELECT 1 FROM json_each(data)
                 WHERE key IN ('do_not_contact', 'business', 'phone', 'bale_id', 'offers_ok')
                 GROUP BY key HAVING COUNT(*) > 1) THEN 'said twice'
    END AS why FROM r)
SELECT '1. unreadable, ' || k.kind || ': ' || (SELECT COUNT(*) FROM j WHERE j.kind = k.kind AND why IS NOT NULL)
    || ' (no JSON ' || (SELECT COUNT(*) FROM j WHERE j.kind = k.kind AND why = 'no JSON')
    || ', no record ' || (SELECT COUNT(*) FROM j WHERE j.kind = k.kind AND why = 'no record')
    || ', said twice ' || (SELECT COUNT(*) FROM j WHERE j.kind = k.kind AND why = 'said twice') || ')'
FROM (SELECT 'business' AS kind UNION ALL SELECT 'contact') k;

-- 2. A "no" that is anything but true, false, 1, 0 and null: it closes now.
WITH r AS (
  SELECT 'business' AS kind, data FROM crm_crm_business
  UNION ALL SELECT 'contact', data FROM crm_crm_contact),
v AS (
  SELECT kind, CASE WHEN json_valid(data) THEN json_type(data, '$.do_not_contact') END AS t,
         CASE WHEN json_valid(data) THEN json_extract(data, '$.do_not_contact') END AS x FROM r),
o AS (
  SELECT kind, t, x FROM v
  WHERE t NOT IN ('true', 'false', 'null') AND NOT (t = 'integer' AND x IN (0, 1)))
SELECT '2. odd no, ' || k.kind || ': ' || (SELECT COUNT(*) FROM o WHERE o.kind = k.kind)
    || ' (of these words that may mean "no objection", as false, 0, no, empty: '
    || (SELECT COUNT(*) FROM o WHERE o.kind = k.kind AND t = 'text'
        AND lower(trim(x)) IN ('false', '0', 'no', 'off', 'n', 'f', '', 'null', 'خیر', 'نه')) || ')'
FROM (SELECT 'business' AS kind UNION ALL SELECT 'contact') k;
