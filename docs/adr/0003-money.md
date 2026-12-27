# 0003 — Money · one-way

**Decision.** Amounts are integer **rial** (`i64`), always stored next to an ISO currency code (`IRR`, `AED`, `USD`…). Toman is a display unit only. Conversion uses a dated rates table; a stored amount never changes when a rate changes.
**Why.** Mixing toman and rial in a database is a classic Iranian-software disaster, and with high inflation every conversion must be reproducible at its date.
**Consequences.** A `Money { amount: i64, currency }` kernel type arrives when the first module needs money (rule of three, KERNEL.md). No floats near money.

> **Changed since (2026-12-27):** the `Money` type exists (`crates/core/src/money.rs`), and [ADR 0609](0609-money-per-site-currency.md) (accepted 2026-12-26) says how stored amounts get their currency. Not built: the dated rates table, and opening any currency but rial (#609).
