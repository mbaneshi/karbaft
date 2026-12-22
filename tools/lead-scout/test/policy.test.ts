import { describe, expect, test } from "bun:test";
import { OPEN_SOURCES, checkSources, parsePermissions } from "../src/policy.ts";

describe("parsePermissions", () => {
  test("reads source=reference pairs, lowercasing the source", () => {
    expect(parsePermissions(["ExirYab=written reply 2026-12-23"])).toEqual([{ source: "exiryab", reference: "written reply 2026-12-23" }]);
  });
  test("keeps an equals sign inside the reference", () => {
    expect(parsePermissions(["x=a=b"])).toEqual([{ source: "x", reference: "a=b" }]);
  });
  test.each([["exiryab"], ["=ref"], ["exiryab="], ["exiryab=   "], ["a=line\nbreak"]])("rejects %p", (bad) => {
    expect(() => parsePermissions([bad])).toThrow();
  });
  test("an open source needs no permission, so granting one is refused as a mistake", () => {
    expect(() => parsePermissions(["osm=whatever"])).toThrow(/already/);
  });
});

describe("checkSources (fail closed)", () => {
  test("open sources pass", () => {
    expect(Object.keys(OPEN_SOURCES)).toEqual(["osm"]);
    const r = checkSources(["osm"], []);
    expect(r.ok).toBe(true);
    expect(r.blocked).toEqual([]);
  });
  test("overture is not open until its licence is verified and recorded", () => {
    expect(checkSources(["osm", "overture"], []).blocked).toEqual(["overture"]);
    expect(checkSources(["overture"], [{ source: "overture", reference: "licence checked" }]).ok).toBe(true);
  });
  test("an unknown source blocks the whole row", () => {
    const r = checkSources(["osm", "divar"], []);
    expect(r.ok).toBe(false);
    expect(r.blocked).toEqual(["divar"]);
  });
  test("no recorded source is no provenance: blocked", () => {
    const r = checkSources([], []);
    expect(r.ok).toBe(false);
    expect(r.noProvenance).toBe(true);
  });
  test("blank sources count as none", () => {
    expect(checkSources(["", "  "], []).noProvenance).toBe(true);
  });
  test("a recorded permission lets exactly that source through, and is reported as used", () => {
    const perm = [{ source: "exiryab", reference: "ref-1" }];
    const r = checkSources(["exiryab", "osm"], perm);
    expect(r.ok).toBe(true);
    expect(r.used).toEqual(perm);
    expect(checkSources(["exiryab", "divar"], perm).blocked).toEqual(["divar"]);
  });
  test("matching ignores case and surrounding spaces", () => {
    expect(checkSources([" OSM "], []).ok).toBe(true);
  });
});
