# Principles

The rules every module, plugin and contributor follows. Each one is backed by a decision record in [`docs/adr/`](docs/adr/).

1. **The data definition is the source of truth.** A setting or content type is one Rust struct; its schema, dashboard form, API and validation are generated from it. ([0007](docs/adr/0007-api-contract.md), [0010](docs/adr/0010-custom-fields.md))
2. **Every change is recorded, and history is never edited.** One append-only, hash-chained event log with before and after. ([0005](docs/adr/0005-event-log.md))
3. **Access is closed by default.** Every action is a typed Command that passes a Policy check, whether a person or an AI agent runs it. ([0006](docs/adr/0006-commands.md))
4. **Iran first.** It builds and runs with no international internet: Iranian providers behind adapters, vendored assets, offline upgrades. ([0012](docs/adr/0012-migrations-and-versions.md))
5. **Localization is display only.** Stored data is UTC, ISO dates, integer rial with a currency code, and cleaned Persian letters; Jalali, toman and Persian digits appear only on screen. ([0002](docs/adr/0002-time.md), [0003](docs/adr/0003-money.md), [0004](docs/adr/0004-persian-text.md))
6. **Modules talk only through contracts.** They extend the kernel and never modify it; events and Commands connect them. The kernel gives mechanisms and modules give meaning, and every concept has one owner and one name. ([0009](docs/adr/0009-modules-extend-kernel.md))
7. **The data belongs to the customer** and can always be exported in full. ([0017](docs/adr/0017-export.md))
8. **The agent is an operator, not a feature.** It uses the same Commands, permissions and history as a person, within an autonomy level per Command. ([0016](docs/adr/0016-agent-operator.md))

Decide one-way doors early and two-way doors late. A one-way decision lives in stored data or the public API; a two-way decision sits behind an interface and can wait.
