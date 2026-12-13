import { PortalPage, PortalRow, type Issuer, type License } from "./schema.ts";

const clean = (s: string) => s.replace(/\s+/g, " ").trim();

/** Tags arrive as one string separated by Persian or Latin commas. */
export function splitTags(raw: string | null | undefined): string[] {
  if (!raw) return [];
  const seen = new Set<string>();
  for (const part of raw.split(/[،,]/)) {
    const t = clean(part);
    if (t) seen.add(t);
  }
  return [...seen];
}

export function toLicense(row: PortalRow): License {
  const issuers: Issuer[] = [];
  const pairs: [string | null | undefined, string | null | undefined][] = [
    [row.FirstOrganizationCode, row.FirstOrganizationName],
    [row.SecondOrganizationCode, row.SecondOrganizationName],
    [row.ThirdOrganizationCode, row.ThirdOrganizationName],
  ];
  for (const [code, name] of pairs) {
    if (code && name) issuers.push({ code: clean(code), name: clean(name) });
  }
  return {
    code: clean(row.Code),
    portal_id: clean(row.Id),
    title: clean(row.Title),
    tags: splitTags(row.Tags),
    issuers,
    announcement: String(row.isAnnouncement ?? "0") === "1",
  };
}

export interface Catalogue {
  reported_total: number;
  licenses: License[];
  duplicates: number;
  invalid: number;
}

/** Parse the raw page stream (one JSON page per line) into a sorted, de-duplicated catalogue. */
export function buildCatalogue(lines: string[]): Catalogue {
  let reported_total = -1;
  let duplicates = 0;
  let invalid = 0;
  const byCode = new Map<string, License>();
  for (const line of lines) {
    if (!line.trim()) continue;
    const page = PortalPage.parse(JSON.parse(line));
    if (reported_total === -1) reported_total = page.total;
    else if (page.total !== reported_total)
      throw new Error(`total changed mid-fetch: ${reported_total} → ${page.total}`);
    for (const raw of page.data) {
      const parsed = PortalRow.safeParse(raw);
      if (!parsed.success) {
        invalid++;
        continue;
      }
      const lic = toLicense(parsed.data);
      if (byCode.has(lic.code)) duplicates++;
      else byCode.set(lic.code, lic);
    }
  }
  if (reported_total === -1) throw new Error("no pages in input");
  const licenses = [...byCode.values()].sort((a, b) => a.code.localeCompare(b.code));
  return { reported_total, licenses, duplicates, invalid };
}

export interface Diff {
  added: string[];
  removed: string[];
  retitled: string[];
}

export function diffCatalogues(before: License[], after: License[]): Diff {
  const old = new Map(before.map((l) => [l.code, l]));
  const now = new Map(after.map((l) => [l.code, l]));
  return {
    added: after.filter((l) => !old.has(l.code)).map((l) => l.code),
    removed: before.filter((l) => !now.has(l.code)).map((l) => l.code),
    retitled: after.filter((l) => old.has(l.code) && old.get(l.code)!.title !== l.title).map((l) => l.code),
  };
}

export function toJsonl(licenses: License[]): string {
  return licenses.map((l) => JSON.stringify(l)).join("\n") + "\n";
}

export function fromJsonl(text: string): License[] {
  return text.split("\n").filter((l) => l.trim()).map((l) => JSON.parse(l) as License);
}
