// Turn the raw page stream from fetch.sh into data/licenses/.
// Usage: bun run normalize [--in .cache/raw-pages.jsonl] [--out ../../data/licenses] [--fetched-at ISO]
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildCatalogue, diffCatalogues, fromJsonl, toJsonl } from "./normalize.ts";

const args = process.argv.slice(2);
const opt = (name: string, dflt: string) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1]! : dflt;
};
const input = opt("--in", ".cache/raw-pages.jsonl");
const outDir = opt("--out", "../../data/licenses");
const fetchedAt = opt("--fetched-at", new Date().toISOString());

const cat = buildCatalogue(readFileSync(input, "utf8").split("\n"));
const gap = cat.reported_total - cat.licenses.length;
const dataPath = join(outDir, "mojavez.jsonl");

if (existsSync(dataPath)) {
  const d = diffCatalogues(fromJsonl(readFileSync(dataPath, "utf8")), cat.licenses);
  console.log(`diff vs previous: +${d.added.length} -${d.removed.length} retitled ${d.retitled.length}`);
  for (const c of d.added.slice(0, 20)) console.log(`  + ${c}`);
  for (const c of d.removed.slice(0, 20)) console.log(`  - ${c}`);
}

const byIssuer = new Map<string, number>();
for (const l of cat.licenses) {
  const k = l.issuers[0]?.name ?? "(none)";
  byIssuer.set(k, (byIssuer.get(k) ?? 0) + 1);
}

mkdirSync(outDir, { recursive: true });
writeFileSync(dataPath, toJsonl(cat.licenses));
writeFileSync(
  join(outDir, "meta.json"),
  JSON.stringify(
    {
      source: "https://mojavez.ir (درگاه ملی مجوزهای کشور), public search endpoint nlp/nama/search",
      fetched_at: fetchedAt,
      reported_total: cat.reported_total,
      rows: cat.licenses.length,
      gap,
      duplicates_dropped: cat.duplicates,
      invalid_rows: cat.invalid,
      by_first_issuer: Object.fromEntries([...byIssuer].sort((a, b) => b[1] - a[1])),
    },
    null,
    2,
  ) + "\n",
);
console.log(`rows=${cat.licenses.length} reported=${cat.reported_total} gap=${gap} dups=${cat.duplicates} invalid=${cat.invalid}`);
if (gap !== 0 || cat.invalid !== 0) process.exitCode = 2;
