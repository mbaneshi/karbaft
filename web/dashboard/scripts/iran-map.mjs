#!/usr/bin/env node
/**
 * Build the Iran province map for the dashboard kit (`IranMap`, issue #87).
 *
 * Source: Natural Earth 1:10m "Admin 1 – States, Provinces" (public domain,
 * https://www.naturalearthdata.com), the GeoJSON published in the
 * natural-earth-vector repository. Iran's 31 provinces are projected
 * (equirectangular, scaled by cos 32.5°), simplified (Douglas–Peucker) and
 * written as SVG path data keyed by the ISO 3166-2 codes Bazdid uses (the
 * same table as `crates/server/assets/geo/build.mjs`).
 *
 *   node scripts/iran-map.mjs <ne_10m_admin_1_states_provinces.geojson>
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const src = process.argv[2];
if (!src) {
	console.error('usage: node scripts/iran-map.mjs <ne_10m_admin_1_states_provinces.geojson>');
	process.exit(2);
}

// Natural Earth English name → [ISO 3166-2 code, Persian name]
const PROVINCES = {
	Markazi: ['IR-00', 'مرکزی'],
	Gilan: ['IR-01', 'گیلان'],
	Mazandaran: ['IR-02', 'مازندران'],
	'East Azerbaijan': ['IR-03', 'آذربایجان شرقی'],
	'West Azerbaijan': ['IR-04', 'آذربایجان غربی'],
	Kermanshah: ['IR-05', 'کرمانشاه'],
	Khuzestan: ['IR-06', 'خوزستان'],
	Fars: ['IR-07', 'فارس'],
	Kerman: ['IR-08', 'کرمان'],
	'Razavi Khorasan': ['IR-09', 'خراسان رضوی'],
	Isfahan: ['IR-10', 'اصفهان'],
	'Sistan and Baluchestan': ['IR-11', 'سیستان و بلوچستان'],
	Kurdistan: ['IR-12', 'کردستان'],
	Hamadan: ['IR-13', 'همدان'],
	'Chaharmahal and Bakhtiari': ['IR-14', 'چهارمحال و بختیاری'],
	Lorestan: ['IR-15', 'لرستان'],
	Ilam: ['IR-16', 'ایلام'],
	'Kohgiluyeh and Boyer-Ahmad': ['IR-17', 'کهگیلویه و بویراحمد'],
	Bushehr: ['IR-18', 'بوشهر'],
	Zanjan: ['IR-19', 'زنجان'],
	Semnan: ['IR-20', 'سمنان'],
	Yazd: ['IR-21', 'یزد'],
	Hormozgan: ['IR-22', 'هرمزگان'],
	Tehran: ['IR-23', 'تهران'],
	Ardabil: ['IR-24', 'اردبیل'],
	Qom: ['IR-25', 'قم'],
	Qazvin: ['IR-26', 'قزوین'],
	Golestan: ['IR-27', 'گلستان'],
	'North Khorasan': ['IR-28', 'خراسان شمالی'],
	'South Khorasan': ['IR-29', 'خراسان جنوبی'],
	Alborz: ['IR-30', 'البرز']
};

const WIDTH = 600;
const TOLERANCE = 0.55; // in output units
const K = Math.cos((32.5 * Math.PI) / 180);

const geo = JSON.parse(readFileSync(src, 'utf8'));
const features = geo.features.filter((f) => f.properties.adm0_a3 === 'IRN');
if (features.length !== 31) throw new Error(`expected 31 provinces, found ${features.length}`);

let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
const proj = ([lon, lat]) => [lon * K, -lat];
const rings = (g) => (g.type === 'Polygon' ? [g.coordinates] : g.coordinates);
for (const f of features)
	for (const poly of rings(f.geometry))
		for (const ring of poly)
			for (const p of ring) {
				const [x, y] = proj(p);
				minX = Math.min(minX, x); maxX = Math.max(maxX, x);
				minY = Math.min(minY, y); maxY = Math.max(maxY, y);
			}
const scale = WIDTH / (maxX - minX);
const HEIGHT = Math.ceil((maxY - minY) * scale);
const toView = (p) => {
	const [x, y] = proj(p);
	return [(x - minX) * scale, (y - minY) * scale];
};

function simplify(pts, tol) {
	if (pts.length < 4) return pts;
	const keep = new Uint8Array(pts.length);
	keep[0] = keep[pts.length - 1] = 1;
	const stack = [[0, pts.length - 1]];
	while (stack.length) {
		const [a, b] = stack.pop();
		const [ax, ay] = pts[a], [bx, by] = pts[b];
		const dx = bx - ax, dy = by - ay, len = Math.hypot(dx, dy) || 1;
		let best = -1, bestD = 0;
		for (let i = a + 1; i < b; i++) {
			const d = Math.abs(dy * pts[i][0] - dx * pts[i][1] + bx * ay - by * ax) / len;
			if (d > bestD) { bestD = d; best = i; }
		}
		if (bestD > tol) { keep[best] = 1; stack.push([a, best], [best, b]); }
	}
	return pts.filter((_, i) => keep[i]);
}

/** A closed ring: split at the point farthest from the start so both halves have distinct ends. */
function simplifyRing(pts, tol) {
	let far = 0, farD = -1;
	for (let i = 1; i < pts.length - 1; i++) {
		const d = Math.hypot(pts[i][0] - pts[0][0], pts[i][1] - pts[0][1]);
		if (d > farD) { farD = d; far = i; }
	}
	if (far === 0) return pts;
	return [...simplify(pts.slice(0, far + 1), tol).slice(0, -1), ...simplify(pts.slice(far), tol)];
}

const r1 = (n) => Math.round(n * 10) / 10;
const out = [];
for (const f of features) {
	const entry = PROVINCES[f.properties.name_en];
	if (!entry) throw new Error(`unmapped province ${f.properties.name_en}`);
	let d = '';
	let cx = 0, cy = 0, n = 0;
	for (const poly of rings(f.geometry))
		for (const ring of poly) {
			const pts = simplifyRing(ring.map(toView), TOLERANCE);
			if (pts.length < 4) continue; // islets below the tolerance
			d += 'M' + pts.slice(0, -1).map(([x, y]) => `${r1(x)} ${r1(y)}`).join('L') + 'Z';
			for (const [x, y] of pts) { cx += x; cy += y; n++; }
		}
	out.push({ code: entry[0], name: entry[1], d, cx: r1(cx / n), cy: r1(cy / n) });
}
out.sort((a, b) => a.code.localeCompare(b.code));

const target = join(dirname(fileURLToPath(import.meta.url)), '../src/lib/components/data/iranProvinces.ts');
writeFileSync(
	target,
	`/**
 * Iran's 31 provinces as SVG paths, keyed by ISO 3166-2 code (as Bazdid's
 * \`PlaceRow.province\`). Generated by \`scripts/iran-map.mjs\` from Natural
 * Earth 1:10m admin-1 (public domain); see NOTICE. Do not edit by hand.
 */
export interface Province {
	code: string;
	name: string;
	d: string;
	/** A rough centre, for tooltips. */
	cx: number;
	cy: number;
}

export const IRAN_VIEWBOX = '0 0 ${WIDTH} ${HEIGHT}';

export const PROVINCES: Province[] = ${JSON.stringify(out, null, '\t')};
`
);
console.log(`wrote ${out.length} provinces, ${WIDTH}x${HEIGHT}`);
