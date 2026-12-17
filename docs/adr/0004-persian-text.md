# 0004 — Persian text normalization · one-way

**Decision (split).** On save, only Arabic yeh/kaf variants are fixed (ي ى → ی, ك → ک): always safe. Digits and ZWNJ are stored exactly as typed. A separate **search key** normalizes everything (digits → ASCII, ZWNJ and tatweel removed, letter variants unified) and is what search and uniqueness use.
**Why.** Dirty letters break search forever; rewriting digits or ZWNJ would silently change what users wrote (a title's ۱۴۰۵, a deliberate نیم‌فاصله).
**Consequences.** `text::normalize_on_save` and `text::search_key` in core, applied to every stored string.

**Amended by ADR 0028 (2026-12-17).** The on-save rule above is the *Persian* rule: it applies to text whose language is `fa`. Arabic and English text is stored as typed. `search_key` is unchanged.
