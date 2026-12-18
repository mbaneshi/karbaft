# `data/platform/`: platform architecture registries (v0)

**Status:** draft, part of #520 (opportunity program tracking). Planning data only: no code reads these files, and nothing here is a claim that a module is available (FD-47).
**Spec:** [`docs/architecture/2026-12-18-universal-module-architecture.md`](../../docs/architecture/2026-12-18-universal-module-architecture.md).
**Related:** [`data/business/README.md`](../business/README.md) for id prefixes, status scales and how records join; `data/business/features.csv` for `feat:` ids; `docs/roadmap/matrix.csv` for `cap:` ids; `docs/roadmap/integrations.csv` for integration ids; `data/business/pricing/units.csv` for `prod:` ids.

CSV is UTF-8, every field quoted (`QUOTE_ALL`). The generator lives outside the repo; edit by hand from now on.

## Files of the module architecture

| File | One row per | Key columns |
|---|---|---|
| `module-families.csv` | module family (24 from the founder's taxonomy + 5 found in the repository) | `id` (`mfam:`), `number`, `existing_modules` |
| `modules.csv` | module or submodule (existing, designed, planned, proposed) | `id` (`mod:<crate id>`; submodules `mod:<parent>.<name>`), `family`, `status`, `box`, `owns_entities`, `depends_on`, `provides_caps` (`cap:`), `features` (`feat:`), `tiers`, `product` (`prod:`), `evidence` |
| `shared-services.csv` | kernel or platform service a module uses | `id` (`svc:`), `status`, `lives_in`, `evidence` |
| `entity-ownership.csv` | entity type or kernel table group | `owning_module`, `readers`, `writers_via_commands`, `personal_data`, `retention` |
| `module-dependencies.csv` | dependency edge | `from`, `to`, `kind`, `status`, `evidence` |
| `module-workflows.csv` | step of a cross-module workflow | `wf` (`wf:`; includes every `wf:` id the content plan uses), `step`, `module`, `role` (start, step, end), `commands`, `events` |
| `module-maturity.csv` | module × maturity level | `level` L0–L6, `tiers` (T0–T8), `status` (`n/a` where a level does not apply) |
| `specialist-modules.csv` | specialist need | `answer` (general module, pack configuration, specialist module, excluded), `regulatory_note` |
| `compositions.csv` | solution (every `sol:` id used in `data/` and `docs/`) | `modules_available`, `modules_needed`, `packs`, `geography`, `business_model` |
| `module-commercial.csv` | module → products | `products`, `pricing_unit`, `tiers`, `entitlements` (`ent:` ids proposed here) |
| `module-integrations.csv` | module → integrations | `integrations` (ids from `docs/roadmap/integrations.csv`), `kind` (ADR 0023) |
| `module-permissions.csv` | command | `permission`, `autonomy` (auto, ask, never), `approval`, `visitor`; `exists` rows are read from the code |

## Status labels

`exists` (code and tests) · `partial` · `designed` (spec) · `planned` (issue) · `proposed` (new here) · `excluded`. In `compositions.csv`, `exists (pack)` means a pack in `packs/` composes the available modules today.

## New id prefixes

| Prefix | Record | Note |
|---|---|---|
| `mod:` | module | the crate id for existing modules (`mod:crm`); `mod:site` is the module built into the kernel |
| `mfam:` | module family | `fam:` is taken by licence families |
| `svc:` | shared platform service | kernel or platform, not a module |
| `ent:` | entitlement | from the commercial ontology; the ids here are proposals for #200 (feature gates and tiers) |

## Other folders

`agentic/` and `org/` hold registries of sibling workstreams (agent tools; organisation model). They have their own READMEs where present. `agentic/tools.csv` names a proposed `mod:content`; this folder calls the same module `mod:content-engine`, to be reconciled.
