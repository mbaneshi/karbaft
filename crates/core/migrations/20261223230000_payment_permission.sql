-- Recording and voiding a CRM payment has a permission of its own. Every
-- role that may change opportunities keeps both.
UPDATE roles SET perms = json_insert(perms, '$[#]', 'crm_payment:write')
WHERE EXISTS (SELECT 1 FROM json_each(roles.perms)
              WHERE value IN ('crm_opportunity:write', 'crm_opportunity:*'))
  AND NOT EXISTS (SELECT 1 FROM json_each(roles.perms)
                  WHERE value IN ('crm_payment:write', 'crm_payment:*', '*:*'));
