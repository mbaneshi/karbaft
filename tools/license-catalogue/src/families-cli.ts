// Classify every license into a family and write data/licenses/assignments.jsonl + coverage.json.
import { readFileSync, writeFileSync } from "node:fs";
import { classify, type FamilyRule } from "./classify.ts";
import { fromJsonl } from "./normalize.ts";

const dir = process.argv[2] ?? "../../data/licenses";
const rules = (JSON.parse(readFileSync(`${dir}/families.json`, "utf8")) as { families: FamilyRule[] }).families;
const lics = fromJsonl(readFileSync(`${dir}/mojavez.jsonl`, "utf8"));
const out = lics.map((l) => classify(l, rules));
const count = new Map<string, number>();
for (const a of out) count.set(a.family, (count.get(a.family) ?? 0) + 1);
const ordered = [...rules.map((r) => r.id), "unclassified"].map((id) => [id, count.get(id) ?? 0] as const);
const catchAll = new Set([...rules.filter((r) => r.catch_all).map((r) => r.id), "out-of-scope", "unclassified"]);
const specific = out.filter((a) => !catchAll.has(a.family)).length;
writeFileSync(`${dir}/assignments.jsonl`, out.map((a) => JSON.stringify(a)).join("\n") + "\n");
writeFileSync(
  `${dir}/coverage.json`,
  JSON.stringify({ total: out.length, specific_family: specific, unclassified: count.get("unclassified") ?? 0, by_family: Object.fromEntries(ordered) }, null, 2) + "\n",
);
console.log(`total=${out.length} specific=${specific} (${((100 * specific) / out.length).toFixed(1)}%) unclassified=${count.get("unclassified") ?? 0}`);
for (const [id, n] of ordered) console.log(`${String(n).padStart(5)}  ${id}`);
