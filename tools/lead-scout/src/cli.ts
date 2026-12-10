#!/usr/bin/env bun
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { toCsv } from "./csv.ts";
import { dedupe } from "./dedupe.ts";
import { normaliseOsm, type Normalised } from "./normalize.ts";
import { buildQuery, loadOverpass, OVERPASS_URL } from "./overpass.ts";
import { checkPresence } from "./presence.ts";
import { BusinessRow, type Presence } from "./schema.ts";

const HELP = `lead-scout: dental clinics in Shiraz / Fars from OpenStreetMap → CRM import CSV

Usage: bun run scout [options]
  --cache <file>     Overpass cache file (default .cache/overpass-fars.json)
  --refresh          Re-run the Overpass query even if the cache exists
  --endpoint <url>   Overpass endpoint (default ${OVERPASS_URL})
  --out <dir>        Output folder (default out/)
  --scope <s>        shiraz | fars (default shiraz): which rows go in the CSV
  --presence         Opt-in: check each clinic's homepage (robots.txt respected)
  --print-query      Print the Overpass query and exit
`;

const { values } = parseArgs({
  options: {
    cache: { type: "string", default: ".cache/overpass-fars.json" },
    refresh: { type: "boolean", default: false },
    endpoint: { type: "string" },
    out: { type: "string", default: "out" },
    scope: { type: "string", default: "shiraz" },
    presence: { type: "boolean", default: false },
    "print-query": { type: "boolean", default: false },
    help: { type: "boolean", default: false },
  },
});

if (values.help) {
  console.log(HELP);
  process.exit(0);
}
if (values["print-query"]) {
  console.log(buildQuery());
  process.exit(0);
}
if (values.scope !== "shiraz" && values.scope !== "fars") {
  console.error("--scope must be shiraz or fars");
  process.exit(2);
}

const { data, fromCache } = await loadOverpass(values.cache, {
  refresh: values.refresh,
  ...(values.endpoint ? { endpoint: values.endpoint } : {}),
});
const collectedAt = data.osm3s?.timestamp_osm_base ?? new Date().toISOString();

const normalised: Normalised[] = [];
let unnamed = 0;
for (const el of data.elements) {
  const n = normaliseOsm(el, new Date(collectedAt).toISOString());
  if (n) normalised.push(n);
  else unnamed++;
}
const scoped = normalised.filter((n) => values.scope === "fars" || n.extra.in_shiraz);
const rows = scoped.map((n) => BusinessRow.parse(n.row));
const d = dedupe(rows);

let presence: Presence[] = [];
if (values.presence) {
  const withSite = d.rows.filter((r) => r.website);
  for (const [i, r] of withSite.entries()) {
    if (i > 0) await Bun.sleep(1500); // polite: one site at a time, with a pause
    const p = await checkPresence(r.source_ref, r.website);
    presence.push(p);
    console.error(`presence ${i + 1}/${withSite.length} ${p.status} score=${p.score}`);
  }
}

await mkdir(values.out, { recursive: true });
const csvPath = join(values.out, "leads.csv");
await Bun.write(csvPath, toCsv(d.rows));

const extras = new Map(scoped.map((n) => [n.extra.source_ref, n.extra]));
const report = {
  generated_at: new Date().toISOString(),
  source: {
    name: "OpenStreetMap via Overpass API",
    licence: "ODbL 1.0, © OpenStreetMap contributors",
    osm_base: data.osm3s?.timestamp_osm_base ?? null,
    from_cache: fromCache,
    query: buildQuery(),
  },
  scope: values.scope,
  counts: {
    osm_elements: data.elements.length,
    unnamed_skipped: unnamed,
    fars_named: normalised.length,
    shiraz: normalised.filter((n) => n.extra.in_shiraz).length,
    csv_rows: d.rows.length,
    with_phone: d.rows.filter((r) => r.phone).length,
    with_website: d.rows.filter((r) => r.website).length,
    with_address: d.rows.filter((r) => r.address).length,
    certain_duplicates_dropped: d.certain.reduce((s, c) => s + c.count - 1, 0),
    possible_duplicate_groups: d.possible.length,
    presence_checked: presence.length,
  },
  certain_duplicates: d.certain,
  possible_duplicates: d.possible,
  extras: d.rows.map((r) => extras.get(r.source_ref)),
  presence,
};
await Bun.write(join(values.out, "report.json"), `${JSON.stringify(report, null, 2)}\n`);
console.log(JSON.stringify(report.counts));
console.log(`wrote ${csvPath} and ${join(values.out, "report.json")}`);
