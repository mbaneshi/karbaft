import { describe, expect, test } from "bun:test";
import { csvField, parseCsv, toCsv } from "../src/csv.ts";
import { CSV_COLUMNS, type BusinessRow } from "../src/schema.ts";

const r: BusinessRow = {
  name: 'کلینیک "نمونه", شعبه ۱',
  category: "dental clinic",
  city: "شیراز",
  district: "",
  address: "خط اول\nخط دوم",
  website: "https://a.test/",
  phone: "+987136000001",
  source: "osm",
  source_ref: "osm:node/1",
  collected_at: "2026-12-10T00:00:00.000Z",
  verification: "unverified",
  usage_restrictions: "ODbL: attribution required",
  notes: "=HYPERLINK(1)",
};

describe("csv", () => {
  test("header is the CRM import contract", () => {
    const [header] = parseCsv(toCsv([r]));
    expect(header).toEqual([...CSV_COLUMNS]);
    expect(header!.slice(0, 13)).toEqual([
      "name", "category", "city", "district", "address", "website", "phone",
      "source", "source_ref", "collected_at", "verification", "usage_restrictions", "notes",
    ]);
  });
  test("round-trips quotes, commas and newlines; contacts stay empty", () => {
    const rows = parseCsv(toCsv([r]));
    expect(rows).toHaveLength(2);
    const rec = Object.fromEntries(CSV_COLUMNS.map((c, i) => [c, rows[1]![i]]));
    expect(rec.name).toBe(r.name);
    expect(rec.address).toBe(r.address);
    expect(rec.phone).toBe("+987136000001");
    expect(rec.contact_name).toBe("");
    expect(rec.contact_phone).toBe("");
  });
  test("formula injection is neutralised, phone + prefix is not", () => {
    expect(csvField("=HYPERLINK(1)")).toBe("'=HYPERLINK(1)");
    expect(csvField("+987136000001")).toBe("+987136000001");
  });
});
