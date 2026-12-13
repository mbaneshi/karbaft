import { describe, expect, test } from "bun:test";
import { buildCatalogue, diffCatalogues, fromJsonl, splitTags, toJsonl, toLicense } from "../src/normalize.ts";

const row = (code: string, title = `t${code}`, extra: Record<string, unknown> = {}) => ({
  Id: `id${code}`,
  Code: code,
  Title: title,
  Tags: "رستوران، غذا, کترینگ ،رستوران",
  isAnnouncement: "0",
  FirstOrganizationCode: "89000000",
  FirstOrganizationName: "اتحادیه صنفی",
  SecondOrganizationCode: null,
  SecondOrganizationName: null,
  ...extra,
});
const page = (total: number, p: number, data: unknown[]) => JSON.stringify({ total, size: 100, page: p, data });

describe("splitTags", () => {
  test("splits Persian and Latin commas, trims, drops duplicates and empties", () => {
    expect(splitTags("رستوران، غذا, کترینگ ،رستوران،  ")).toEqual(["رستوران", "غذا", "کترینگ"]);
  });
  test("null and empty give no tags", () => {
    expect(splitTags(null)).toEqual([]);
    expect(splitTags("")).toEqual([]);
  });
});

describe("toLicense", () => {
  test("keeps only issuers that have both code and name", () => {
    const l = toLicense(row("1", "پروانه  کسب رستوران", { SecondOrganizationCode: "42000000", SecondOrganizationName: "بانک مرکزی" }));
    expect(l.title).toBe("پروانه کسب رستوران");
    expect(l.issuers).toEqual([
      { code: "89000000", name: "اتحادیه صنفی" },
      { code: "42000000", name: "بانک مرکزی" },
    ]);
    expect(l.announcement).toBe(false);
  });
  test("announcement flag", () => {
    expect(toLicense(row("2", "x", { isAnnouncement: "1" })).announcement).toBe(true);
  });
});

describe("buildCatalogue", () => {
  test("dedupes by code, sorts, counts invalid rows", () => {
    const cat = buildCatalogue([page(3, 1, [row("b"), row("a")]), page(3, 2, [row("a"), { Code: "" }]), ""]);
    expect(cat.licenses.map((l) => l.code)).toEqual(["a", "b"]);
    expect(cat.duplicates).toBe(1);
    expect(cat.invalid).toBe(1);
    expect(cat.reported_total).toBe(3);
  });
  test("refuses a stream whose total changes mid-fetch", () => {
    expect(() => buildCatalogue([page(3, 1, []), page(4, 2, [])])).toThrow("total changed");
  });
  test("refuses empty input", () => {
    expect(() => buildCatalogue([""])).toThrow("no pages");
  });
});

describe("diff and jsonl", () => {
  test("round-trips and reports added, removed, retitled", () => {
    const before = buildCatalogue([page(2, 1, [row("a"), row("b")])]).licenses;
    const after = buildCatalogue([page(2, 1, [row("a", "new"), row("c")])]).licenses;
    expect(fromJsonl(toJsonl(before))).toEqual(before);
    expect(diffCatalogues(before, after)).toEqual({ added: ["c"], removed: ["b"], retitled: ["a"] });
  });
});
