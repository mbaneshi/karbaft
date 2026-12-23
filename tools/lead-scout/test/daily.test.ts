import { describe, expect, test } from "bun:test";
import { chmod, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { runDaily, Settings, State } from "../src/daily.ts";
import type { Presence } from "../src/schema.ts";

/** An invented map answer: no real business, no real site is called. */
const office = (id: number, tags: Record<string, string> = {}) => ({
  type: "node",
  id,
  lat: 29.6,
  lon: 52.53,
  tags: { name: `دفتر نمونه ${id}`, "addr:city": "شیراز", ...tags },
});

function source(elements: unknown[], status = 200) {
  const asked: string[] = [];
  const fetchImpl = (async (url: string | URL | Request) => {
    asked.push(String(url));
    return new Response(JSON.stringify({ elements }), { status });
  }) as typeof fetch;
  return { asked, fetchImpl };
}

const looked: string[] = [];
const presence = async (source_ref: string, website: string): Promise<Presence> => {
  looked.push(website);
  return {
    source_ref, website, checked_at: "2026-12-22T00:00:00.000Z", status: "ok", error: null, has_website: true,
    https: true, mobile_viewport: false, booking_hint: false, contact_hint: true, social_links: [], score: 2,
  };
};

const settings = (extra: object = {}) => Settings.parse({ enabled: true, targets: [{ trade: "law", city: "شیراز" }], per_day: 2, ...extra });
const now = () => new Date("2026-12-22T02:00:00.000Z");

async function run(s: Settings, state: State, fetchImpl: typeof fetch, at = now) {
  const cacheDir = await mkdtemp(join(tmpdir(), "finder-"));
  try {
    return await runDaily(s, state, { fetchImpl, presence, sleep: async () => {}, now: at, cacheDir });
  } finally {
    await rm(cacheDir, { recursive: true, force: true });
  }
}

const town = [
  office(1),
  office(2, { website: "https://two.test/" }),
  office(3, { phone: "+98 71 0000 0003" }),
  office(4, { "addr:city": "مرودشت" }),
];

describe("the daily finder", () => {
  test("is off unless the settings switch it on, and then asks nothing", async () => {
    const map = source(town);
    const out = await run(Settings.parse({ targets: [{ trade: "law", city: "شیراز" }] }), State.parse({}), map.fetchImpl);
    expect([out.ran, out.prospects.length, map.asked.length]).toEqual([false, 0, 0]);
  });

  test("hands over at most per_day new ones of the city, a number first, and names what is missing", async () => {
    looked.length = 0;
    const map = source(town);
    const out = await run(settings(), State.parse({}), map.fetchImpl);
    expect(out.counts).toEqual({ found: 3, new_or_changed: 3, handed_over: 2, waiting: 1, sites_looked_at: 1 });
    expect(out.prospects.map((p) => p.business.source_ref)).toEqual(["osm:node/3", "osm:node/2"]);
    const [phone, site] = out.prospects;
    expect(phone!.business.source).toBe("osm");
    expect(phone!.business.collected_at).toBeTruthy();
    expect(phone!.business.usage_restrictions).toContain("ODbL");
    expect(phone!.audit).toBeUndefined();
    expect(phone!.plan!.priority).toBe("normal");
    // What to do next is a person's choice: the finder sends neither field.
    for (const p of [phone!, site!]) {
      expect(p.plan).not.toHaveProperty("next_step");
      expect(p.plan).not.toHaveProperty("next_action");
    }
    expect(phone!.plan!.observed_problems).toStartWith("در نقشه");
    expect(site!.plan!.observed_problems).toContain("گوشی");
    expect(site!.audit?.mobile).toBe(false);
    expect(site!.plan?.priority).toBe("low");
    expect(looked).toEqual(["https://two.test/"]);
    // Nothing in the state says anything about a business.
    expect(JSON.stringify(out.state)).not.toContain("نمونه");
    expect(JSON.stringify(out.state)).not.toContain("0000 0003");
  });

  test("the limit holds for the day, the next day takes the rest, and nothing is handed over twice", async () => {
    const first = await run(settings(), State.parse({}), source(town).fetchImpl);
    const same = await run(settings(), first.state, source(town).fetchImpl);
    expect([same.counts.handed_over, same.counts.waiting]).toEqual([0, 1]);
    const tomorrow = () => new Date("2026-12-23T02:00:00.000Z");
    const next = await run(settings(), same.state, source(town).fetchImpl, tomorrow);
    expect(next.prospects.map((p) => p.business.source_ref)).toEqual(["osm:node/1"]);
    const after = await run(settings(), next.state, source(town).fetchImpl, tomorrow);
    expect(after.counts.new_or_changed).toBe(0);
  });

  test("an entry that changed on the map is handed over again as an update and counts in the day", async () => {
    const first = await run(settings({ per_day: 5 }), State.parse({}), source([office(1)]).fetchImpl);
    const changed = await run(settings({ per_day: 5 }), first.state, source([office(1, { phone: "+98 71 0000 0001" })]).fetchImpl);
    expect(changed.counts.handed_over).toBe(1);
    expect(changed.state.filed_today).toBe(2);
    expect(changed.prospects[0]!.update_only).toBe(true);
  });

  test("refusals in a row stop the source until a person clears it; one question per failure", async () => {
    const two = settings({ targets: [{ trade: "law", city: "شیراز" }, { trade: "dental", city: "شیراز" }] });
    let state = State.parse({});
    for (const n of [1, 2, 3]) {
      const map = source([], 429);
      const out = await run(two, state, map.fetchImpl);
      expect(map.asked.length).toBe(1);
      expect(out.state.refusals).toBe(n);
      state = out.state;
    }
    expect(state.stopped).toContain("3 refusals");
    const map = source(town);
    const out = await run(two, state, map.fetchImpl);
    expect([out.ran, map.asked.length]).toEqual([false, 0]);
    expect(out.problem).toBe(state.stopped);
  });

  test("a setting that names no known trade asks nothing", async () => {
    const map = source(town);
    const out = await run(settings({ targets: [{ trade: "bakery", city: "شیراز" }] }), State.parse({}), map.fetchImpl);
    expect([out.ran, map.asked.length]).toEqual([false, 0]);
    expect(out.problem).toContain("unknown trade");
  });
});

describe("the day's places", () => {
  const shop = (id: number, tags: Record<string, string>) => office(id, { phone: `+98 71 0000 ${String(1000 + id)}`, ...tags });
  // The fake map answers both trades with the same rows, filed under each.
  const two = () => Settings.parse({ enabled: true, per_day: 4, targets: [{ trade: "law", city: "شیراز" }, { trade: "salon", city: "شیراز" }] });
  const bySide = () => {
    let asked = 0;
    return (async () => {
      const base = asked++ === 0 ? 100 : 200;
      return new Response(JSON.stringify({ elements: [1, 2, 3, 4, 5].map((i) => shop(base + i, {})) }));
    }) as unknown as typeof fetch;
  };

  test("go evenly round the trades", async () => {
    const out = await run(two(), State.parse({}), bySide());
    const per = Map.groupBy(out.prospects, (p) => p.business.category);
    expect([...per.values()].map((v) => v.length)).toEqual([2, 2]);
  });

  test("take first, within a trade, a number with a site that does not open", async () => {
    const map = source([shop(1, {}), shop(2, { website: "https://up.test/" }), shop(3, { website: "https://down.test/" })]);
    const cacheDir = await mkdtemp(join(tmpdir(), "finder-"));
    const down = async (source_ref: string, website: string): Promise<Presence> => {
      const seen = await presence(source_ref, website);
      return website.includes("down") ? { ...seen, status: "error", why: "unreachable" } : seen;
    };
    const out = await runDaily(settings({ per_day: 2 }), State.parse({}), { fetchImpl: map.fetchImpl, presence: down, sleep: async () => {}, now, cacheDir });
    await rm(cacheDir, { recursive: true, force: true });
    expect(out.prospects.map((p) => p.business.source_ref)).toEqual(["osm:node/3", "osm:node/1"]);
    expect(out.prospects[0]!.plan!.observed_problems).toContain("باز نشد");
  });
});

describe("what a run hands over and keeps", () => {
  test("new and changed share one number a day, and a changed one only updates", async () => {
    const first = source([office(1, { website: "https://one.test/" }), office(2)]);
    const a = await run(settings({ per_day: 5 }), State.parse({}), first.fetchImpl);
    const later = source([office(1, { website: "https://other.test/" }), office(2, { "addr:street": "خیابان" }), office(5), office(6)]);
    const b = await run(settings({ per_day: 3 }), { ...a.state, day: "2026-12-21", filed_today: 0 }, later.fetchImpl);
    expect(b.counts.handed_over).toBe(3);
    expect(b.prospects.map((p) => p.update_only ?? false)).toEqual([false, false, true]);
    expect(b.state.filed_today).toBe(3);
    const c = await run(settings({ per_day: 3 }), b.state, later.fetchImpl);
    expect(c.counts.handed_over).toBe(0);
  });

  test("a source that refuses only a later question stops it all the same", async () => {
    const two = () => settings({ max_refusals: 3, targets: [{ trade: "law", city: "شیراز" }, { trade: "salon", city: "شیراز" }] });
    let state = State.parse({});
    for (let i = 0; i < 3; i++) {
      let asked = 0;
      const fetchImpl = (async () => (asked++ === 0 ? new Response(JSON.stringify({ elements: [] })) : new Response("", { status: 429 }))) as unknown as typeof fetch;
      state = (await run(two(), state, fetchImpl)).state;
    }
    expect(state.stopped).toContain("3 refusals");
  });

  test("a pending state left by a failed import never counts as handed over", async () => {
    const dir = await mkdtemp(join(tmpdir(), "finder-"));
    await Bun.write(join(dir, "settings.json"), JSON.stringify({ enabled: false }));
    await Bun.write(join(dir, "state.json.pending"), JSON.stringify({ seen: { "osm:node/1": "x" } }));
    const run = Bun.spawn(["bun", "run", "src/daily.ts", "--settings", join(dir, "settings.json"), "--state", join(dir, "state.json"), "--out", dir], { stdout: "ignore", stderr: "ignore" });
    await run.exited;
    expect(await Bun.file(join(dir, "state.json.pending")).exists()).toBe(false);
    await rm(dir, { recursive: true, force: true });
  });
});

describe("the scheduled script", () => {
  test("runs the one-file finder named by FINDER_BIN, files the result, then keeps the state", async () => {
    const dir = await mkdtemp(join(tmpdir(), "finder-script-"));
    try {
      // Stand-ins: the finder writes what a run writes, the site notes that it was asked.
      const finder = join(dir, "finder");
      const karb = join(dir, "karb");
      await Bun.write(finder, `#!/bin/sh
while [ $# -gt 0 ]; do case $1 in --state) state=$2 ;; --out) out=$2 ;; esac; shift; done
echo '{"prospects":[]}' > "$out/prospects.jsonl"
echo new > "$state.pending"
`);
      await Bun.write(karb, `#!/bin/sh\necho "$@" > "${dir}/asked"\n`);
      await Promise.all([chmod(finder, 0o755), chmod(karb, 0o755)]);
      const run = Bun.spawn(["bash", join(import.meta.dir, "..", "schedule", "daily-finder.sh")], {
        env: { PATH: "/usr/bin:/bin", FINDER_BIN: finder, KARB_BIN: karb, KARB_CONFIG: "site.toml", FINDER_SETTINGS: join(dir, "finder.json"), FINDER_STATE: join(dir, "state.json") },
        stdout: "ignore",
        stderr: "ignore",
      });
      expect(await run.exited).toBe(0);
      expect(await Bun.file(join(dir, "asked")).text()).toStartWith("data import --config site.toml --command crm.import --input ");
      expect(await Bun.file(join(dir, "state.json")).text()).toBe("new\n");
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });
});
