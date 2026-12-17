# 0028 — Language layer: text is saved by its language · one-way

**Status.** Accepted 2026-12-17 by the founder (design `docs/superpowers/specs/2026-12-17-language-layer-design.md`, approach B; first consumer `farzanica.ir`). Slice 1 (this ADR's first build) covers the save rule only; translations, URLs and wording follow in later slices.

**Context.** ADR 0004 rewrites `ي ى ك` into the Persian `ی ک` on every string the kernel saves, through `validate::normalize_strings`, for entities and for settings. That is right for Persian and wrong for anything else: Arabic text saved through either path is altered, and the original cannot be recovered. Publishing Arabic and English sites, and later other countries (#184), needs the save rule to depend on the text's language.

**Decision.**

1. **A closed list of languages in code:** `text::Lang` is `fa`, `ar` or `en`. Persian keeps ADR 0004's rule exactly; Arabic and English store text as typed. `search_key` is unchanged for every language (it is never shown, and a lossy key finds Arabic typed with either letter form).
2. **A settings group `languages`:** `base` (default `fa`) and `enabled` (extra languages; never the base, never twice). Hidden from the generated settings form (`SettingsGroup::LISTED = false`) until the dashboard has a language screen. A pack may seed it; it is applied before any other text.
3. **The language used to save is, in order:** the record's stored language, the command context's `Ctx.lang`, the site's base language. A missing or unreadable `languages` row means `fa`.
4. **A record keeps its language** in the side table `record_language (target_id, lang)` when it differs from the base: a visitor's submission from a page in another language, so a later owner edit saves by the same rule. Persian-base records have no row. The row goes when the record is deleted or erased.
5. **Not in this slice:** the translation store, public URLs, fixed wording, the dashboard translation view (spec §7.2–7.4).

**Reversal.** Nothing here is read until a site changes `base` or a command carries `Ctx.lang`; on a Persian site every save is byte-for-byte as before. To back out, leave `languages` unset. The only schema change is the additive table `record_language`. A manual binary downgrade on a migrated database is expected to fail to start (the migrator does not ignore unknown migrations); roll back by restoring the pre-upgrade backup, as `karb-ctl upgrade` does.

**Consequences.** The kernel grows (F20 raised by about 190 lines, to 26,060 after merging with the module-sections and app-mounts changes): the save rule has to know the language where saving happens. Text saved earlier as Persian stays as it was; changing a site's base language later does not rewrite old rows, and changing it is not supported once the site has content.
