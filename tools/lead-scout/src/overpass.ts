import { mkdir } from "node:fs/promises";
import { dirname } from "node:path";
import { DEFAULT_AREA, DEFAULT_INDUSTRY, areaOf, industryOf } from "./profiles.ts";
import { OverpassResponse } from "./schema.ts";

export const OVERPASS_URL = "https://overpass-api.de/api/interpreter";
/** Generic client name: no personal or organisational contact details. */
export const USER_AGENT = "lead-scout/0.1 (OpenStreetMap data tool; one cached query per run)";

/**
 * One query for a whole area (Fars province by default) and one industry
 * (dental by default), as nodes, ways or relations. `out center tags` gives a
 * point for areas. Industries and areas are data in `profiles.ts`; an unknown
 * id throws, so a typo can never fall back to some other industry's query.
 */
export function buildQuery(industry: string = DEFAULT_INDUSTRY, area: string = DEFAULT_AREA): string {
  const profile = industryOf(industry);
  if (!profile) throw new Error(`unknown industry: ${industry}`);
  const where = areaOf(area);
  if (!where) throw new Error(`unknown area: ${area}`);
  const statements = profile.selectors.map((s) => `  ${s}(area.${where.id});`).join("\n");
  return `[out:json][timeout:120];
${where.define}
(
${statements}
);
out center tags;`;
}

/**
 * Load the Overpass result from the cache file, or fetch it once and cache
 * the raw body. A cached file is reused until deleted (no hammering).
 */
export async function loadOverpass(
  cachePath: string,
  opts: { refresh?: boolean; endpoint?: string; fetchImpl?: typeof fetch; industry?: string } = {},
): Promise<{ data: OverpassResponse; fromCache: boolean }> {
  const file = Bun.file(cachePath);
  if (!opts.refresh && (await file.exists())) {
    return { data: OverpassResponse.parse(await file.json()), fromCache: true };
  }
  const doFetch = opts.fetchImpl ?? fetch;
  const res = await doFetch(opts.endpoint ?? OVERPASS_URL, {
    method: "POST",
    headers: { "User-Agent": USER_AGENT, "Content-Type": "application/x-www-form-urlencoded" },
    body: new URLSearchParams({ data: buildQuery(opts.industry) }),
    signal: AbortSignal.timeout(180_000),
  });
  if (res.status === 429 || res.status === 504) {
    throw new Error(`Overpass is busy (HTTP ${res.status}); try again later, do not retry in a loop`);
  }
  if (!res.ok) throw new Error(`Overpass HTTP ${res.status}`);
  const body = await res.text();
  let json: unknown;
  try {
    json = JSON.parse(body);
  } catch {
    throw new Error(`Overpass returned non-JSON (often a server-side error page): ${body.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").slice(0, 200)}`);
  }
  const data = OverpassResponse.parse(json);
  await mkdir(dirname(cachePath), { recursive: true });
  await Bun.write(cachePath, body);
  return { data, fromCache: false };
}
