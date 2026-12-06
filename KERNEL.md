# Kernel ledger

The kernel is the small, stable core that every site, plugin and business package builds on. It knows nothing about any one industry.

It is not designed upfront. It is extracted from real use.

**Two levels, kept apart.** The owner's content sites (wave 0) decide what belongs in the generic **CMS core**. They are all the same kind of consumer, so they can't justify **business-kernel** primitives such as money, invoices or bookings. Those wait for real businesses in later waves (A1–A7).

## Rules

- **Rule of three.** A capability is admitted only when at least three real consumers need it. Until then it lives outside the kernel.
- **One line of justification.** Each admitted primitive states what it does and why it belongs in the kernel rather than in a plugin. If that line can't be written, it isn't kernel.
- **Never break the ABI.** The public API (`/v1/...`) and event schemas change only through versioning and deprecation.
- **Size alarm.** More than about 15 primitives means application logic is leaking in.

## Admitted

| Primitive | What it does | Why it's kernel | Consumers | Admitted |
|---|---|---|---|---|

## Proposed

| Primitive | What it does | Needed by | Notes |
|---|---|---|---|
