-- Rangnameh R1 (#82): the `theme` settings group v1 → v2.
-- v1 stored {primary, accent, radius, scale}; v2 stores the owner's choices
-- {preset, primary, accent, type_pair, roundness, density, motion,
-- derivation_version} and derives every token at render time.
-- primary/accent become a custom brand, radius goes to the nearest roundness
-- step (sharp 2 px, soft 8 px, round 24 px; a tie goes to the less round
-- step), scale is dropped (text size is a visitor preference). The version is
-- kept, so an open settings form still saves; old revisions stay v1 and are
-- upgraded on read by `ThemeSettings::upgrade_value`, which applies the same
-- rule.
UPDATE settings
SET value = json_object(
    'preset', 'custom',
    'primary', json_extract(value, '$.primary'),
    'accent', coalesce(json_extract(value, '$.accent'), '#C8553D'),
    'type_pair', 'vazirmatn',
    'roundness', CASE
        WHEN coalesce(json_extract(value, '$.radius'), 8) <= 5 THEN 'sharp'
        WHEN coalesce(json_extract(value, '$.radius'), 8) <= 16 THEN 'soft'
        ELSE 'round'
    END,
    'density', 'comfortable',
    'motion', 'subtle',
    'derivation_version', 1
)
WHERE "group" = 'theme'
  AND json_valid(value)
  AND json_extract(value, '$.preset') IS NULL
  AND json_extract(value, '$.primary') IS NOT NULL;
