// The founder's review page for the proof site (UI primitives stage 5e):
// reads pixel-check's report-light.json and report-dark.json and the notes
// in proof.json, writes index.html beside the screenshots: one row per page,
// width and mode, today and data side by side, the diff on demand, the
// percent of pixels that differ (a report, never a verdict) and what is
// known to differ. No external asset; the only script toggles the diffs.
// Usage: bun run side-by-side.ts --dir <pixel-check out dir> --config proof.json
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const arg = (k: string) => { const i = args.indexOf(k); return i >= 0 ? args[i + 1] : undefined; };
const dir = arg("--dir");
const cfgPath = arg("--config");
if (!dir || !cfgPath) { console.error("usage: --dir <out> --config <proof.json>"); process.exit(2); }
const cfg = JSON.parse(readFileSync(cfgPath, "utf8"));
const notes = new Map<string, string>(cfg.pages.map((p: any) => [p.name, p.notes ?? ""]));
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);

const rows: any[] = [];
for (const mode of ["light", "dark"]) {
  const f = `${dir}/report-${mode}.json`;
  if (existsSync(f)) rows.push(...JSON.parse(readFileSync(f, "utf8")));
}
rows.sort((a, b) => a.page.localeCompare(b.page) || a.width - b.width || String(a.mode).localeCompare(String(b.mode)));

const table = rows.map((r) => `<tr><td>${esc(r.page)}</td><td>${r.width}</td><td>${esc(r.mode ?? "")}</td><td>${r.error ? "error" : r.differ_pct.toFixed(2) + "%"}</td><td>${esc(notes.get(r.page) ?? "")}</td></tr>`).join("\n");
const blocks = rows.filter((r) => !r.error).map((r) => `<section>
<h2>${esc(r.page)} · ${r.width} px · ${esc(r.mode)} · ${r.differ_pct.toFixed(2)}% of pixels differ</h2>
<p class="note">${esc(notes.get(r.page) ?? "")}</p>
<div class="pair"><figure><figcaption>${esc(r.sides?.live ?? "today")}</figcaption><img src="${esc(r.files.live)}" alt="" loading="lazy"></figure>
<figure><figcaption>${esc(r.sides?.local ?? "data")}</figcaption><img src="${esc(r.files.local)}" alt="" loading="lazy"></figure>
<figure class="diff" hidden><figcaption>diff (red: differs)</figcaption><img src="${esc(r.files.diff)}" alt="" loading="lazy"></figure></div>
<button type="button" data-diff>Show the diff</button>
</section>`).join("\n");

const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>The proof site: today beside data</title>
<style>
body{font:15px/1.5 system-ui,sans-serif;margin:0 auto;max-width:110rem;padding:1.5rem;color:#1c2430;background:#fafafa}
table{border-collapse:collapse;margin-block:1rem 2rem}td,th{border:1px solid #ccc;padding:.3rem .6rem;text-align:start;vertical-align:top}
section{border-block-start:1px solid #ccc;padding-block:1rem}
.pair{display:flex;gap:1rem;align-items:flex-start;overflow-x:auto}
figure{margin:0;flex:0 0 auto;max-inline-size:48%}figure img{max-inline-size:100%;border:1px solid #ddd}
.note{color:#555}button{font:inherit;padding:.3rem .8rem}
</style></head><body>
<h1>The proof site: today beside data</h1>
<p>Left: today (the storefront package with a neutral overlay, or houshkar.ir's pack version 1). Right: data alone on the new primitives, no theme package. The percent counts pixels whose colour differs by more than 24/255 in any channel, plus rows one page has and the other lacks. It is a report, not a verdict: the eye decides. Content is checked by code (crates/server/tests/proof_site.rs: the_storefront_proof_pages_show_todays_content, houshkar_v2_keeps_every_text_link_and_form_of_today).</p>
<table><thead><tr><th>Page</th><th>Width</th><th>Mode</th><th>Differs</th><th>Known</th></tr></thead><tbody>
${table}
</tbody></table>
${blocks}
<script>document.addEventListener("click",e=>{const b=e.target.closest("[data-diff]");if(!b)return;const f=b.previousElementSibling.querySelector(".diff");f.hidden=!f.hidden;b.textContent=f.hidden?"Show the diff":"Hide the diff"})</script>
</body></html>
`;
writeFileSync(`${dir}/index.html`, html);
console.log(`${dir}/index.html (${rows.length} rows)`);
