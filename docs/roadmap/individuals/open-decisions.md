# Open decisions (تصمیم‌های باز)

Decisions that need the founder (or a lawyer) before scope, brand, architecture or roadmap can be chosen. **Nothing here is decided.** Proposals in other documents are labelled as such.

## A. For the founder

| # | Decision | Why it matters | Evidence / where discussed |
|---|---|---|---|
| D1 | Build a consumer personal assistant at all, or stay with business owners (FD-42 order; #380/#381 on hold)? | Everything else depends on it | [prioritization.md](prioritization.md), [development-waves.md](development-waves.md) |
| D2 | **Focused first audience** (candidates: creators/sellers IND-12, migration IND-05; tie: parents, owners, undergrads, Konkur) | Shapes packs, channels, pricing | Sensitivity analysis; depends on 4 manual hypotheses |
| D3 | **Brand for individuals** (Karbaft, Houshkar or new) | #380 vs 2026-12-11 brand architecture vs #427 | [related-issues.md](related-issues.md) |
| D4 | **Data policy for voice, photos, documents**: online via AvalAI (#359) vs local-only (#575), by data category | Defines the privacy promise and whether a local model is mandatory | [privacy-and-safety.md](privacy-and-safety.md) |
| D5 | **Free tier**: yes/no, cap, abuse controls | Cost and fraud exposure; wallet free mode is unsafe as public default | [monetization.md](monetization.md) |
| D6 | **Pricing model**: prepaid wallet vs subscription vs hybrid (FD-37: final prices are the founder's) | Plans are one-off purchases today; no auto-renew | [monetization.md](monetization.md) |
| D7 | **Architecture direction**: module / sibling app / separate product / hybrid; instance-per-person vs shared store | Kernel budget 26,724/26,750 lines; ADR 0020 rejected shared multi-tenant process | [development-waves.md](development-waves.md) |
| D8 | **Channels**: PWA first, Bale, Android (Bazaar/Myket), iOS route | Reach and trust differ widely (research A: Bale 28.7 M MAU, VPN use 74.4%) | [iran-market-research.md](iran-market-research.md) |
| D9 | Budget for the **Persian-quality and cost spikes** (AvalAI wallet cap today 500,000 toman, FD-34) | Gate before any build | [validation-plan.md](validation-plan.md) |
| D10 | Whether the minors path (IND-01/02/23) is in or out of the first release | Needs CAP-050 and legal review | [privacy-and-safety.md](privacy-and-safety.md) |
| D11 | Pull the **business bridge** forward for creators/sellers? | Turns the shop module into the first consumer wedge | [business-personal-bridge.md](business-personal-bridge.md) |

## B. For a qualified Iranian lawyer

1. Application of E-Commerce Law Arts. 58–60 (sensitive data, consent) to an AI assistant, including health and religion data.
2. Licences or registrations (CRA, ICT ministry, Ershad, Supreme Council of Cyberspace); what Enamad and Shaparak require.
3. Localisation duties and lawful-access/retention duties (Penal Code Arts. 760–761).
4. Consent and parental controls for minors.
5. Limits on medical, legal, financial, religious and political answers; advertising rules for medical/legal services.
6. Sanctions exposure of any foreign model or service (OFAC GL D-2 applicability to generative-AI APIs unverified).
7. Current status of the personal-data bill and the users-protection bill.

## C. Technical unknowns that only measurement answers

- Persian quality of candidate models (chat, ASR, OCR, handwriting); local-model feasibility and hardware.
- Real cost per conversation and per active user (only dental-clinic data exists: 37.5–80 toman/message on gpt-4o-mini).
- Behaviour under filtering and shutdown (AvalAI latency/availability not recorded).
- Resource use of one-site-per-person at ≥1,000 users (RAM measured only without AI chat load).
- Reliability and cost of SMS sign-in (Kavenegar tariff NOT FOUND; smsgate gateway offline; OTP delivery rate NOT MEASURED).

## Open questions

- In which order should D1–D4 be taken? (suggested: D1, D3, D4, D2)
- Which decisions can be delegated to the validation program, and which are values-level calls?

## Sources

[related-issues.md](related-issues.md), [privacy-and-safety.md](privacy-and-safety.md), research [D](research/D-legal-trust.md).
