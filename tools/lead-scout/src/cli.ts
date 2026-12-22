#!/usr/bin/env bun
import { Database } from "bun:sqlite";
import { existsSync, statSync } from "node:fs";
import { mkdir } from "node:fs/promises";
import { basename, join } from "node:path";
import { parseArgs } from "node:util";
import { DEFAULT_KINDS, readClinicRows } from "./clinicdb.ts";
import { toCsv } from "./csv.ts";
import { dedupe } from "./dedupe.ts";
import { normaliseOsm, type Normalised } from "./normalize.ts";
import { buildQuery, loadOverpass, OVERPASS_URL } from "./overpass.ts";
import { parsePermissions, type Permission } from "./policy.ts";
import { DEFAULT_INDUSTRY, INDUSTRIES, industryOf } from "./profiles.ts";
import { checkPresence } from "./presence.ts";
import { BusinessRow, type Presence } from "./schema.ts";

const HELP = `lead-scout: businesses in Shiraz / Fars from OpenStreetMap → CRM import CSV

Usage: bun run scout [options]
  --industry <id>    ${Object.keys(INDUSTRIES).join(" | ")} (default ${DEFAULT_INDUSTRY}): what to look for
  --cache <file>     Overpass cache file (default .cache/overpass-fars.json for dental,
                     .cache/overpass-fars-<industry>.json for the others)
  --refresh          Re-run the Overpass query even if the cache exists
  --endpoint <url>   Overpass endpoint (default ${OVERPASS_URL})
  --out <dir>        Output folder (default out/ for dental, out/<industry>/ for the others)
  --scope <s>        shiraz | fars (default shiraz): which rows go in the CSV
  --from-clinic-db <file>  Build the CSV from a find-clinic SQLite export instead of OSM (no network)
  --city <name>      With --from-clinic-db: only this city
  --province <name>  With --from-clinic-db: only this province
  --kinds <a,b>      With --from-clinic-db: clinic kinds to include (default clinic,office)
  --permission <source>=<reference>
                     With --from-clinic-db, repeatable: let rows from a source that is not open
                     (anything except osm and overture) through, citing the written permission.
                     Without it such rows are left out, and so are rows with no recorded source.
  --presence         Opt-in: check each clinic's homepage (robots.txt respected)
  --print-query      Print the Overpass query and exit
`;

const { values } = parseArgs({
  options: {
    industry: { type: "string", default: DEFAULT_INDUSTRY },
    cache: { type: "string" },
    refresh: { type: "boolean", default: false },
    endpoint: { type: "string" },
    out: { type: "string" },
    scope: { type: "string", default: "shiraz" },
    permission: { type: "string", multiple: true },
    "from-clinic-db": { type: "string" },
    city: { type: "string" },
    province: { type: "string" },
    kinds: { type: "string" },
    presence: { type: "boolean", default: false },
    "print-query": { type: "boolean", default: false },
    help: { type: "boolean", default: false },
  },
});

// Messages name the problem only: never a row, a clinic name or a phone number.
const fail = (msg: string): never => {
  console.error(`lead-scout: ${msg}`);
  process.exit(2);
};

if (values.help) {
  console.log(HELP);
  process.exit(0);
}
if (values.scope !== "shiraz" && values.scope !== "fars") {
  console.error("--scope must be shiraz or fars");
  process.exit(2);
}
const industry = values.industry;
const profile = industryOf(industry);
if (!profile) fail(`--industry must be one of: ${Object.keys(INDUSTRIES).join(", ")}`);
if (values["print-query"]) {
  console.log(buildQuery(industry));
  process.exit(0);
}
const isDefaultIndustry = industry === DEFAULT_INDUSTRY;
const cachePath = values.cache ?? (isDefaultIndustry ? ".cache/overpass-fars.json" : `.cache/overpass-fars-${industry}.json`);
const outDir = values.out ?? (isDefaultIndustry ? "out" : join("out", industry));

/** Write leads.csv and report.json (shared by the OSM and find-clinic paths); returns both paths. */
async function writeOutputs(outDir: string, rows: BusinessRow[], report: object): Promise<{ csvPath: string; reportPath: string }> {
  await mkdir(outDir, { recursive: true });
  const csvPath = join(outDir, "leads.csv");
  await Bun.write(csvPath, toCsv(rows));
  const reportPath = join(outDir, "report.json");
  await Bun.write(reportPath, `${JSON.stringify(report, null, 2)}\n`);
  return { csvPath, reportPath };
}

const clinicDb = values["from-clinic-db"];
if (clinicDb === undefined) {
  for (const f of ["city", "province", "kinds"] as const) {
    if (values[f] !== undefined) fail(`--${f} needs --from-clinic-db`);
  }
  if (values.permission !== undefined) fail("--permission needs --from-clinic-db");
}
if (clinicDb !== undefined && !isDefaultIndustry) {
  fail(`--industry ${industry} is not supported with --from-clinic-db (the find-clinic database holds dental clinics only)`);
}
let permissions: Permission[] = [];
try {
  permissions = parsePermissions(values.permission ?? []);
} catch (e) {
  fail(`--permission: ${(e as Error).message}`);
}
for (const f of ["city", "province"] as const) {
  if (values[f] !== undefined && !values[f]!.trim()) fail(`--${f} must not be empty`);
}
if (values.kinds !== undefined && !values.kinds.split(",").some((k) => k.trim())) fail("--kinds must not be empty");
if (clinicDb !== undefined) {
  if (!existsSync(clinicDb) || !statSync(clinicDb).isFile()) fail("database not found");
  if (statSync(clinicDb).size === 0) fail("database is empty");
  try {
    const probe = new Database(clinicDb, { readonly: true });
    try {
      const has = probe.query("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'clinics'").get();
      if (!has) fail("no clinics table");
    } finally {
      probe.close();
    }
  } catch {
    fail("not a readable SQLite database");
  }
  const kinds = values.kinds ? values.kinds.split(",").map((k) => k.trim()).filter(Boolean) : undefined;
  let res: ReturnType<typeof readClinicRows>;
  try {
    res = readClinicRows(clinicDb, {
      ...(values.city ? { city: values.city } : {}),
      ...(values.province ? { province: values.province } : {}),
      ...(kinds ? { kinds } : {}),
      category: profile!.category,
      permissions,
    });
  } catch {
    fail("could not read the clinics table");
    process.exit(2);
  }
  const d = dedupe(res.rows);
  const counts = {
    skipped_no_name: res.skipped.no_name,
    skipped_other_kind: res.skipped.other_kind,
    skipped_restricted: res.skipped.restricted,
    skipped_no_provenance: res.skipped.no_provenance,
    mobile_only: res.mobile_only,
    csv_rows: d.rows.length,
    with_phone: d.rows.filter((r) => r.phone).length,
    with_website: d.rows.filter((r) => r.website).length,
    with_address: d.rows.filter((r) => r.address).length,
    certain_duplicates_dropped: d.certain.reduce((s, c) => s + c.count - 1, 0),
    possible_duplicate_groups: d.possible.length,
  };
  const scope =
    values.city || values.province || kinds
      ? { city: values.city ?? null, province: values.province ?? null, kinds: kinds ?? DEFAULT_KINDS }
      : null;
  const report = {
    generated_at: new Date().toISOString(),
    source: { name: "find-clinic export", path_basename: basename(clinicDb) },
    scope,
    counts,
    // Sources whose rows were held back, with how many; and the permissions that let rows through.
    restricted_by_source: res.restricted_by_source,
    permissions_recorded: permissions,
    certain_duplicates: d.certain,
    possible_duplicates: d.possible,
  };
  const { csvPath, reportPath } = await writeOutputs(outDir, d.rows, report);
  console.log(JSON.stringify(counts));
  console.log(`wrote ${csvPath} and ${reportPath}`);
  process.exit(0);
}

const { data, fromCache } = await loadOverpass(cachePath, {
  industry,
  refresh: values.refresh,
  ...(values.endpoint ? { endpoint: values.endpoint } : {}),
});
const collectedAt = data.osm3s?.timestamp_osm_base ?? new Date().toISOString();

const normalised: Normalised[] = [];
let unnamed = 0;
for (const el of data.elements) {
  const n = normaliseOsm(el, new Date(collectedAt).toISOString(), profile!.category);
  if (n) normalised.push(n);
  else unnamed++;
}
// A stable order, so the same data gives the same CSV whatever order Overpass answers in.
normalised.sort((a, b) => (a.row.source_ref < b.row.source_ref ? -1 : a.row.source_ref > b.row.source_ref ? 1 : 0));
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

const extras = new Map(scoped.map((n) => [n.extra.source_ref, n.extra]));
const report = {
  generated_at: new Date().toISOString(),
  source: {
    name: "OpenStreetMap via Overpass API",
    licence: "ODbL 1.0, © OpenStreetMap contributors",
    osm_base: data.osm3s?.timestamp_osm_base ?? null,
    from_cache: fromCache,
    query: buildQuery(industry),
  },
  industry,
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
const { csvPath, reportPath } = await writeOutputs(outDir, d.rows, report);
console.log(JSON.stringify(report.counts));
console.log(`wrote ${csvPath} and ${reportPath}`);
