import { describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build } from "./helpers/clinicdb-fixture.ts";

async function run(args: string[]) {
  const out = join(mkdtempSync(join(tmpdir(), "leadscout-out-")), "out");
  const p = Bun.spawn(["bun", "src/cli.ts", ...args, "--out", out], { stdout: "pipe", stderr: "pipe", cwd: join(import.meta.dir, "..") });
  const [stdout, stderr] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  const code = await p.exited;
  return { code, stdout, stderr, out };
}

const csvOf = (out: string) => readFileSync(join(out, "leads.csv"), "utf8");
const reportOf = (out: string) => JSON.parse(readFileSync(join(out, "report.json"), "utf8"));

describe("argument validation", () => {
  const db = build([{ id: 1, name: "کلینیک یک", phones: ["07132345678"] }]);
  const cases: [string, string[], string][] = [
    ["unknown_industry", ["--industry", "bakery"], "lead-scout: --industry must be one of: dental, surveying, engineering, salon, restaurant, law, mobile-shop, handicrafts"],
    ["permission_needs_db", ["--permission", "exiryab=ref"], "lead-scout: --permission needs --from-clinic-db"],
    ["permission_without_reference", ["--from-clinic-db", db, "--permission", "exiryab"], "lead-scout: --permission: a permission must be <source>=<reference>, both non-empty"],
    ["permission_for_open_source", ["--from-clinic-db", db, "--permission", "osm=anything"], "lead-scout: --permission: that source is already open; no permission is needed"],
    [
      "other_industry_with_clinic_db",
      ["--from-clinic-db", db, "--industry", "surveying"],
      "lead-scout: --industry surveying is not supported with --from-clinic-db (the find-clinic database holds dental clinics only)",
    ],
  ];
  for (const [name, args, msg] of cases) {
    test(name, async () => {
      const r = await run(args);
      expect(r.code).toBe(2);
      expect(r.stdout).toBe("");
      expect(r.stderr).toBe(`${msg}\n`);
      expect(existsSync(join(r.out, "leads.csv"))).toBe(false);
    });
  }

  test("print_query_follows_the_industry", async () => {
    const r = await run(["--print-query", "--industry", "surveying"]);
    expect(r.code).toBe(0);
    expect(r.stdout).toContain('nwr["office"="surveyor"](area.fars);');
    expect(r.stdout).not.toContain("dentist");
    const d = await run(["--print-query"]);
    expect(d.stdout).toContain('nwr["amenity"="dentist"](area.fars);');
  });
});

describe("source policy on the find-clinic path", () => {
  const rows = () =>
    build([
      { id: 1, name: "باز", phones: ["07132345678"], sources: ["osm"] },
      { id: 2, name: "محدود", phones: ["07132345679"], sources: ["exiryab"] },
      { id: 3, name: "بی‌منبع", phones: ["07132345680"], sources: [] },
    ]);

  test("restricted_and_unsourced_rows_are_left_out_and_counted_without_names", async () => {
    const r = await run(["--from-clinic-db", rows()]);
    expect(r.code).toBe(0);
    const counts = JSON.parse(r.stdout.trim().split("\n")[0]!);
    expect(counts).toMatchObject({ csv_rows: 1, skipped_restricted: 1, skipped_no_provenance: 1 });
    expect(reportOf(r.out).restricted_by_source).toEqual({ exiryab: 1 });
    expect(reportOf(r.out).permissions_recorded).toEqual([]);
    for (const text of [csvOf(r.out), r.stdout, r.stderr]) {
      expect(text).not.toContain("محدود");
      expect(text).not.toContain("بی‌منبع");
    }
  });

  test("a_recorded_permission_lets_the_source_through_and_is_on_the_row_and_in_the_report", async () => {
    const ref = "written reply 2026-12-23";
    const r = await run(["--from-clinic-db", rows(), "--permission", `exiryab=${ref}`]);
    expect(r.code).toBe(0);
    const counts = JSON.parse(r.stdout.trim().split("\n")[0]!);
    expect(counts).toMatchObject({ csv_rows: 2, skipped_restricted: 0, skipped_no_provenance: 1 });
    expect(csvOf(r.out)).toContain(`permission: exiryab=${ref}`);
    expect(reportOf(r.out).permissions_recorded).toEqual([{ source: "exiryab", reference: ref }]);
  });

  test("the_same_database_gives_the_same_csv_twice", async () => {
    const db = rows();
    const a = await run(["--from-clinic-db", db]);
    const b = await run(["--from-clinic-db", db]);
    expect(csvOf(a.out)).toBe(csvOf(b.out));
  });
});

describe("OpenStreetMap path, from a synthetic Overpass cache (no network)", () => {
  const elements = [
    { type: "node", id: 2, lat: 29.61, lon: 52.53, tags: { name: "دفتر نقشه‌برداری الف", office: "surveyor", phone: "071 3234 5678", website: "example.test" } },
    { type: "way", id: 1, center: { lat: 29.62, lon: 52.54 }, tags: { name: "مهندسین مشاور ب", office: "engineer", "addr:city": "شیراز" } },
    { type: "node", id: 3, lat: 29.6, lon: 52.5, tags: { office: "surveyor" } },
  ];
  const cacheOf = (els: unknown[]) => {
    const path = join(mkdtempSync(join(tmpdir(), "leadscout-cache-")), "overpass.json");
    writeFileSync(path, JSON.stringify({ osm3s: { timestamp_osm_base: "2026-12-01T00:00:00Z" }, elements: els }));
    return path;
  };

  test("rows_carry_the_industry_category_and_the_report_names_the_industry_and_query", async () => {
    const r = await run(["--industry", "surveying", "--cache", cacheOf(elements)]);
    expect(r.code).toBe(0);
    const csv = csvOf(r.out);
    expect(csv.match(/surveying office/g)).toHaveLength(2);
    expect(csv).not.toContain("dental clinic");
    const report = reportOf(r.out);
    expect(report.industry).toBe("surveying");
    expect(report.source.query).toContain('nwr["office"="surveyor"](area.fars);');
    expect(report.counts).toMatchObject({ csv_rows: 2, unnamed_skipped: 1 });
  });

  test("dental_is_still_the_default", async () => {
    const r = await run(["--cache", cacheOf(elements)]);
    expect(r.code).toBe(0);
    expect(csvOf(r.out).match(/dental clinic/g)).toHaveLength(2);
    expect(reportOf(r.out).industry).toBe("dental");
  });

  test("the_csv_does_not_depend_on_the_order_overpass_answers_in", async () => {
    const a = await run(["--industry", "surveying", "--cache", cacheOf(elements)]);
    const b = await run(["--industry", "surveying", "--cache", cacheOf([...elements].reverse())]);
    const again = await run(["--industry", "surveying", "--cache", cacheOf(elements)]);
    expect(csvOf(b.out)).toBe(csvOf(a.out));
    expect(csvOf(again.out)).toBe(csvOf(a.out));
  });

  test("stable_identities_survive_a_rerun", async () => {
    const a = await run(["--industry", "engineering", "--cache", cacheOf(elements)]);
    const refs = csvOf(a.out).match(/osm:(node|way|relation)\/\d+/g);
    expect(refs).toEqual(["osm:node/2", "osm:way/1"]);
  });
});
