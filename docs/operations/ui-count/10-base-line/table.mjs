// Prints the report's tables from the two result files:
//   node docs/operations/ui-count/10-base-line/table.mjs
import { readFileSync } from 'node:fs';
const read = (f) => JSON.parse(readFileSync(new URL(f, import.meta.url), 'utf8'));
const loaded = read('./loaded.json');
const states = read('./states.json');
const n = (x) => x.toLocaleString('en-US');
const bad = ['serious', 'critical'];
const count = (view, pick) => (view.problem ? null : view.axe.filter((v) => pick(bad.includes(v.impact))).length);
const both = (views, pick) => {
	const [a, b] = ['1280-light', '360-dark'].map((v) => count(views[v], pick));
	return `${a ?? 'not opened'} / ${b ?? 'not opened'}`;
};
console.log('| route | script gzip | style gzip | axe serious and critical | axe others | own waiting | own empty | own error |\n|---|---:|---:|---:|---:|---:|---:|---:|');
for (const [route, r] of Object.entries(loaded.routes)) {
	const s = states.routes[route]?.own;
	const why = r.views['1280-light'].problem;
	const size = why ? [`not opened: ${why}`, 'not opened'] : [n(r.js.gzip), n(r.css.gzip)];
	console.log(`| \`${route}\` | ${size.join(' | ')} | ${both(r.views, (b) => b)} | ${both(r.views, (b) => !b)} | ${s ? `${s.waiting} | ${s.empty} | ${s.error}` : '– | – | –'} |`);
}
console.log('\n**axe rules broken**\n\n| rule | severity | view | routes (elements) |\n|---|---|---|---|');
const rules = {};
for (const [route, r] of Object.entries(loaded.routes)) for (const [view, v] of Object.entries(r.views)) for (const a of v.axe ?? []) (rules[`${a.rule} | ${a.impact} | ${view}`] ??= []).push(`\`${route}\` (${a.elements})`);
for (const [k, v] of Object.entries(rules)) console.log(`| ${k} | ${v.join(', ')} |`);
const unsure = {};
for (const r of Object.values(loaded.routes)) for (const u of new Set(Object.values(r.views).flatMap((v) => (v.unsure ?? []).map((x) => x.split(':')[0])))) unsure[u] = (unsure[u] ?? 0) + 1;
console.log(`\naxe could not decide (routes): ${Object.entries(unsure).map(([k, v]) => `${k} ${v}`).join(', ')}`);
const list = (o, p) => Object.entries(o).filter(([, r]) => p(r)).map(([k]) => `\`${k}\``).join(', ');
console.log(`\nOpened with nothing in it (the shared empty state shows): ${list(loaded.routes, (r) => r.views['1280-light'].empty)}`);
console.log(`\nWider than the window: ${Object.entries(loaded.routes).flatMap(([k, r]) => Object.entries(r.views).filter(([, v]) => v.wider > 0).map(([w, v]) => `\`${k}\` ${w} by ${v.wider} px`)).join(', ') || 'none'}`);
const t = states.totals;
console.log('\n| where | files read | waiting | empty | error |\n|---|---:|---:|---:|---:|');
for (const [k, label] of [['pages', 'route pages'], ['parts', 'components beside a route'], ['lib', 'shared components outside the kit'], ['all', 'all']]) console.log(`| ${label} | ${t[k].files} | ${['waiting', 'empty', 'error'].map((x) => `${t[k].places[x]} in ${t[k].filesWith[x]}`).join(' | ')} |`);
const gz = Object.values(loaded.routes).filter((r) => r.js.gzip).map((r) => r.js.gzip + r.css.gzip).sort((a, b) => a - b);
const js = Object.entries(loaded.routes).map(([k, r]) => [k, r.js.gzip, r.js.raw]).sort((a, b) => a[1] - b[1]);
console.log(`\nshared ${JSON.stringify(loaded.shared)}\nmedian ${n(gz[gz.length >> 1])}, script least ${js[0]}, most ${js.at(-1)}; own beyond shared: least ${n(js[0][1] - loaded.shared.everyRoute.js.gzip)}, most ${n(js.at(-1)[1] - loaded.shared.everyRoute.js.gzip)}`);
