# 0003 — Money · one-way

**Decision.** Amounts are integer **rial** (`i64`), always stored next to an ISO currency code (`IRR`, `AED`, `USD`…). Toman is a display unit only. Conversion uses a dated rates table; a stored amount never changes when a rate changes.
**Why.** Mixing toman and rial in a database is a classic Iranian-software disaster, and with high inflation every conversion must be reproducible at its date.
**Consequences.** A `Money { amount: i64, currency }` kernel type arrives when the first module needs money (rule of three, KERNEL.md). No floats near money.
