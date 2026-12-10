import { describe, expect, test } from "bun:test";
import { dedupe, dedupeKeys } from "../src/dedupe.ts";
import type { BusinessRow } from "../src/schema.ts";

const row = (over: Partial<BusinessRow>): BusinessRow => ({
  name: "کلینیک نمونه",
  category: "dental clinic",
  city: "شیراز",
  district: "",
  address: "",
  website: "",
  phone: "",
  source: "osm",
  source_ref: "osm:node/1",
  collected_at: "2026-12-10T00:00:00.000Z",
  verification: "unverified",
  usage_restrictions: "ODbL",
  notes: "",
  ...over,
});

describe("dedupe keys", () => {
  test("certain key is the stable source id; possible keys are phone, domain, name+city", () => {
    const k = dedupeKeys(row({ phone: "+987136000001", website: "https://www.Example.test/x" }));
    expect(k.certain).toBe("osm:node/1");
    expect(k.possible.map((p) => p.reason)).toEqual(["phone", "domain", "name_city"]);
    expect(k.possible[1]!.key).toBe("example.test");
  });
  test("no city → no name+city key", () => {
    expect(dedupeKeys(row({ city: "" })).possible).toEqual([]);
  });
});

describe("dedupe", () => {
  test("same source_ref is a certain duplicate: dropped and reported", () => {
    const r = dedupe([row({}), row({ name: "other" })]);
    expect(r.rows).toHaveLength(1);
    expect(r.certain).toEqual([{ source_ref: "osm:node/1", count: 2 }]);
  });
  test("shared phone / domain / name+city are flagged, never merged", () => {
    const r = dedupe([
      row({ source_ref: "osm:node/1", name: "الف", phone: "+987136000001" }),
      row({ source_ref: "osm:node/2", name: "ب", phone: "+987136000001", website: "https://a.test" }),
      row({ source_ref: "osm:node/3", name: "ج", website: "https://www.a.test/" }),
      row({ source_ref: "osm:node/4", name: "مطب دکتر ج" }),
      row({ source_ref: "osm:node/5", name: "ج", city: "مرودشت" }),
    ]);
    expect(r.rows).toHaveLength(5);
    expect(r.certain).toEqual([]);
    const by = Object.fromEntries(r.possible.map((p) => [p.reason, p.source_refs]));
    expect(by.phone).toEqual(["osm:node/1", "osm:node/2"]);
    expect(by.domain).toEqual(["osm:node/2", "osm:node/3"]);
    expect(by.name_city).toEqual(["osm:node/3", "osm:node/4"]);
  });
});
