# Karbaft growth engine and CRM — brainstorm notes (not a design)

> Status: **superseded** by FD-37, `2026-12-10-crm-v1.md` (built, #160) and the knowledge module (#163). Kept as history.
>
> Original status: **noted, not designed.** Captured 2026-12-08 at the founder's request ("just note
> it"). Next step when resumed: write the real design doc in this folder, then a plan.

## What the founder wants

Finding clients is critical for any business, Karbaft included. The founder wants a **CRM**
(one record per business, with state, follow-ups and history) that serves two purposes:

1. **Karbaft's own sales machine:** find businesses, build each one a demo site of their
   own, invite them, let them claim it, onboard them, follow up, track every step.
2. **A product capability:** every Karbaft customer gets the same CRM for their own leads
   and conversations (SMS, Bale, Instagram via the abroad bridge).

As automated as possible, run from the engine on the server, watched from an operator
dashboard.

## The flow ("your website is already built, just claim it")

discover (many sources) → one merged record per business → demo site at
`<name>.karbaft.ir` from an industry starter pack → invite with sign-in details → claim →
onboarding inside their dashboard (why a digital presence matters; a step-by-step permit
(mojavez) roadmap from sample customer 7; wire Bale and SMS; import photos with consent) → paid
modules (customer inbox, assistant, bookings, payments).

## First target

**Dental clinics and dentists, starting in Shiraz.** The founder has built sites for a dental
clinic, a surveyor and a midwife; the dental one is the template. A private lead tool
(`find-clinic`) already maps Iran's dental places from open map data; in Shiraz very few
list a website.

## Direction leaned toward (option D, to confirm in the design)

- **The CRM lives in the engine** and grows from the existing `leads` module.
- **Karbaft is its first user:** karbaft.ir is a customer space, so its CRM holds Karbaft's
  prospects. The first dentist who uses it for their own inquiries is the second user
  ("two to enter", `KERNEL.md`).
- **Lead discovery stays an outside tool** (userland), widened to ~20 sources, writing into
  the CRM through the API.
- **Plays** (trigger → steps → approval) run on the agent's changeset machinery: every
  outbound message is previewed and approved.
- Considered and not preferred: everything inside the lead tool (A: duplicates
  demo/claim/onboarding outside the engine); everything in the control room now (B: the
  control room waits until after the first paying customer).

## References the founder pointed to

- **Rasmio** (Iranian company and trade-unit registry data): lead source candidate;
  filter chips and fact-dense result cards. Check its terms before bulk use; it offers a
  3-day trial.
- **Apollo:** lead generation, scoring, sequences, deals, meetings, AI assistant, MCP.
  Marketing look: one large serif headline, a single accent, one "get a demo" action.
- **ZoomInfo GTM One:** three layers — data foundation → orchestration (plays and agents on
  the record) → surfaces ("the surface is interchangeable, the record is not"). Workspace
  pattern for plays: trigger plus numbered steps with status, a test-output log with
  timings, a properties side panel, document/flow toggle.

## Constraints to carry into the design

- Prospect data is personal data where it names a person: retention, audit on export,
  redaction before any AI call (already in the engine: H0-3/H0-4).
- karbaft.ir runs a build without the leads module; enabling it is a deliberate release step.
- Demo sites are private until claimed (unlisted, not indexed, marked as a Karbaft demo,
  removed after ~30 days unclaimed) so they never pass as the business's own site.
- Use only public business facts before consent; respect each source's terms and
  `robots.txt`; automate only open or permitted sources.
- First contact by Bale, phone or in person; no unsolicited bulk marketing SMS.
- Charging customers waits for the H0 exit test and the founder's business licence.

## Open questions

- Which licence the founder means and what it unblocks (payments, e-invoicing, trust seal).
- Server roles: one `host` for customer sites, an older `host` emptied gradually onto ground, the
  small server for engine work and drills (proposed, not confirmed).
