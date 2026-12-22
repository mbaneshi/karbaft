import { chmod, mkdir, rename, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { parseArgs } from "node:util";
import { z } from "zod";
import { toCsv } from "./csv.ts";
import { dedupe } from "./dedupe.ts";
import { finding } from "./finding.ts";
import { normaliseOsm } from "./normalize.ts";
import { loadOverpass } from "./overpass.ts";
import { checkSources } from "./policy.ts";
import { checkPresence } from "./presence.ts";
import { INDUSTRIES, industryOf } from "./profiles.ts";
import { toBatches, toProspects, type Prospect } from "./prospects.ts";
import { BusinessRow, type Presence } from "./schema.ts";

/**
 * The part of the client loop that may run by itself: once a day, ask the open
 * map for each trade in the settings, keep what is new or changed since the
 * last run, look at the sites of those that have one, and hand at most
 * `per_day` new businesses to the site's `crm.import`. It writes to no one.
 *
 * One source (OpenStreetMap through one server), one query per trade and run.
 */

export const Settings = z.strictObject({
  /** Off unless a person switches it on for this site. */
  enabled: z.boolean().default(false),
  targets: z.array(z.strictObject({ trade: z.string(), city: z.string().min(1) })).default([]),
  /** New businesses a day, over all targets. */
  per_day: z.number().int().min(1).max(50).default(10),
  /** The approved message the first draft is written from; empty writes none. */
  asset_tag: z.string().default(""),
  /** After this many refusals in a row the source is left alone until a person clears it. */
  max_refusals: z.number().int().min(1).max(10).default(3),
});
export type Settings = z.infer<typeof Settings>;

/** Source ids, fingerprints and counts only: nothing about a business. */
export const State = z.object({
  day: z.string().default(""),
  filed_today: z.number().default(0),
  seen: z.record(z.string(), z.string()).default({}),
  refusals: z.number().default(0),
  /** Why the source is no longer asked; a person removes it to start again. */
  stopped: z.string().nullable().default(null),
});
export type State = z.infer<typeof State>;

export interface Deps {
  /** The map's answer for one trade. */
  fetchImpl?: typeof fetch;
  presence?: (sourceRef: string, website: string) => Promise<Presence>;
  sleep?: (ms: number) => Promise<unknown>;
  now?: () => Date;
  cacheDir: string;
}

export interface Run {
  /** Whether the map was asked at all. */
  ran: boolean;
  prospects: Prospect[];
  /** To keep once the prospects are filed. */
  state: State;
  counts: { found: number; new_or_changed: number; handed_over: number; waiting: number; sites_looked_at: number };
  problem: string | null;
}

/** Seconds between two questions to the map's server. */
const PAUSE_BETWEEN_QUERIES_MS = 30_000;
const PAUSE_BETWEEN_SITES_MS = 1_500;

const REFUSAL = /HTTP (403|429|504)\b/;

const MISSING: [keyof BusinessRow, string][] = [
  ["phone", "تلفن"],
  ["website", "وب‌سایت"],
  ["address", "نشانی"],
];

function fingerprint(r: BusinessRow): string {
  return new Bun.CryptoHasher("sha256").update(JSON.stringify([r.name, r.phone, r.website, r.address])).digest("hex").slice(0, 16);
}

const byRef = (a: BusinessRow, b: BusinessRow) => (a.source_ref < b.source_ref ? -1 : a.source_ref > b.source_ref ? 1 : 0);

/** A number first; with it, a site that does not open or is not there at all. */
function rank(r: BusinessRow, looks: Map<string, Presence>): number {
  if (!r.phone) return r.website ? 3 : 4;
  const why = looks.get(r.source_ref)?.why;
  if (why === "unreachable" || why === "slow") return 0;
  return r.website ? 2 : 1;
}

export async function runDaily(settings: Settings, state: State, deps: Deps): Promise<Run> {
  const now = deps.now ?? (() => new Date());
  const sleep = deps.sleep ?? ((ms: number) => Bun.sleep(ms));
  const today = now().toISOString().slice(0, 10);
  const next: State = { ...state, seen: { ...state.seen }, day: today, filed_today: state.day === today ? state.filed_today : 0 };
  const counts = { found: 0, new_or_changed: 0, handed_over: 0, waiting: 0, sites_looked_at: 0 };
  const done = (ran: boolean, problem: string | null, prospects: Prospect[] = []): Run => ({ ran, prospects, state: next, counts, problem });

  if (!settings.enabled) return done(false, null);
  if (state.stopped) return done(false, state.stopped);
  if (!checkSources(["osm"], []).ok) return done(false, "the source policy does not allow the map");
  const trades = [...new Set(settings.targets.map((t) => t.trade))];
  const unknown = trades.find((t) => !industryOf(t));
  if (unknown !== undefined) return done(false, `unknown trade in the settings; known: ${Object.keys(INDUSTRIES).join(", ")}`);

  const found: BusinessRow[] = [];
  let problem: string | null = null;
  for (const [i, trade] of trades.entries()) {
    if (i > 0) await sleep(PAUSE_BETWEEN_QUERIES_MS);
    const cities = new Set(settings.targets.filter((t) => t.trade === trade).map((t) => t.city));
    try {
      const { data } = await loadOverpass(join(deps.cacheDir, `${trade}.json`), {
        industry: trade,
        refresh: true,
        ...(deps.fetchImpl ? { fetchImpl: deps.fetchImpl } : {}),
      });
      const collected = new Date(data.osm3s?.timestamp_osm_base ?? now()).toISOString();
      for (const el of data.elements) {
        const n = normaliseOsm(el, collected, industryOf(trade)!.category);
        if (n && cities.has(n.row.city)) found.push(BusinessRow.parse(n.row));
      }
    } catch (e) {
      const message = e instanceof Error ? e.message : "";
      problem = "the map did not answer";
      if (REFUSAL.test(message)) {
        problem = "the map refused the question";
        next.refusals += 1;
        if (next.refusals >= settings.max_refusals) {
          next.stopped = `stopped on ${today} after ${next.refusals} refusals in a row from the map; remove "stopped" from the state file to start again`;
          problem = next.stopped;
        }
      }
      // One question that failed is enough for today: no retry, no next trade.
      break;
    }
  }

  // A refusal is counted per run: only a run with no failed question clears it.
  if (!problem) next.refusals = 0;

  const rows = dedupe(found).rows;
  counts.found = rows.length;
  const changed = rows.filter((r) => next.seen[r.source_ref] !== undefined && next.seen[r.source_ref] !== fingerprint(r));
  const fresh = rows.filter((r) => next.seen[r.source_ref] === undefined);
  counts.new_or_changed = changed.length + fresh.length;
  const room = Math.max(0, settings.per_day - next.filed_today);

  const looks = new Map<string, Presence>();
  const look = async (r: BusinessRow) => {
    if (!r.website || looks.has(r.source_ref)) return;
    if (looks.size) await sleep(PAUSE_BETWEEN_SITES_MS);
    looks.set(r.source_ref, await (deps.presence ?? checkPresence)(r.source_ref, r.website));
  };

  // The day's places go round the trades in turn, starting with another one
  // each day. Whether a site opens is only known by looking, so up to a
  // trade's share of those with a number and a site are looked at first.
  const groups = trades.map((t) => fresh.filter((r) => r.category === industryOf(t)!.category));
  const share = Math.ceil(room / Math.max(1, groups.filter((g) => g.length).length));
  for (const g of groups) {
    g.sort(byRef);
    for (const r of g.filter((r) => r.phone && r.website).slice(0, share)) await look(r);
    g.sort((a, b) => rank(a, looks) - rank(b, looks) || byRef(a, b));
  }
  const first = Math.floor(now().getTime() / 86_400_000) % trades.length;
  const turns = [...groups.slice(first), ...groups.slice(0, first)];
  const taken: BusinessRow[] = [];
  for (let i = 0; taken.length < room && turns.some((g) => i < g.length); i++) {
    for (const g of turns) if (i < g.length && taken.length < room) taken.push(g[i]!);
  }
  // One number a day for the new and the changed together.
  const again = changed.sort(byRef).slice(0, room - taken.length);
  counts.waiting = fresh.length - taken.length + (changed.length - again.length);
  const picked = [...taken, ...again];

  for (const r of picked) await look(r);
  const presence = picked.flatMap((r) => looks.get(r.source_ref) ?? []);
  counts.sites_looked_at = looks.size;

  const prospects = picked.length
    ? toProspects(toCsv(picked), presence, { campaign: `finder:${today}`, assetTag: settings.asset_tag })
    : [];
  for (const [i, p] of prospects.entries()) {
    const r = picked[i]!;
    const missing = MISSING.filter(([k]) => !r[k]).map(([, label]) => label);
    const seen = finding(r.category, r.website, presence.find((x) => x.source_ref === r.source_ref), r.collected_at);
    const plan: NonNullable<Prospect["plan"]> = {};
    if (seen) plan.observed_problems = seen;
    if (missing.length) Object.assign(plan, { next_action: `تکمیل به دست آدم: ${missing.join("، ")}`, priority: r.phone ? "normal" : "low" });
    if (Object.keys(plan).length) p.plan = plan;
    // A changed one only updates what the site still has: what was erased,
    // skipped or failed there is never filed again as new.
    if (i >= taken.length) p.update_only = true;
    next.seen[r.source_ref] = fingerprint(r);
  }
  next.filed_today += picked.length;
  counts.handed_over = prospects.length;
  return done(true, problem, prospects);
}

/** Replaces the file in one step, readable by its owner only. */
async function keep(path: string, value: State): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await Bun.write(`${path}.tmp`, `${JSON.stringify(value)}\n`);
  await chmod(`${path}.tmp`, 0o600);
  await rename(`${path}.tmp`, path);
}

if (import.meta.main) {
  const { values } = parseArgs({
    options: { settings: { type: "string" }, state: { type: "string" }, out: { type: "string" }, help: { type: "boolean", default: false } },
  });
  if (values.help || !values.settings || !values.state || !values.out) {
    console.log(`bun run daily --settings <file> --state <file> --out <dir>

Writes <out>/prospects.jsonl for:  karb data import --command crm.import --input <out>/prospects.jsonl
and <state>.pending, to be moved over <state> once that import has succeeded.
Exit: 0 ran (or switched off), 1 the source is stopped or did not answer, 2 a setting is wrong.`);
    process.exit(values.help ? 0 : 2);
  }
  // What an earlier run did not get filed was never handed over.
  await rm(`${values.state}.pending`, { force: true });
  // Messages name the problem only: never a row, a name or a number.
  const read = async <T>(path: string, schema: z.ZodType<T>, what: string): Promise<T> => {
    try {
      return schema.parse(await Bun.file(path).json());
    } catch {
      console.error(`lead-scout: the ${what} file cannot be read`);
      process.exit(2);
    }
  };
  const settings = await read(values.settings, Settings, "settings");
  const state = (await Bun.file(values.state).exists()) ? await read(values.state, State, "state") : State.parse({});
  const run = await runDaily(settings, state, { cacheDir: join(values.out, "cache") });
  if (run.ran) {
    await mkdir(values.out, { recursive: true });
    await Bun.write(join(values.out, "prospects.jsonl"), toBatches(run.prospects));
    // What was asked and refused is kept at once; what was handed over only
    // once the site has it (the script moves the pending file).
    await keep(values.state, { ...state, refusals: run.state.refusals, stopped: run.state.stopped });
    await keep(`${values.state}.pending`, run.state);
  }
  console.log(JSON.stringify({ ran: run.ran, ...run.counts }));
  if (run.problem) console.error(`lead-scout: ${run.problem}`);
  process.exit(run.problem ? 1 : 0);
}
