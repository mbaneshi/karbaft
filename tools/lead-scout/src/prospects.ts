import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { parseCsv } from "./csv.ts";
import { BUSINESS_COLUMNS, Presence } from "./schema.ts";

/**
 * The client loop's hand-over file: what `scout --presence` wrote, shaped as
 * input for the site's `crm.import` command (one batch per line). The site
 * files each business as a deal with its audit and writes a first message
 * that waits for a person. This file contacts no one and reads no site.
 */

export interface Prospect {
  business: Record<string, string>;
  audit?: { status: string; https: boolean; mobile: boolean; booking: boolean; contact: boolean; checked_at: string };
  campaign: string;
  asset_tag: string;
  min_score?: number;
  /** What a person still has to do; fills only empty fields of the deal. */
  /** Update the business the site already has; never file it as new. */
  update_only?: boolean;
  plan?: { observed_problems?: string; next_action?: string; priority?: "low" | "normal" };
}

export interface ProspectOptions {
  campaign: string;
  assetTag: string;
  minScore?: number;
}

/** The business fields the site takes; `notes` and `verification` stay behind. */
const SENT = ["name", "category", "city", "district", "address", "website", "phone", "source", "source_ref", "collected_at", "usage_restrictions"] as const;

export function toProspects(csv: string, presence: Presence[], opts: ProspectOptions): Prospect[] {
  const [header, ...lines] = parseCsv(csv);
  if (!header || BUSINESS_COLUMNS.some((c) => !header.includes(c))) throw new Error("leads.csv does not have the CRM import columns");
  const checked = new Map(presence.map((p) => [p.source_ref, p]));
  const out: Prospect[] = [];
  for (const line of lines) {
    const cell = (name: string) => line[header.indexOf(name)] ?? "";
    if (!cell("name") || !cell("source_ref")) continue;
    const business: Record<string, string> = {};
    for (const k of SENT) if (cell(k)) business[k] = cell(k);
    const p = checked.get(cell("source_ref"));
    const prospect: Prospect = { business, campaign: opts.campaign, asset_tag: opts.assetTag };
    // A business with a site that was not looked at carries no audit: the
    // site files it and writes no message.
    if (p)
      prospect.audit = {
        status: p.status,
        https: p.https,
        mobile: p.mobile_viewport,
        booking: p.booking_hint,
        contact: p.contact_hint,
        checked_at: p.checked_at,
      };
    if (opts.minScore !== undefined) prospect.min_score = opts.minScore;
    out.push(prospect);
  }
  return out;
}

/** One `crm.import` input per line, `size` businesses each. */
export function toBatches(prospects: Prospect[], size = 50): string {
  const lines: string[] = [];
  for (let i = 0; i < prospects.length; i += size) lines.push(JSON.stringify({ prospects: prospects.slice(i, i + size) }));
  return lines.length ? `${lines.join("\n")}\n` : "";
}

if (import.meta.main) {
  const { values } = parseArgs({
    options: {
      out: { type: "string", default: "out" },
      campaign: { type: "string" },
      "asset-tag": { type: "string", default: "" },
      "min-score": { type: "string" },
      help: { type: "boolean", default: false },
    },
  });
  if (values.help || !values.campaign) {
    console.log(`bun run prospects --campaign <name> [--asset-tag <tag>] [--min-score <0-100>] [--out <dir>]

Reads <out>/leads.csv and <out>/report.json (from "bun run scout --presence") and
writes <out>/prospects.jsonl for:  karb data import --command crm.import --input <out>/prospects.jsonl
  --campaign   which run found them, e.g. scout:dental:shiraz
  --asset-tag  the approved message the first draft is written from; without it deals are filed with no draft`);
    process.exit(values.help ? 0 : 2);
  }
  const dir = values.out!;
  const csv = await Bun.file(join(dir, "leads.csv")).text();
  const report = (await Bun.file(join(dir, "report.json")).json()) as { presence?: unknown[] };
  const presence = (report.presence ?? []).map((p) => Presence.parse(p));
  const minScore = values["min-score"] === undefined ? undefined : Number(values["min-score"]);
  if (minScore !== undefined && !(Number.isInteger(minScore) && minScore >= 0 && minScore <= 100)) {
    console.error("lead-scout: --min-score is a whole number from 0 to 100");
    process.exit(2);
  }
  const prospects = toProspects(csv, presence, {
    campaign: values.campaign,
    assetTag: values["asset-tag"]!,
    ...(minScore === undefined ? {} : { minScore }),
  });
  await mkdir(dir, { recursive: true });
  const path = join(dir, "prospects.jsonl");
  await Bun.write(path, toBatches(prospects));
  // Counts only: never a name or a number on the console.
  console.log(JSON.stringify({ prospects: prospects.length, with_audit: prospects.filter((p) => p.audit).length }));
  console.log(`wrote ${path}`);
}
