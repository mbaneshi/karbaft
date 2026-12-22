import { Database } from "bun:sqlite";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export type Fx = {
  id: number;
  name: string;
  kind?: string;
  city?: string;
  province?: string | null;
  status?: string;
  notes?: string;
  phones?: string[];
  sources?: string[];
  website?: string | null;
};

let seq = 0;

export function build(fixtures: Fx[], opts: { allowDuplicateIds?: boolean } = {}): string {
  const path = join(mkdtempSync(join(tmpdir(), "clinicdb-")), "clinics.db");
  const db = new Database(path, { create: true });
  const idCol = opts.allowDuplicateIds ? "id INTEGER" : "id INTEGER PRIMARY KEY";
  db.exec(`
    CREATE TABLE clinics (
      ${idCol}, name TEXT NOT NULL, name_en TEXT, name_key TEXT NOT NULL,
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
      "خیابان تست", f.website === undefined ? "https://example.test" : f.website, "testclinic", 29.61, 52.53, f.status ?? "new", f.notes ?? "", "2026-12-01 10:30:00",
    );
    for (const p of f.phones ?? []) db.query("INSERT INTO clinic_phones (phone, clinic_id) VALUES (?,?)").run(p, f.id);
    for (const [i, s] of (f.sources ?? ["osm"]).entries())
      db.query("INSERT INTO source_records (source, source_id, clinic_id, raw) VALUES (?,?,?,'{}')").run(s, `${s}-${f.id}-${i}-${seq++}`, f.id);
  }
  db.close();
  return path;
}
