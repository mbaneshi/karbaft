import type { License } from "./schema.ts";

/**
 * A family rule. Keywords match at the start of a word; a keyword ending in "="
 * must match a whole word. `title` is tried for every family first, then `late`
 * (generic words such as «دوزی» that should lose to a specific family), then `tags`.
 * `guild_exempt` keeps guild and home-business licences out of this family.
 */
export interface FamilyRule {
  id: string;
  fa: string;
  en: string;
  title?: string[];
  late?: string[];
  tags?: string[];
  guild_exempt?: boolean;
  /** Tried only after every specific family, title and tags. */
  catch_all?: boolean;
  reason?: string;
}

export interface Assignment {
  code: string;
  family: string;
  by: "title" | "late" | "tag" | "catch-all" | "none";
  keyword: string | null;
}

export const UNCLASSIFIED = "unclassified";

/** Normalise Arabic letter forms, half-spaces, punctuation and spacing. */
export function norm(s: string): string {
  return s
    .replace(/ي/g, "ی")
    .replace(/ك/g, "ک")
    .replace(/[ئ]/g, "ی")
    .replace(/[‌‎‏¬]/g, " ")
    .replace(/[،,()\-–/.:؛]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

export function isGuild(title: string): boolean {
  const t = norm(title);
  return t.startsWith("پروانه کسب") || t.startsWith("کسب و کار خانگی");
}

function hit(text: string, keyword: string): boolean {
  const whole = keyword.endsWith("=");
  const k = norm(whole ? keyword.slice(0, -1) : keyword);
  if (!k) return false;
  return whole ? text.includes(` ${k} `) : text.includes(` ${k}`);
}

export function classify(lic: License, rules: FamilyRule[]): Assignment {
  const title = ` ${norm(lic.title)} `;
  const guild = isGuild(lic.title);
  const usable = rules.filter((r) => !(guild && r.guild_exempt));
  const specific = usable.filter((r) => !r.catch_all);
  for (const pass of ["title", "late"] as const)
    for (const r of specific)
      for (const k of r[pass] ?? []) if (hit(title, k)) return { code: lic.code, family: r.id, by: pass, keyword: k };
  const tags = new Set(lic.tags.map((t) => norm(t)));
  for (const r of specific)
    for (const k of r.tags ?? []) if (tags.has(norm(k))) return { code: lic.code, family: r.id, by: "tag", keyword: k };
  for (const r of usable.filter((r) => r.catch_all))
    for (const k of [...(r.title ?? []), ...(r.late ?? [])])
      if (hit(title, k)) return { code: lic.code, family: r.id, by: "catch-all", keyword: k };
  return { code: lic.code, family: UNCLASSIFIED, by: "none", keyword: null };
}
