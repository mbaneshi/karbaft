import { domainOf, nameKey } from "./normalize.ts";
import type { BusinessRow } from "./schema.ts";

export type MatchReason = "phone" | "domain" | "name_city";

export interface PossibleDuplicate {
  reason: MatchReason;
  key: string;
  source_refs: string[];
}

export interface DedupeResult {
  rows: BusinessRow[];
  /** Same stable source id seen again: dropped, listed here. */
  certain: { source_ref: string; count: number }[];
  /** Shared phone / domain / name+city: flagged for a human, never merged. */
  possible: PossibleDuplicate[];
}

/** The dedupe keys for one row, per the CRM v1 rule. */
export function dedupeKeys(row: BusinessRow): { certain: string; possible: { reason: MatchReason; key: string }[] } {
  const possible: { reason: MatchReason; key: string }[] = [];
  if (row.phone) possible.push({ reason: "phone", key: row.phone });
  const domain = row.website ? domainOf(row.website) : "";
  if (domain) possible.push({ reason: "domain", key: domain });
  const nk = nameKey(row.name);
  if (nk && row.city) possible.push({ reason: "name_city", key: `${nk}@${row.city}` });
  return { certain: row.source_ref, possible };
}

export function dedupe(input: BusinessRow[]): DedupeResult {
  const seen = new Map<string, number>();
  const rows: BusinessRow[] = [];
  for (const row of input) {
    const n = seen.get(row.source_ref) ?? 0;
    seen.set(row.source_ref, n + 1);
    if (n === 0) rows.push(row);
  }
  const certain = [...seen].filter(([, c]) => c > 1).map(([source_ref, c]) => ({ source_ref, count: c }));

  const groups = new Map<string, { reason: MatchReason; key: string; refs: string[] }>();
  for (const row of rows) {
    for (const k of dedupeKeys(row).possible) {
      const id = `${k.reason}\u0000${k.key}`;
      const g = groups.get(id) ?? { reason: k.reason, key: k.key, refs: [] };
      g.refs.push(row.source_ref);
      groups.set(id, g);
    }
  }
  const possible = [...groups.values()]
    .filter((g) => g.refs.length > 1)
    .map((g) => ({ reason: g.reason, key: g.key, source_refs: g.refs }));
  return { rows, certain, possible };
}
