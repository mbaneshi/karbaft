"""Generates derived markdown/CSV. Do not hand-edit outputs."""
import os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
D=os.path.join(HERE,"..","data")
R=os.path.join(HERE,"..")
OUTJSON=os.path.join(HERE,"greedy_order.json")
import csv, collections

rd=lambda p:list(csv.DictReader(open(f"{D}/{p}",encoding="utf-8")))
needs={n["need_id"]:n for n in rd("needs.csv")}; caps={c["id"]:c for c in rd("capabilities.csv")}
ps=rd("prioritization-segments.csv"); pcap=rd("prioritization-capabilities.csv")
L=["# Prioritization (اولویت‌بندی)","",
"Two rankings, both **transparent and fragile by design**: segments (who first) and capabilities (what first). Neither decides anything: per the business roadmap's own rule, *rank with it, don't decide with it*; if a rank flips when one input moves by ±1, treat it as a tie.","",
"## 1. Segment ranking","",
"**Inputs.** Data-driven from the catalog: breadth of highly important needs (score ≥3), frequency × pain, retention potential, reuse of shared capabilities, evidence mix (A–D), risk (privacy/safety, negative), gap to what Karbaft has today (negative). **Manual 1–5 hypotheses** (no data exists): population, AI-use propensity, reachability (acquisition difficulty), willingness to pay — informed by research A (e.g. ISPA: AI use 54.2% age 15–29, 16.1% age 50+; graduates >50%, below diploma 11.3%; provincial centres 43.7% vs villages 12.4% [SECONDARY]) but not derived from it.","",
"**Base weights:** willingness-to-pay .14, reachability .12, AI propensity .10, retention .10, frequency×pain .09, population .08, reuse .08, breadth .08, risk −.08, gap −.07, evidence .06.","",
"| Rank | Segment | Name | High needs | Score | Top-3 in sensitivity | Median rank |","|---|---|---|---|---|---|---|"]
for r in ps: L.append(f"| {r['rank_base']} | {r['segment_id']} | {r['name_en']} | {r['n_high_needs']} | {float(r['score']):.3f} | {float(r['top3_share_in_sensitivity'])*100:.0f}% | {r['median_rank']} |")
L+=["","Full inputs per segment: [`data/prioritization-segments.csv`](data/prioritization-segments.csv).","",
"### Sensitivity analysis","",
"3,000 random weight vectors (each weight × U(0.5, 1.5), renormalised):",
"- **IND-12 (creators and online sellers)** is in the top 3 in 100% of draws and first in ≈93%.","- **IND-05 (migration and study abroad)** is in the top 3 in ≈82%.","- **IND-17 parents, IND-08 owners, IND-02 Konkur, IND-03 undergrads, IND-22 lifestyle** are in the top 3 in 14–30% of draws — **effectively a tie** for places 3–7.",
"- **Dropping willingness-to-pay** changes the top 3 to IND-03, IND-12, IND-22: the two leaders depend on our WTP hypotheses (4/5 for both).",
"- The weakest segments (IND-20 retired, IND-15 farmers, IND-14 tradespeople, IND-19 caregivers) are low in every draw — but this is partly *because* AI propensity and reachability are low *today*, which says little about their need.","",
"**What this does and does not say.** The model says: *under our current hypotheses*, creators/sellers and migration applicants are the most attractive first audiences, and the rest of the top is undecided. It does **not** say there is demand; evidence confidence is mostly C/D. IND-12 also overlaps the **Karbaft Business** shop module (a bridge, not a pure consumer audience) and IND-05 faces sanctions and regulatory friction (research D). Treat both as **candidates to validate**, not a decision.","",
"### Answers to the brief's questions (all conditional on the above)","",
"| Question | Candidate answer | Basis | Confidence |","|---|---|---|---|",
"| Best initial segment | IND-12 creators/sellers, then IND-05 | robust in sensitivity; WTP/reach hypotheses | low–medium |",
"| Best three | IND-12, IND-05 + one of IND-17 / IND-08 / IND-03 / IND-02 (tie) | rank frequencies | low |",
"| Best for revenue | IND-12, IND-05, IND-08 | highest WTP hypothesis (4–5) | low |",
"| Best for organic growth | IND-12 (existing Instagram/Bale seller networks; research A: messenger MAU Rubika 55.5M, Eitaa 40.4M, Bale 28.7M [VERIFIED via Zoomit]) and IND-03 (students share tools) | inference | low |",
"| Best for retention | IND-01 / IND-02 (study cycles) by the data proxy, but both are seasonal and mostly minors; IND-13, IND-04, IND-19 follow | retention column | low |",
"| Best for differentiation | IND-05 (a pipeline of documents/tests/deadlines under sanctions friction), IND-12 (shared with Business) | inference | low |",
"| Best for low-cost operation | no clear winner: the share of AI-only capabilities among a segment's high needs ranges only 27–33%, so cost does not discriminate segments; it depends on usage per person | computed proxy | medium (that it does not discriminate) |",
"| Postpone | IND-20, IND-15, IND-14, IND-19 (low AI propensity/reach today; voice-first and offline needs are real but unmeasured); IND-23/IND-25 minors until CAP-050 and legal review; IND-01 until minors path exists | rank + safety | medium |","",
"### General-purpose assistant vs focused audience","",
"- **Broad first** matches what everyone already does with ChatGPT-by-VPN (≈90% of Iranian AI users per IRNA-based secondary report; ISPA: 32.3% of people 15+ use AI, Sept 2025) and competes head-on with resellers (GapGPT, Hooshang; research B) on the same upstream models, with no differentiation except price and rial payments.",
"- **Focused first** lets us build deep workflows and gather real usage and evidence for one audience, at the cost of a smaller initial market and a risk that the audience is wrong.",
"- **Proposal:** a *universal trust-and-utility core* (reminders, notes, Jalali reference, safe chat, memory control, outage-ready shell) used by a **focused first audience** with 2–3 packs. The universal core is segment-independent (its three most-reached capabilities — reminders, chat, safety layer — each reach 38–45% of weighted need mass), so the audience choice can be corrected later without rewriting it.","",
"## 2. Capability priority","",
"`priority index = weighted reach % × mean pain / effort` (S=1, M=2, L=4, XL=8). Effort is a relative size, **not weeks**; dependencies still override score (a capability is not built before its prerequisites).","",
"| # | Capability | Kind | Karbaft today | Complexity | Needs | Reach % | Pain | Index |","|---|---|---|---|---|---|---|---|---|"]
for i,r in enumerate(pcap[:25],1): L.append(f"| {i} | {r['capability_id']} {r['name_en']} | {r['kind']} | {r['karbaft_status']} | {r['complexity']} | {r['needs_served']} | {r['weighted_reach_pct']} | {r['avg_pain']} | {r['priority_index']} |")
L+=["","Full list: [`data/prioritization-capabilities.csv`](data/prioritization-capabilities.csv).","",
"### Smallest useful universal feature set (proposal)","",
"Capabilities that are both high-reach and either cheap or already partly in Karbaft: CAP-001 conversation (+ CAP-002 streaming, CAP-003 cancel), CAP-004 Persian handling, CAP-026 reminders/tasks, CAP-027 Jalali calendar + CAP-060 reference data, CAP-025 notes, CAP-052 channels, CAP-059 safety layer, CAP-049 redaction (extended), CAP-023 memory with CAP-044 control, CAP-041/043 per-person wallet and cost visibility, CAP-051 offline/low-bandwidth shell, CAP-040 sign-in. Roughly 15 capabilities; about half are deterministic software.","",
"### Expensive or deferred","",
"- **Expensive with limited early value:** CAP-013 natural voice conversation (XL), CAP-020 video understanding (XL), CAP-015 image generation, CAP-037 agents with approval (XL), CAP-039 personal automation.",
"- **Needs a Persian-quality spike first (no measurement exists):** CAP-011/012 voice, CAP-017 OCR/handwriting, CAP-014 image understanding.",
"- **Postpone indefinitely (until a validated need):** CAP-020 video understanding; image generation as a differentiator.","",
"## Open questions","",
"- Do we replace the four manual hypotheses with survey data before ranking segments further? See [validation-plan.md](validation-plan.md).",
"- Should IND-12 count as a consumer segment or as the first bridge to Karbaft Business?",
"- Is a seasonal segment (IND-02) a good *first* audience despite excellent retention-while-active?","",
"## Sources","","[methodology.md](methodology.md); research [A](research/A-demographics.md), [B](research/B-competitors-tech.md), [D](research/D-legal-trust.md); data files above."]
open(f"{R}/prioritization.md","w").write("\n".join(L))

# development-waves
p0=[n for n in needs.values() if n["priority"].startswith("P0")]
p1=[n for n in needs.values() if n["priority"].startswith("P1")]
W=["# Development waves (موج‌های توسعه)","",
"Follows the business roadmap's rule: **a wave is done only when real individuals repeatedly benefit** (the business matrix: done only when a real business of that archetype is live). The brief's sequence is evaluated against the data and a re-ordering is **proposed**; nothing here starts any initiative that is on hold (#344 personal-assistant idea, #380 proposal and #381 vision, all on hold until the founder settles UI, AI and rebranding; FD-42 order of work).","",
"## The brief's sequence, challenged","",
"| Brief wave | Verdict | Why |","|---|---|---|",
"| 0 Universal AI conversation and identity | **Insufficient alone** | The P0 needs are mostly trust and daily utility (memory control, cost caps, honest uncertainty, Jalali reference, reminders, outage mode), not chat alone. Chat is the commodity; trust + utility is the product. |",
"| 1 Personalization and everyday tools | **Merge into 0/1** | Reminders/tasks/notes are the retention engine and the most-reached capability (CAP-026, 44.6% reach); personalization needs memory first. |",
"| 2 First specialized packs | **Keep, but after one validated audience** | Pack choice depends on the focused segment (see prioritization). |",
"| 3 Persistent knowledge and memory | **Pull forward** | NEED-001/002 (persistent context and its control) are P0 and the main differentiator against ChatGPT-by-VPN. A memory *v1* belongs in wave 1. |",
"| 4 Proactive assistance and automation | **Keep, gated** | Needs engine roles and the safe-tools questions #234 (which commands may never be agent tools) and #235 (risk tier R3 and read/write roles), currently open. |",
"| 5 Personal applications | **Keep late** | Highest safety and complexity; evidence is D-grade. |",
"| 6 Personal digital environment | **Keep late / vision** | #381 vision; not a delivery target yet. |",
"| 7 Individual–business connections | **Option to pull forward for IND-12** | If creators/sellers are the first audience, the bridge to the shop module is the product, not an add-on. |","",
"## Proposed waves","",
"```mermaid\nflowchart LR\n  S[Spikes: Persian quality, cost, legal] --> W0[W0 Trust+utility core, ~100 invited]\n  W0 --> W1[W1 Memory v1, documents, notes, 2-3 packs]\n  W1 --> W2[W2 Focused packs + voice/image after spikes]\n  W2 --> W3[W3 Proactive: briefing, recurring tasks]\n  W3 --> W4[W4 Agents with approval, automation]\n  W2 --> WB[WB Bridge to Karbaft Business]\n  W4 --> W5[W5 Personal apps]\n  W5 --> W6[W6 Personal environment]\n```","",
"| Wave | Target individuals | Needs addressed | Included | Excluded | Dependencies | Real-world validation | Success metrics (proposed) | Expected learning | Exit criteria |","|---|---|---|---|---|---|---|---|---|---|",
"| **S Spikes** (no product) | none | – | Persian quality benchmark on 50–100 real prompts; measured token cost per conversation; resale-terms check; lawyer review; ISPA primary data | any build | founder go | 10–20 interviews | – | which model/provider is good enough; true cost | go/no-go on W0 scope |",
"| **W0 Trust + utility core** | ≤100 invited, 1 focused segment + friends-and-family | P0 set below | chat with streaming/cancel, Persian register, safety layer, reminders/tasks/notes, Jalali calendar + reference data, memory v1 + 'what you know about me', cost visibility + caps in toman, per-person wallet, phone sign-in, extended redaction, offline-capable shell | voice, images, agents, automation, web search, packs | per-person identity/wallet design (#446 member tool run, blocked), kernel-budget decision | diary study + usage logs | time to first useful outcome; D7 retention (#380 proposes >25%); weekly useful tasks | do people return for reminders or for chat? | D7 and cost per active user within a pre-agreed range |",
"| **W1 Personal context** | same, + 300–1,000 | P1 set | documents + OCR (after spike), notes, goals/habits, 2–3 packs of the focused audience, notifications on Bale/SMS | proactive actions | W0 | pack-activation experiments | pack activation rate; repeat workflow use | which packs earn repeat use | ≥1 pack with repeated weekly use |",
"| **W2 Specialised packs + senses** | broader | P1/P2 | up to 5 packs, voice and image *only if* spikes pass | agent actions | W1; data-policy decision on #359 vs #575 | WTP experiments | paid conversion; cost per active user | what people pay for | unit economics positive on paying cohort |",
"| **W3 Proactive** | engaged users | P2 | daily briefing, recurring tasks, suggestions | external side effects | memory control proven; permission model (CAP-047) | trust surveys | opt-in rate; complaint rate | tolerance for proactivity | no trust incidents |",
"| **W4 Agents + automation** | power users | P2/P3 | personal agents with approval, rules | irreversible actions | #234, #235 resolved; audit + kill switch | red-team | task success; approval rate | where agents are trusted | safe approval flows in production use |",
"| **WB Bridge** | IND-12/IND-08 first | bridge needs | consent-based exchange with a Karbaft Business site | – | Business shop module; shared identity decision | pilot with real shops | orders via assistant | whether personal↔business is a wedge | pilot shops live |",
"| **W5–W6** | later | D-grade | app builder; personal environment | – | all above | – | – | – | out of scope for now |","",
"## P0 needs (18) — the wave-0 backbone","","| Need | English | Conf | Safety | Capabilities |","|---|---|---|---|---|"]
for n in sorted(p0,key=lambda x:x["need_id"]): W.append(f"| {n['need_id']} | {n['need_en'][:90]} | {n['confidence'][0]} | {n['safety_risk']} | {n['caps'].replace(';',', ')} |")
W+=["","Note duplicates: NEED-002/218/333 (memory control) and NEED-003/338 (Persian register) are the same need written by different drafters ([`data/need-duplicates.csv`](data/need-duplicates.csv)); so the P0 backbone is about **15 distinct needs**.","",
"## What blocks W0 today (from the code audit)","",
"- No consumer chat surface; no streaming/cancel; message content is a plain string (no attachments).",
"- Wallet is per site (`CHECK (id = 1)`); #446 (member tool run with per-end-user wallet) is blocked and cannot be specified yet.",
"- End-user cookie does not open `/v1`; auth path for individuals is new.",
"- ADR 0020: one process and SQLite per business; a shared multi-tenant process was rejected. At ≈32–35 MB idle RSS per instance, 40 instances fit a 4-core/8 GB VPS (ADR ceiling); a one-site-per-person pilot of ≤100 fits; 10,000 resident instances would not.",
"- Kernel is at 26,724 of a 26,750-line budget; any kernel change needs the founder's `core-change` label (FD-50). Likely answer: a module/crate outside the kernel (proposal).","",
"## Open questions","","- Which single focused audience do we pilot with? (validation first)","- Is a ≤100-user pilot on one-site-per-person acceptable, as a measurement tool only?","- Who owns the Persian-quality spike and with which provider budget (AvalAI wallet cap 500,000 toman from FD-34)?","","## Sources","","[prioritization.md](prioritization.md), [common-capabilities.md](common-capabilities.md), issues in [related-issues.md](related-issues.md), code audit in capabilities.csv."]
open(f"{R}/development-waves.md","w").write("\n".join(W))
print("ok",len(p0),len(p1))
