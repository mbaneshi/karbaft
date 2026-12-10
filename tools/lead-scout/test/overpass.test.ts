import { describe, expect, test } from "bun:test";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildQuery, loadOverpass } from "../src/overpass.ts";

describe("overpass", () => {
  test("query covers both tags in Fars, with centers", () => {
    const q = buildQuery();
    expect(q).toContain('nwr["amenity"="dentist"](area.fars)');
    expect(q).toContain('nwr["healthcare"="dentist"](area.fars)');
    expect(q).toContain("out center tags");
  });
  test("fetches once, then serves from cache", async () => {
    const dir = await mkdtemp(join(tmpdir(), "lead-scout-"));
    const cache = join(dir, "c.json");
    let calls = 0;
    const fake = (async () => {
      calls++;
      return new Response(JSON.stringify({ elements: [] }), { status: 200 });
    }) as unknown as typeof fetch;
    expect((await loadOverpass(cache, { fetchImpl: fake })).fromCache).toBe(false);
    expect((await loadOverpass(cache, { fetchImpl: fake })).fromCache).toBe(true);
    expect(calls).toBe(1);
  });
  test("busy server is an error, not a retry loop", async () => {
    const dir = await mkdtemp(join(tmpdir(), "lead-scout-"));
    let calls = 0;
    const fake = (async () => {
      calls++;
      return new Response("busy", { status: 429 });
    }) as unknown as typeof fetch;
    await expect(loadOverpass(join(dir, "c.json"), { fetchImpl: fake })).rejects.toThrow(/busy/);
    expect(calls).toBe(1);
  });
});
