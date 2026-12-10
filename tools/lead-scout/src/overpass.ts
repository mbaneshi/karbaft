import { mkdir } from "node:fs/promises";
import { dirname } from "node:path";
import { OverpassResponse } from "./schema.ts";

export const OVERPASS_URL = "https://overpass-api.de/api/interpreter";
/** Generic client name: no personal or organisational contact details. */
export const USER_AGENT = "lead-scout/0.1 (OpenStreetMap data tool; one cached query per run)";

/**
 * One query for the whole of Fars province: dentists tagged either way,
 * as nodes, ways or relations. `out center tags` gives a point for areas.
 */
export function buildQuery(): string {
  return `[out:json][timeout:120];
area["boundary"="administrative"]["admin_level"="4"]["name:en"~"^Fars( Province)?$"]->.fars;
(
  nwr["amenity"="dentist"](area.fars);
  nwr["healthcare"="dentist"](area.fars);
);
out center tags;`;
}

/**
 * Load the Overpass result from the cache file, or fetch it once and cache
 * the raw body. A cached file is reused until deleted (no hammering).
 */
export async function loadOverpass(
  cachePath: string,
  opts: { refresh?: boolean; endpoint?: string; fetchImpl?: typeof fetch } = {},
): Promise<{ data: OverpassResponse; fromCache: boolean }> {
  const file = Bun.file(cachePath);
  if (!opts.refresh && (await file.exists())) {
    return { data: OverpassResponse.parse(await file.json()), fromCache: true };
  }
  const doFetch = opts.fetchImpl ?? fetch;
  const res = await doFetch(opts.endpoint ?? OVERPASS_URL, {
    method: "POST",
    headers: { "User-Agent": USER_AGENT, "Content-Type": "application/x-www-form-urlencoded" },
    body: new URLSearchParams({ data: buildQuery() }),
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
