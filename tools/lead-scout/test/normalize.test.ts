import { describe, expect, test } from "bun:test";
import { OverpassResponse, BusinessRow } from "../src/schema.ts";
import {
  cleanText,
  cleanWebsite,
  cityOf,
  nameKey,
  normalizePhone as normalisePhoneSafe,
  normaliseOsm,
  pickBusinessPhone,
} from "../src/normalize.ts";

const fixture = OverpassResponse.parse(await Bun.file(`${import.meta.dir}/fixtures/overpass-synthetic.json`).json());
const T = "2026-12-10T00:00:00.000Z";
const byId = (id: number) => fixture.elements.find((e) => e.id === id)!;

describe("parsing", () => {
  test("Overpass fixture parses with Zod", () => {
    expect(fixture.elements).toHaveLength(6);
  });
  test("rejects a malformed response", () => {
    expect(() => OverpassResponse.parse({ elements: [{ type: "node" }] })).toThrow();
  });
});

describe("text and phones", () => {
  test("Persian/Arabic digits and letters are normalised", () => {
    expect(cleanText("كلينيك  ۴۰۳ ٧")).toBe("کلینیک 403 7");
  });
  test("landline vs mobile", () => {
    expect(normalisePhoneSafe("+98 71 3600 0001")).toEqual({ e164: "+987136000001", kind: "landline" });
    expect(normalisePhoneSafe("۰۷۱۳۶۰۰۰۰۰۱")).toEqual({ e164: "+987136000001", kind: "landline" });
    expect(normalisePhoneSafe("09170000003").kind).toBe("mobile");
    expect(normalisePhoneSafe("12345").kind).toBe("invalid");
  });
  test("business phone skips mobiles", () => {
    expect(pickBusinessPhone("+98 917 000 0001;+98 71 3600 0001")).toBe("+987136000001");
    expect(pickBusinessPhone("09170000003")).toBe("");
  });
});

describe("websites, city, name key", () => {
  test("a social link in one tag does not hide the real site in the other", () => {
    const el = { type: "node" as const, id: 1, tags: { name: "x", website: "https://instagram.com/x", "contact:website": "https://real.test" } };
    expect(normaliseOsm(el, "2026-12-10T00:00:00.000Z")!.row.website).toBe("https://real.test/");
  });
  test("website gets a scheme; social URLs are not websites", () => {
    expect(cleanWebsite("example-clinic.test")).toBe("https://example-clinic.test/");
    expect(cleanWebsite("https://instagram.com/x")).toBe("");
  });
  test("city from tag, else Shiraz by position", () => {
    expect(cityOf({ "addr:city": "شهر شیراز" }, null, null)).toBe("شیراز");
    expect(cityOf({}, 29.65, 52.48)).toBe("شیراز");
    expect(cityOf({}, 30.2, 52.9)).toBe("");
  });
  test("name key ignores spacing, ZWNJ, Arabic letters and generic words", () => {
    expect(nameKey("کلينيك دندان‌پزشکی نمونه")).toBe(nameKey("کلینیک دندانپزشکی  نمونه"));
  });
});

describe("normaliseOsm", () => {
  test("full row with provenance; personal tags ignored", () => {
    const n = normaliseOsm(byId(1001), T)!;
    expect(BusinessRow.parse(n.row)).toEqual(n.row);
    expect(n.row).toMatchObject({
      name: "کلینیک دندانپزشکی نمونه",
      category: "dental clinic",
      city: "شیراز",
      address: "خیابان نمونه، واحد 403",
      website: "https://example-clinic.test/",
      phone: "+987136000001",
      source: "osm",
      source_ref: "osm:node/1001",
      collected_at: T,
      verification: "unverified",
    });
    expect(n.row.usage_restrictions).toContain("ODbL");
    const all = JSON.stringify(n);
    expect(all).not.toContain("someone@example.test");
    expect(all).not.toContain("9170000002");
    expect(all).not.toContain("Somebody");
  });
  test("way uses its center; Persian-digit phone kept", () => {
    const n = normaliseOsm(byId(2002), T)!;
    expect(n.row.source_ref).toBe("osm:way/2002");
    expect(n.extra.lat).toBe(29.65);
    expect(n.row.phone).toBe("+987136000001");
  });
  test("mobile-only phone dropped; social website moved to social links", () => {
    expect(normaliseOsm(byId(3003), T)!.row.phone).toBe("");
    const other = normaliseOsm(byId(4004), T)!;
    expect(other.row.website).toBe("");
    expect(other.row.city).toBe("مرودشت");
    expect(other.extra.in_shiraz).toBe(false);
    expect(other.extra.social_links).toEqual(["https://instagram.com/some.clinic"]);
  });
  test("unnamed element skipped; English-only name used", () => {
    expect(normaliseOsm(byId(5005), T)).toBeNull();
    const n = normaliseOsm(byId(6006), T)!;
    expect(n.row.name).toBe("English Only Dental");
    expect(n.row.source_ref).toBe("osm:relation/6006");
    expect(n.row.address).toBe("Shiraz, Sample St");
  });
});
