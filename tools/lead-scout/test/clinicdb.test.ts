import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { mkdtempSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readClinicRows } from "../src/clinicdb.ts";
import { toCsv } from "../src/csv.ts";

type Fx = {
  id: number;
  name: string;
  kind?: string;
  city?: string;
  province?: string | null;
  status?: string;
  notes?: string;
  phones?: string[];
  sources?: string[];
};

function build(fixtures: Fx[]): string {
  const path = join(mkdtempSync(join(tmpdir(), "clinicdb-")), "clinics.db");
  const db = new Database(path, { create: true });
  db.exec(`
    CREATE TABLE clinics (
      id INTEGER PRIMARY KEY, name TEXT NOT NULL, name_en TEXT, name_key TEXT NOT NULL,
      kind TEXT NOT NULL, city TEXT NOT NULL, address TEXT, website TEXT, instagram TEXT,
      lat REAL, lon REAL, status TEXT NOT NULL DEFAULT 'new', notes TEXT NOT NULL DEFAULT '',
      created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    CREATE TABLE clinic_phones (
      phone TEXT NOT NULL, clinic_id INTEGER NOT NULL REFERENCES clinics(id) ON DELETE CASCADE,
      PRIMARY KEY (phone, clinic_id)
    );
    CREATE TABLE source_records (
      source TEXT NOT NULL, source_id TEXT NOT NULL, clinic_id INTEGER NOT NULL REFERENCES clinics(id) ON DELETE CASCADE,
      raw TEXT NOT NULL, fetched_at TEXT NOT NULL DEFAULT (datetime('now')), PRIMARY KEY (source, source_id)
    );
    ALTER TABLE clinics ADD COLUMN province TEXT;
  `);
  for (const f of fixtures) {
    db.query(
      "INSERT INTO clinics (id, name, name_en, name_key, kind, city, province, address, website, instagram, lat, lon, status, notes, updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    ).run(
      f.id, f.name, "Test Clinic", f.name, f.kind ?? "clinic", f.city ?? "شیراز", f.province === undefined ? "فارس" : f.province,
      "خیابان تست", "https://example.test", "testclinic", 29.61, 52.53, f.status ?? "new", f.notes ?? "", "2026-12-01 10:30:00",
    );
    for (const p of f.phones ?? []) db.query("INSERT INTO clinic_phones (phone, clinic_id) VALUES (?,?)").run(p, f.id);
    for (const [i, s] of (f.sources ?? []).entries())
      db.query("INSERT INTO source_records (source, source_id, clinic_id, raw) VALUES (?,?,?,'{}')").run(s, `${s}-${f.id}-${i}`, f.id);
  }
  db.close();
  return path;
}

describe("clinicdb", () => {
  test("maps_a_clinic_with_provenance", () => {
    const { rows } = readClinicRows(build([{ id: 7, name: "کلینیک تست", phones: ["07132345678"], sources: ["osm", "divar", "osm"] }]));
    expect(rows).toHaveLength(1);
    const r = rows[0]!;
    expect(r.source).toBe("import");
    expect(r.source_ref).toBe("find-clinic:7");
    expect(r.verification).toBe("unverified");
    expect(r.category).toBe("dental clinic");
    expect(new Date(r.collected_at).toISOString()).toBe("2026-12-01T10:30:00.000Z");
    expect(r.usage_restrictions).toContain("ODbL");
    expect(r.usage_restrictions).toContain("find-clinic export; upstream: divar, osm");
    expect(r.district).toBe("");
    expect(r.notes).toBe("name_en=Test Clinic; instagram=testclinic; lat=29.61; lon=52.53");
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
