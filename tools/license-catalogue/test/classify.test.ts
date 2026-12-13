import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { classify, isGuild, norm, UNCLASSIFIED, type FamilyRule } from "../src/classify.ts";
import { fromJsonl } from "../src/normalize.ts";
import type { License } from "../src/schema.ts";

const lic = (title: string, tags: string[] = []): License => ({ code: "x", portal_id: "1", title, tags, issuers: [], announcement: false });
const rules: FamilyRule[] = [
  { id: "oos", fa: "", en: "", title: ["بانک"], guild_exempt: true },
  { id: "food", fa: "", en: "", title: ["آش="], late: ["پزی"], tags: ["خدمات غذایی"] },
  { id: "craft", fa: "", en: "", title: ["ساز="] },
  { id: "any", fa: "", en: "", title: ["پروانه کسب"], catch_all: true },
];

describe("norm", () => {
  test("unifies Arabic forms and half-spaces", () => {
    expect(norm("كيف‌دوزي، (تهران)")).toBe("کیف دوزی تهران");
  });
});

describe("classify", () => {
  test("whole-word keywords do not match longer words", () => {
    expect(classify(lic("پروانه کسب فروش آشامیدنی"), rules).family).toBe("any");
    expect(classify(lic("پروانه کسب آش و حلیم"), rules).family).toBe("food");
    expect(classify(lic("پروانه کسب درب سازی"), rules).family).toBe("any");
  });
  test("late keywords lose to title keywords, beat tags and catch-alls", () => {
    expect(classify(lic("پروانه کسب فرنی پزی"), rules)).toMatchObject({ family: "food", by: "late" });
  });
  test("tags beat catch-alls", () => {
    expect(classify(lic("پروانه کسب چیزی", ["خدمات غذایی"]), rules)).toMatchObject({ family: "food", by: "tag" });
  });
  test("guild licences skip guild-exempt families", () => {
    expect(isGuild("پروانه کسب فروش لوازم بانک")).toBe(true);
    expect(classify(lic("پروانه کسب فروش لوازم بانک"), rules).family).toBe("any");
    expect(classify(lic("تاسیس بانک"), rules).family).toBe("oos");
  });
  test("nothing matched → unclassified", () => {
    expect(classify(lic("فرودگاه"), rules).family).toBe(UNCLASSIFIED);
  });
});

describe("committed data", () => {
  const dir = `${import.meta.dir}/../../../data/licenses`;
  const doc = JSON.parse(readFileSync(`${dir}/families.json`, "utf8")) as {
    families: (FamilyRule & { sheet?: { day_one: string[]; later: string[] } })[];
    use_cases: Record<string, unknown>;
  };
  const lics = fromJsonl(readFileSync(`${dir}/mojavez.jsonl`, "utf8"));

  test("family ids are unique", () => {
    const ids = doc.families.map((f) => f.id);
    expect(new Set(ids).size).toBe(ids.length);
  });
  test("every license gets exactly one family, and at most 1% stay unclassified", () => {
    const out = lics.map((l) => classify(l, doc.families));
    expect(out.length).toBe(lics.length);
    expect(out.filter((a) => a.family === UNCLASSIFIED).length).toBeLessThanOrEqual(Math.ceil(lics.length / 100));
  });
  test("assignments.jsonl is up to date with the rules", () => {
    const committed = readFileSync(`${dir}/assignments.jsonl`, "utf8").trim().split("\n").map((l) => JSON.parse(l));
    expect(committed).toEqual(lics.map((l) => classify(l, doc.families)));
  });
  test("every business family has a sheet whose use cases exist", () => {
    for (const f of doc.families) {
      if (f.id === "out-of-scope" || f.id === "institution") continue;
      expect(f.sheet, f.id).toBeDefined();
      for (const u of [...f.sheet!.day_one, ...f.sheet!.later]) expect(doc.use_cases[u], `${f.id}:${u}`).toBeDefined();
    }
  });
});
