"""Generates derived markdown/CSV. Do not hand-edit outputs."""
import os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
D=os.path.join(HERE,"..","data")
R=os.path.join(HERE,"..")
OUTJSON=os.path.join(HERE,"greedy_order.json")
import csv, collections, json, statistics as st

rd=lambda p:list(csv.DictReader(open(f"{D}/{p}",encoding="utf-8")))
needs=rd("needs.csv"); N={n["need_id"]:n for n in needs}
segs={s["id"]:s for s in rd("segments.csv")}; caps={c["id"]:c for c in rd("capabilities.csv")}
packs=rd("feature-packs.csv"); P={p["id"]:p for p in packs}
sc=collections.defaultdict(dict)
for r in rd("segment-needs.csv"): sc[r["need_id"]][r["segment_id"]]=r["score"]
nc=collections.defaultdict(set); cn=collections.defaultdict(set)
for r in rd("need-capabilities.csv"): nc[r["need_id"]].add(r["capability_id"]); cn[r["capability_id"]].add(r["need_id"])
pc=collections.defaultdict(list); pcn=collections.defaultdict(list)
for r in rd("pack-capabilities.csv"): pc[r["pack_id"]].append((r["capability_id"],r["source"]))
pn=collections.defaultdict(list)
for r in rd("pack-needs.csv"): pn[r["pack_id"]].append(r["need_id"])
prompts=collections.defaultdict(list)
for r in rd("need-prompts.csv"): prompts[r["need_id"]].append(r["example_fa"])
known=lambda v:int(v) if v!="?" else None
direct=[s for s in segs if s not in("IND-24","IND-25")]
W={n:sum((known(sc[n][s]) or 0) for s in direct) for n in N}; TOT=sum(W.values())
order=json.load(open(OUTJSON)); rank={c:i+1 for i,c in enumerate(order)}
# ---------- common-capabilities.md ----------
L=["# Common capabilities (قابلیت‌های مشترک)","",
"The registry has **"+str(len(caps))+" reusable capabilities** ([`data/capabilities.csv`](data/capabilities.csv)). This page answers: which are universal, which are visible by default, which need consent, which need AI at all, what Karbaft already provides (code audit, `dev` @ 94df145d, release v0.18.13), and where each sits in the proposed waves. **Universal availability ≠ default visibility**: a capability can exist for everyone yet stay hidden until relevant (see [progressive-disclosure.md](progressive-disclosure.md)).","",
"Legend — **kind**: ai (needs a model) · det (deterministic software suffices) · hybrid. **Karbaft today**: implemented · partial · proposed (design only) · absent. **Rank** = position in greedy coverage order ([capability-coverage-matrix.md](capability-coverage-matrix.md)). **Reach** = share of weighted need mass.",""]
for grp,title in [("core_ai","Core AI"),("multimodal","Multimodal"),("organisation","Personal organisation"),("intelligence","Personal intelligence"),("trust","Account and trust")]:
    L+=[f"## {title}","","| ID | Capability | Kind | Karbaft today | Needs | High-seg* | Reach % | Rank | Default | Consent | Minors | Free/paid (H) | Cx | Diff | Wave |","|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in caps.values():
        if c["group"]!=grp: continue
        ns=cn.get(c["id"],set()); reach=sum(W[n] for n in ns)/TOT*100
        hs=len({s for n in ns for s in direct if (known(sc[n][s]) or 0)>=3})
        L.append(f"| {c['id']} | {c['name_en']} ({c['name_fa']}) | {c['kind']} | {c['karbaft_status']} | {len(ns)} | {hs} | {reach:.1f} | {rank.get(c['id'],'–')} | {c['default_visibility']} | {c['needs_consent']} | {c['minors']} | {c['monetisation_hypothesis']} | {c['complexity']} | {c['differentiation']} | {c['wave']} |")
    L.append("")
L+=["\\* number of the 23 direct segments with at least one score ≥3 among the needs it serves.","",
"## Reading the table","",
"- **Universal set (hypothesis):** CAP-001 conversation, CAP-026 reminders/tasks, CAP-059 safety layer, CAP-052 notifications, CAP-010 summarisation, CAP-009 writing, CAP-023 memory (with CAP-044 control), CAP-049 redaction, CAP-040 sign-in, CAP-041/043 wallet and cost visibility. These are available to everyone.",
"- **Visible by default** only a few: chat, reminders, memory control, cost visibility. Everything else is *contextual* or *manual* to avoid overwhelming ordinary users.",
"- **Explicit consent** wherever data leaves the device or a person's own box (voice, images, documents, background agents, personal automation, check-in/location).",
"- **Minors:** `guarded` or `no` for anything with open web search, agents/automation, or image generation until CAP-050 (teen-safe mode) exists; **CAP-050 is absent today** and is a precondition for IND-01/02/23 as direct users.",
"- **Deterministic first:** many top-reach capabilities are `det` (reminders, calendar, notifications, storage, redaction, audit). The Karbaft kernel already has parts of these; the AI chat layer is the thin part (see audit rows in capabilities.csv).","",
"## Open questions","","- Which of the `proposed` capabilities (CAP-053…063) are worth a design spike before any commitment?","- Is a per-person wallet (CAP-041) a precondition for any consumer pilot, or can a pilot run on prepaid vouchers per site?","","## Sources","","Code audit in `karbaft_evidence`; coverage from [capability-coverage-matrix.md](capability-coverage-matrix.md); needs in [needs-catalog.md](needs-catalog.md)."]
open(f"{R}/common-capabilities.md","w").write("\n".join(L))
# ---------- specialized-feature-packs.md ----------
pri=lambda n:{"P0":0,"P1":1,"P2":2,"P3":3,"later":4}[N[n]["priority"].split(":")[0]]
L=["# Specialized feature packs (بسته‌های تخصصی)","",
"A **pack** is a bundle of needs, capabilities, data structures and tuned prompts that a person activates by role, interest or goal (36 packs in [`data/feature-packs.csv`](data/feature-packs.csv); membership in `pack-needs.csv` and `pack-capabilities.csv`). Packs share capabilities: a reminder engine (CAP-026) serves students, employees, parents, patients and freelancers without being rebuilt per pack. All packs are **hypotheses/proposals**; none is implemented.","",
"## Summary","","| Pack | Persian | English | Wave | Needs | Top priority | Max safety | Caps | Missing in Karbaft* |","|---|---|---|---|---|---|---|---|---|"]
for p in packs:
    ns=sorted(set(pn[p['id']]),key=pri); cs=sorted({c for c,_ in pc[p['id']]})
    miss=[c for c in cs if caps[c]['karbaft_status'] in('absent','proposed')]
    top=N[ns[0]]['priority'].split(':')[0] if ns else '–'; ms=max([int(N[n]['safety_risk']) for n in ns],default=0)
    L.append(f"| {p['id']} | {p['name_fa']} | {p['name_en']} | {p['wave']} | {len(ns)} | {top} | {ms} | {len(cs)} | {len(miss)} |")
L+=["","\\* capabilities whose Karbaft status is `absent` or `proposed`.",""]
for p in packs:
    ns=sorted(set(pn[p['id']]),key=pri); cs=sorted({c for c,_ in pc[p['id']]})
    miss=[c for c in cs if caps[c]['karbaft_status'] in('absent','proposed')]
    integ=sorted({x.strip() for n in ns for x in N[n]['required_integration'].replace(';',',').split(',') if x.strip() and x.strip().lower() not in('none','n/a','-','—')})[:8]
    ex=[prompts[n][0] for n in ns[:3] if prompts[n]]
    L+=[f"## {p['id']} — {p['name_en']} ({p['name_fa']})","",
    f"- **Target segments:** {p['target_segments'].replace(';',', ')}  ·  **Domains:** {p['primary_domains'].replace(';',', ')}  ·  **Proposed wave:** {p['wave']}",
    f"- **Supported needs ({len(ns)}):** "+("; ".join(f"{n} {N[n]['need_en'][:60]} [{N[n]['priority'].split(':')[0]}]" for n in ns[:8])+(" …" if len(ns)>8 else "") if ns else "none yet — **gap**"),
    f"- **Shared capabilities ({len(cs)}):** "+", ".join(cs[:14])+(" …" if len(cs)>14 else ""),
    f"- **Missing in Karbaft today:** "+(", ".join(f"{c} {caps[c]['name_en'][:28]} ({caps[c]['karbaft_status']})" for c in miss[:8]) if miss else "none of the listed"),
    f"- **Declared dependencies:** {p['depends_on_caps'].replace(';',', ')}",
    f"- **Integrations named by its needs** (official-API status in [iran-integrations.md](iran-integrations.md)): "+(", ".join(integ) if integ else "none"),
    f"- **Safety/privacy:** max safety {max([int(N[n]['safety_risk']) for n in ns],default=0)}/4, max privacy {max([int(N[n]['privacy_sensitivity']) for n in ns],default=0)}/4"]
    if ex: L+=["- **Sample Persian requests:**"]+[f"  - «{e}»" for e in ex]
    L.append("")
L+=["## Cross-pack observations","","- Packs with the most needs (PACK-14 personal finance, PACK-16 household, PACK-34 digital safety, PACK-36 resilience, PACK-27 personal development) are *cross-cutting* and should be treated as universal modules, not niche packs.","- Profession packs (PACK-09 programming, PACK-10 engineering, PACK-11 design, PACK-08 management) have few needs in the catalog: evidence is thin, so keep them out of early waves until validated.","- PACK-31 (small-business bridge) is the connection to Karbaft Business; see [business-personal-bridge.md](business-personal-bridge.md).","","## Deactivation and data retention (proposal)","","Deactivating a pack hides its UI and stops its automations; data the user created stays in their space until deleted (export offered); derived suggestions are dropped. Sensitive packs (PACK-21 health, PACK-35 care, PACK-17 parenting) ask again before re-activation.","","## Open questions","","- Which 5 packs ship first? See [prioritization.md](prioritization.md) and [development-waves.md](development-waves.md).","- Do needs with no pack (if any) indicate a missing pack or a universal capability?","","## Sources","","[needs-catalog.md](needs-catalog.md), [common-capabilities.md](common-capabilities.md), research [E](research/E-needs-evidence.md), [C](research/C-integrations.md)."]
open(f"{R}/specialized-feature-packs.md","w").write("\n".join(L))
print("ok")
