import { describe, expect, test } from "bun:test";
import { buildQuery } from "../src/overpass.ts";
import { AREAS, DEFAULT_INDUSTRY, INDUSTRIES, areaOf, industryOf } from "../src/profiles.ts";

describe("industry profiles", () => {
  test("every profile has an id that matches its key, a category and selectors", () => {
    for (const [key, p] of Object.entries(INDUSTRIES)) {
      expect(p.id).toBe(key);
      expect(p.category.trim()).not.toBe("");
      expect(p.selectors.length).toBeGreaterThan(0);
      for (const s of p.selectors) expect(s.startsWith("nwr[")).toBe(true);
    }
  });

  test("categories are unique, so a CRM filter can tell industries apart", () => {
    const cats = Object.values(INDUSTRIES).map((p) => p.category);
    expect(new Set(cats).size).toBe(cats.length);
  });

  test("dental stays the default and keeps its category", () => {
    expect(DEFAULT_INDUSTRY).toBe("dental");
    expect(industryOf("dental")!.category).toBe("dental clinic");
  });

  test("unknown industry or area is undefined, never a silent fallback", () => {
    expect(industryOf("bakery")).toBeUndefined();
    expect(industryOf("")).toBeUndefined();
    expect(areaOf("atlantis")).toBeUndefined();
    expect(areaOf("fars")).toBe(AREAS.fars);
  });
});

describe("buildQuery", () => {
  test("the default query is exactly the original dental query", () => {
    expect(buildQuery()).toBe(`[out:json][timeout:120];
area["boundary"="administrative"]["admin_level"="4"]["name:en"~"^Fars( Province)?$"]->.fars;
(
  nwr["amenity"="dentist"](area.fars);
  nwr["healthcare"="dentist"](area.fars);
);
out center tags;`);
  });

  test("surveying and engineering queries use their own selectors, inside the same area", () => {
    const s = buildQuery("surveying");
    expect(s).toContain('nwr["office"="surveyor"](area.fars);');
    expect(s).toContain("out center tags");
    expect(s).not.toContain("dentist");
    const e = buildQuery("engineering");
    expect(e).toContain('nwr["office"="engineer"](area.fars);');
    expect(e).not.toContain("dentist");
    expect(e).not.toContain("surveyor");
  });

  test("each trade a pack exists for has its own profile and its own query", () => {
    const trades = {
      salon: ['nwr["shop"="hairdresser"](area.fars);', "salon"],
      restaurant: ['nwr["amenity"="restaurant"](area.fars);', "restaurant"],
      law: ['nwr["office"="lawyer"](area.fars);', "law office"],
      "mobile-shop": ['nwr["shop"="mobile_phone"](area.fars);', "mobile shop"],
      handicrafts: ['nwr["name"~"', "handicrafts shop"],
    } as const;
    for (const [id, [selector, category]] of Object.entries(trades)) {
      expect(industryOf(id)!.category).toBe(category);
      const q = buildQuery(id);
      expect(q).toContain(selector);
      expect(q).toContain("out center tags");
      expect(q).not.toContain("dentist");
      // No other trade's selectors leak into this query.
      for (const [other, p] of Object.entries(INDUSTRIES)) {
        if (other === id) continue;
        for (const s of p.selectors) expect(q).not.toContain(`${s}(area.fars);`);
      }
    }
  });

  test("a name typed with Arabic letters is found as the Persian spelling is", () => {
    const patterns = (id: string) =>
      industryOf(id)!.selectors.flatMap((s) => [...s.matchAll(/"name"~"([^"]+)"/g)].map((m) => new RegExp(m[1]!)));
    const found = (id: string, name: string) => patterns(id).some((re) => re.test(name));
    for (const [id, persian, arabic] of [
      ["handicrafts", "صنایع دستی نمونه", "صنايع دستي نمونه"],
      ["law", "موسسه حقوقی نمونه", "موسسه حقوقي نمونه"],
      ["law", "دفتر وکالت نمونه", "دفتر وكالت نمونه"],
      ["surveying", "نقشه برداری نمونه", "نقشه برداري نمونه"],
      ["engineering", "دفتر مهندسی نمونه", "دفتر مهندسي نمونه"],
    ] as const) {
      expect(found(id, persian)).toBe(true);
      expect(found(id, arabic)).toBe(true);
    }
  });

  test("a café is not a restaurant and a gift shop is not a handicrafts seller", () => {
    expect(buildQuery("restaurant")).not.toContain("cafe");
    expect(buildQuery("handicrafts")).not.toContain('"shop"');
  });

  test("an unknown industry or area throws instead of querying something else", () => {
    expect(() => buildQuery("bakery")).toThrow(/industry/);
    expect(() => buildQuery("dental", "atlantis")).toThrow(/area/);
  });
});
