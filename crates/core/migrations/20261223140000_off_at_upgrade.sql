-- Which modules were off when this site was upgraded. The rows are revoked,
-- so they entitle the site to nothing. At its next start each becomes
-- `was-here` (the module holds rows: the owner may read and export them) or
-- `off-at-upgrade`. A new site has no module rows yet, so it gets none.
INSERT INTO site_entitlement (feature, source, ref, starts_at, revoked_at)
SELECT 'module:' || module, 'grant', 'off-unchecked',
       strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
FROM site_modules
WHERE enabled = 0 AND NOT EXISTS
  (SELECT 1 FROM site_entitlement e WHERE e.feature = 'module:' || site_modules.module);
