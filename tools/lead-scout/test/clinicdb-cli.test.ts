import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CSV_COLUMNS } from "../src/schema.ts";
import { build } from "./helpers/clinicdb-fixture.ts";

async function run(args: string[]) {
  const out = join(mkdtempSync(join(tmpdir(), "leadscout-out-")), "out");
  const p = Bun.spawn(["bun", "src/cli.ts", ...args, "--out", out], { stdout: "pipe", stderr: "pipe", cwd: join(import.meta.dir, "..") });
  const [stdout, stderr] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  const code = await p.exited;
  return { code, stdout, stderr, out };
}

describe("argument validation", () => {
  const db = build([{ id: 1, name: "کلینیک یک", phones: ["07132345678"] }]);
  const cases: [string[], string][] = [
    [["--from-clinic-db", db, "--city", ""], "lead-scout: --city must not be empty"],
    [["--from-clinic-db", db, "--province", ""], "lead-scout: --province must not be empty"],
    [["--from-clinic-db", db, "--kinds", ""], "lead-scout: --kinds must not be empty"],
    [["--city", "شیراز"], "lead-scout: --city needs --from-clinic-db"],
    [["--province", "فارس"], "lead-scout: --province needs --from-clinic-db"],
    [["--kinds", "clinic"], "lead-scout: --kinds needs --from-clinic-db"],
  ];
  for (const [args, msg] of cases) {
    test(`exit2_${args.filter((a) => a !== db).join("_")}`, async () => {
      const r = await run(args);
      expect(r.code).toBe(2);
      expect(r.stdout).toBe("");
      expect(r.stderr).toBe(`${msg}\n`);
      expect(existsSync(join(r.out, "leads.csv"))).toBe(false);
    });
  }
});

describe("--from-clinic-db", () => {
  test("writes_csv_and_report", async () => {
    const db = build([
      { id: 1, name: "کلینیک یک", phones: ["07132345678"], website: "https://one.test" },
      { id: 2, name: "کلینیک دو", phones: ["09121234567"], website: null },
      { id: 3, name: "لابراتوار سه", kind: "lab", website: "https://three.test" },
    ]);
    const r = await run(["--from-clinic-db", db]);
    expect(r.code).toBe(0);
    const csv = readFileSync(join(r.out, "leads.csv"), "utf8");
    expect(csv.split("\r\n")[0]).toBe(CSV_COLUMNS.join(","));
    const report = JSON.parse(readFileSync(join(r.out, "report.json"), "utf8"));
    expect(report.source).toEqual({ name: "find-clinic export", path_basename: "clinics.db" });
    expect(report.counts).toMatchObject({
      csv_rows: 2,
      skipped_no_name: 0,
      skipped_other_kind: 1,
      mobile_only: 1,
      with_phone: 1,
      with_website: 1,
    });
    expect(JSON.parse(r.stdout.trim().split("\n")[0]!)).toMatchObject({ csv_rows: 2 });
  });

  test("restricted_rows_reach_no_output", async () => {
    const db = build([
      { id: 1, name: "کلینیک یک", phones: ["07132345678"], sources: ["osm"] },
      { id: 2, name: "کلینیک دو", phones: ["07133456789"], sources: ["osm", "exiryab"] },
    ]);
    const r = await run(["--from-clinic-db", db]);
    expect(r.code).toBe(0);
    const csv = readFileSync(join(r.out, "leads.csv"), "utf8");
    const report = readFileSync(join(r.out, "report.json"), "utf8");
    for (const s of ["کلینیک دو", "7133456789", "find-clinic:2"]) expect(csv + report + r.stdout + r.stderr).not.toContain(s);
    expect(JSON.parse(report).counts).toMatchObject({ csv_rows: 1, skipped_restricted_source: 1 });
  });

  test("reports_possible_duplicates", async () => {
    const shared = build([
      { id: 1, name: "الف", website: "https://same.test/a" },
      { id: 2, name: "ب", website: "https://www.same.test/b" },
    ]);
    const r = await run(["--from-clinic-db", shared]);
    const report = JSON.parse(readFileSync(join(r.out, "report.json"), "utf8"));
    expect(report.counts.csv_rows).toBe(2);
    expect(report.possible_duplicates.some((g: { reason: string; source_refs: string[] }) => g.reason === "domain" && g.source_refs.length === 2)).toBe(true);

    const same = build(
      [
        { id: 5, name: "الف", website: null },
        { id: 5, name: "الف", website: null },
      ],
      { allowDuplicateIds: true },
    );
    const r2 = await run(["--from-clinic-db", same]);
    const report2 = JSON.parse(readFileSync(join(r2.out, "report.json"), "utf8"));
    expect(report2.counts.csv_rows).toBe(1);
    expect(report2.certain_duplicates).toEqual([{ source_ref: "find-clinic:5", count: 2 }]);
  });

  test("console_shows_counts_only", async () => {
    const db = build([
      { id: 1, name: "کلینیک محرمانه", phones: ["07132345678"] },
      { id: 2, name: "دومین مطب", phones: ["07133456789"] },
    ]);
    const r = await run(["--from-clinic-db", db]);
    const all = r.stdout + r.stderr;
    for (const s of ["کلینیک محرمانه", "دومین مطب", "7132345678", "7133456789"]) expect(all).not.toContain(s);
  });

  test("bad_database_fails_cleanly", async () => {
    const dir = mkdtempSync(join(tmpdir(), "leadscout-bad-"));
    const empty = join(dir, "empty.db");
    writeFileSync(empty, "");
    const noTable = join(dir, "other.db");
    const o = new Database(noTable, { create: true });
    o.exec("CREATE TABLE other (x TEXT); INSERT INTO other VALUES ('secret-row')");
    o.close();
    for (const [path, msg] of [
      [join(dir, "missing.db"), "database not found"],
      [empty, "database is empty"],
      [noTable, "no clinics table"],
    ] as const) {
      const r = await run(["--from-clinic-db", path]);
      expect(r.code).toBe(2);
      expect(existsSync(join(r.out, "leads.csv"))).toBe(false);
      expect(r.stderr).toContain(msg);
      expect(r.stderr.trim().split("\n")).toHaveLength(1);
      expect(r.stderr + r.stdout).not.toContain("secret-row");
    }
  });

  test("reports_shared_landline_as_possible_duplicate", async () => {
    const db = build([
      { id: 1, name: "الف", phones: ["07132345678"], website: null },
      { id: 2, name: "ب", phones: ["07132345678"], website: null },
    ]);
    const r = await run(["--from-clinic-db", db]);
    expect(r.code).toBe(0);
    const report = JSON.parse(readFileSync(join(r.out, "report.json"), "utf8"));
    expect(report.counts.csv_rows).toBe(2);
    expect(
      report.possible_duplicates.some(
        (g: { reason: string; key: string; source_refs: string[] }) => g.reason === "phone" && g.key === "+987132345678" && g.source_refs.length === 2,
      ),
    ).toBe(true);
  });

  test("wrong_schema_and_garbage_files_fail_cleanly", async () => {
    const dir = mkdtempSync(join(tmpdir(), "leadscout-schema-"));
    const noProvince = join(dir, "noprovince.db");
    const a = new Database(noProvince, { create: true });
    a.exec(`CREATE TABLE clinics (id INTEGER PRIMARY KEY, name TEXT, name_en TEXT, kind TEXT, city TEXT, address TEXT, website TEXT, instagram TEXT, lat REAL, lon REAL, updated_at TEXT);
      CREATE TABLE clinic_phones (phone TEXT, clinic_id INTEGER); CREATE TABLE source_records (source TEXT, clinic_id INTEGER);
      INSERT INTO clinics (id, name, kind, city) VALUES (1, 'secret-row', 'clinic', 'x')`);
    a.close();
    const noPhones = join(dir, "nophones.db");
    const b = new Database(noPhones, { create: true });
    b.exec(`CREATE TABLE clinics (id INTEGER PRIMARY KEY, name TEXT, name_en TEXT, kind TEXT, city TEXT, province TEXT, address TEXT, website TEXT, instagram TEXT, lat REAL, lon REAL, updated_at TEXT);
      INSERT INTO clinics (id, name, kind, city) VALUES (1, 'secret-row', 'clinic', 'x')`);
    b.close();
    const garbage = join(dir, "garbage.db");
    writeFileSync(garbage, "this is secret-row, not a sqlite file\n".repeat(50));
    for (const [path, msg] of [
      [noProvince, "could not read the clinics table"],
      [noPhones, "could not read the clinics table"],
      [garbage, "not a readable SQLite database"],
    ] as const) {
      const r = await run(["--from-clinic-db", path]);
      expect(r.code).toBe(2);
      expect(existsSync(join(r.out, "leads.csv"))).toBe(false);
      expect(existsSync(join(r.out, "report.json"))).toBe(false);
      expect(r.stderr).toContain(msg);
      expect(r.stderr.trim().split("\n")).toHaveLength(1);
      expect(r.stderr + r.stdout).not.toContain("secret-row");
    }
  });
});
