import { describe, expect, test } from "bun:test";
import { statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readClinicRows } from "../src/clinicdb.ts";
import { toCsv } from "../src/csv.ts";

import { build } from "./helpers/clinicdb-fixture.ts";

describe("clinicdb", () => {
  test("a blank source counts as no source, and a row with no source is left out (fail closed)", () => {
    const res = readClinicRows(
      build([
        { id: 9, name: "منبع خالی", sources: [""] },
        { id: 8, name: "بدون منبع", sources: [] },
      ]),
    );
    expect(res.rows).toHaveLength(0);
    expect(res.skipped.no_provenance).toBe(2);
    expect(res.skipped.restricted).toBe(0);
  });

  test("maps_a_clinic_with_provenance", () => {
    const { rows } = readClinicRows(build([{ id: 7, name: "کلینیک تست", phones: ["07132345678"], sources: ["osm", "osm"] }]));
    expect(rows).toHaveLength(1);
    const r = rows[0]!;
    expect(r.source).toBe("import");
    expect(r.source_ref).toBe("find-clinic:7");
    expect(r.verification).toBe("unverified");
    expect(r.category).toBe("dental clinic");
    expect(new Date(r.collected_at).toISOString()).toBe("2026-12-01T10:30:00.000Z");
    expect(r.usage_restrictions).toContain("ODbL");
    expect(r.usage_restrictions).toContain("find-clinic export; upstream: osm");
    expect(r.district).toBe("");
    expect(r.notes).toBe("name_en=Test Clinic; instagram=testclinic; lat=29.61; lon=52.53");
  });

  test("a row that names a source which is not open is left out and counted per source", () => {
    const res = readClinicRows(
      build([
        { id: 1, name: "باز", sources: ["osm"] },
        { id: 2, name: "محدود", sources: ["exiryab"] },
        { id: 3, name: "ترکیبی", sources: ["osm", "exiryab"] },
        { id: 4, name: "ناشناخته", sources: ["divar"] },
        { id: 5, name: "اورچر", sources: ["overture"] },
      ]),
    );
    expect(res.rows.map((r) => r.source_ref)).toEqual(["find-clinic:1"]);
    expect(res.skipped.restricted).toBe(4);
    expect(res.restricted_by_source).toEqual({ exiryab: 2, divar: 1, overture: 1 });
  });

  test("a recorded permission lets that source through and puts the reference on the row", () => {
    const path = build([
      { id: 2, name: "محدود", sources: ["exiryab"] },
      { id: 4, name: "ناشناخته", sources: ["divar"] },
    ]);
    const res = readClinicRows(path, { permissions: [{ source: "exiryab", reference: "written reply, ref 12" }] });
    expect(res.rows.map((r) => r.source_ref)).toEqual(["find-clinic:2"]);
    expect(res.rows[0]!.usage_restrictions).toContain("permission: exiryab=written reply, ref 12");
    expect(res.restricted_by_source).toEqual({ divar: 1 });
  });

  test("the category can be set by the caller, and defaults to dental", () => {
    const path = build([{ id: 1, name: "الف" }]);
    expect(readClinicRows(path).rows[0]!.category).toBe("dental clinic");
    expect(readClinicRows(path, { category: "surveying office" }).rows[0]!.category).toBe("surveying office");
  });

  test("landline_only_in_phone", () => {
    const res = readClinicRows(
      build([
        { id: 1, name: "الف", phones: ["09121234567", "07132345678"] },
        { id: 2, name: "ب", phones: ["09121234568"] },
      ]),
    );
    expect(res.rows.find((r) => r.source_ref === "find-clinic:1")!.phone).toBe("+987132345678");
    expect(res.rows.find((r) => r.source_ref === "find-clinic:2")!.phone).toBe("");
    expect(res.mobile_only).toBe(1);
  });

  test("private_columns_never_exported", () => {
    const { rows } = readClinicRows(build([{ id: 1, name: "الف", status: "replied", notes: "SECRET-NOTE", phones: ["09121234567"] }]));
    const json = JSON.stringify(rows);
    expect(json).not.toContain("SECRET-NOTE");
    expect(json).not.toContain("replied");
    expect(json).not.toContain("9121234567");
  });

  test("formula_names_are_neutralised", () => {
    const { rows } = readClinicRows(build([{ id: 1, name: '=HYPERLINK("x")' }]));
    expect(rows).toHaveLength(1);
    expect(toCsv(rows)).toContain(`"'=HYPERLINK(""x"")"`);
  });

  test("other_kinds_are_excluded_and_counted", () => {
    const path = build([
      { id: 1, name: "الف" },
      { id: 2, name: "لابراتوار", kind: "lab" },
    ]);
    const a = readClinicRows(path);
    expect(a.rows.map((r) => r.source_ref)).toEqual(["find-clinic:1"]);
    expect(a.skipped.other_kind).toBe(1);
    const b = readClinicRows(path, { kinds: ["clinic", "office", "lab"] });
    expect(b.rows).toHaveLength(2);
    expect(b.skipped.other_kind).toBe(0);
  });

  test("filters_by_city_and_province", () => {
    const path = build([
      { id: 1, name: "الف" },
      { id: 2, name: "ب", city: "مرودشت" },
      { id: 3, name: "ج", city: "اصفهان", province: "اصفهان" },
    ]);
    expect(readClinicRows(path, { city: "شیراز" }).rows.map((r) => r.source_ref)).toEqual(["find-clinic:1"]);
    expect(readClinicRows(path, { province: "فارس" }).rows).toHaveLength(2);
    expect(readClinicRows(path, { province: "فارس", city: "مرودشت" }).rows).toHaveLength(1);
  });

  test("opens_read_only", () => {
    const path = build([{ id: 1, name: "الف" }]);
    const before = statSync(path);
    readClinicRows(path);
    const after = statSync(path);
    expect(after.size).toBe(before.size);
    expect(after.mtimeMs).toBe(before.mtimeMs);
    const bad = join(tmpdir(), "does-not-exist-clinicdb.db");
    expect(() => readClinicRows(bad)).toThrow(Error);
    try {
      readClinicRows(bad);
    } catch (e) {
      expect((e as Error).message).not.toContain("الف");
    }
  });
});
