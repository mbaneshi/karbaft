import { describe, expect, test } from "bun:test";
import { toCsv } from "../src/csv.ts";
import { toBatches, toProspects } from "../src/prospects.ts";
import type { BusinessRow, Presence } from "../src/schema.ts";

const row = (n: number, website = `https://c${n}.test`): BusinessRow => ({
  name: `کلینیک ${n}`,
  category: "dental clinic",
  city: "شیراز",
  district: "",
  address: "",
  website,
  phone: `+98713230${1000 + n}`,
  source: "osm",
  source_ref: `osm:node/${n}`,
  collected_at: "2026-12-20T00:00:00.000Z",
  verification: "unverified",
  usage_restrictions: "ODbL",
  notes: "name_en=Clinic; lat=29.6",
});

const seen = (n: number, over: Partial<Presence> = {}): Presence => ({
  source_ref: `osm:node/${n}`,
  website: `https://c${n}.test`,
  checked_at: "2026-12-21T00:00:00.000Z",
  status: "ok",
  error: null,
  has_website: true,
  https: true,
  mobile_viewport: false,
  booking_hint: false,
  contact_hint: true,
  social_links: ["instagram.com/c"],
  score: 3,
  ...over,
});

const opts = { campaign: "scout:dental:shiraz", assetTag: "first-contact" };

describe("toProspects", () => {
  test("a checked business carries its audit flags and nothing read from the page", () => {
    const [p] = toProspects(toCsv([row(1)]), [seen(1)], opts);
    expect(p!.audit).toEqual({ status: "ok", https: true, mobile: false, booking: false, contact: true, checked_at: "2026-12-21T00:00:00.000Z" });
    expect(p!.campaign).toBe("scout:dental:shiraz");
    expect(p!.asset_tag).toBe("first-contact");
    expect(p!.business.source_ref).toBe("osm:node/1");
    expect(JSON.stringify(p)).not.toContain("instagram");
  });
  test("notes and the verification column stay behind", () => {
    const [p] = toProspects(toCsv([row(1)]), [], opts);
    expect(Object.keys(p!.business).sort()).toEqual(["category", "city", "collected_at", "name", "phone", "source", "source_ref", "usage_restrictions", "website"]);
  });
  test("no site, or a site that was not looked at, carries no audit", () => {
    const out = toProspects(toCsv([row(1, ""), row(2)]), [], opts);
    expect(out.map((p) => p.audit)).toEqual([undefined, undefined]);
    expect(out[0]!.business.website).toBeUndefined();
  });
  test("a failed look is passed on as it ended", () => {
    const [p] = toProspects(toCsv([row(1)]), [seen(1, { status: "error", error: "HTTP 500", https: false })], opts);
    expect(p!.audit!.status).toBe("error");
    expect(JSON.stringify(p)).not.toContain("HTTP 500");
  });
  test("a file without the import columns is refused", () => {
    expect(() => toProspects("a,b\n1,2\n", [], opts)).toThrow();
  });
});

describe("toBatches", () => {
  test("one crm.import input per line", () => {
    const prospects = toProspects(toCsv([row(1), row(2), row(3)]), [], { ...opts, minScore: 40 });
    const lines = toBatches(prospects, 2).trimEnd().split("\n");
    expect(lines.length).toBe(2);
    expect(JSON.parse(lines[0]!).prospects.length).toBe(2);
    expect(JSON.parse(lines[1]!).prospects[0].min_score).toBe(40);
    expect(toBatches([])).toBe("");
  });
});

describe("the hand-over file", () => {
  // The site's own test (crates/server/tests/client_loop.rs) imports this
  // same file: the two halves agree on its shape or one of them fails.
  const fixture = new URL("../../../crates/server/tests/fixtures/client-loop/prospects.jsonl", import.meta.url);
  const rows = [row(1), row(2, ""), row(3)];
  const looks = [seen(1), seen(3, { mobile_viewport: true, booking_hint: true })];
  const made = toBatches(toProspects(toCsv(rows), looks, opts));
  test("is what the site's test reads", async () => {
    if (process.env.UPDATE_FIXTURE) await Bun.write(fixture, made);
    expect(await Bun.file(fixture).text()).toBe(made);
  });
});
