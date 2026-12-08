// Builds `ipv4-geo.bin` from a DB-IP "IP to City Lite" CSV (CC BY 4.0,
// https://db-ip.com). Node built-ins only:
//
//   node crates/server/assets/geo/build.mjs dbip-city-lite-YYYY-MM.csv.gz
//
// Iranian ranges keep province (ISO 3166-2) and city; every other range is
// reduced to its country at /16 granularity (the majority country of each
// /16, Iranian addresses excluded), which keeps the file small. IPv6 is not
// covered. Format (big-endian):
//   "BZG1", u32 places_len, places (UTF-8 lines `country\tprovince\tcity`,
//   line 0 = unknown), u32 n, then n × (u32 start, u16 place), sorted by
//   start and covering the whole IPv4 space.
import { createReadStream, writeFileSync } from 'node:fs';
import { createGunzip } from 'node:zlib';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';

const src = process.argv[2];
if (!src) {
  console.error('usage: node build.mjs <dbip-city-lite.csv[.gz]>');
  process.exit(2);
}

// DB-IP province names (diacritics and " Province" stripped) → ISO 3166-2.
const PROVINCES = {
  Markazi: 'IR-00', Gilan: 'IR-01', Mazandaran: 'IR-02', 'East Azerbaijan': 'IR-03',
  'West Azerbaijan': 'IR-04', Kermanshah: 'IR-05', Khuzestan: 'IR-06', Fars: 'IR-07',
  Kerman: 'IR-08', 'Razavi Khorasan': 'IR-09', Isfahan: 'IR-10',
  'Sistan and Baluchestan': 'IR-11', Kurdistan: 'IR-12', Hamadan: 'IR-13',
  'Chaharmahal and Bakhtiari': 'IR-14', Lorestan: 'IR-15', Ilam: 'IR-16',
  'Kohgiluyeh and Boyer-Ahmad': 'IR-17', Bushehr: 'IR-18', Zanjan: 'IR-19', Semnan: 'IR-20',
  Yazd: 'IR-21', Hormozgan: 'IR-22', Tehran: 'IR-23', Ardabil: 'IR-24', Qom: 'IR-25',
  Qazvin: 'IR-26', Golestan: 'IR-27', 'North Khorasan': 'IR-28', 'South Khorasan': 'IR-29',
  Alborz: 'IR-30',
};

// Persian names for the larger cities; others keep DB-IP's Latin name.
const CITIES = {
  Tehran: 'تهران', Tajrish: 'تهران', Rey: 'ری', Shiraz: 'شیراز', Isfahan: 'اصفهان',
  Mashhad: 'مشهد', Ahvaz: 'اهواز', Tabriz: 'تبریز', Rasht: 'رشت', Karaj: 'کرج',
  Kerman: 'کرمان', Bushehr: 'بوشهر', Qom: 'قم', Sanandaj: 'سنندج',
  'Bandar Abbas': 'بندرعباس', Yazd: 'یزد', Arak: 'اراک', Zahedan: 'زاهدان',
  Hamadan: 'همدان', Kermanshah: 'کرمانشاه', Zanjan: 'زنجان', Urmia: 'ارومیه',
  Qazvin: 'قزوین', Babol: 'بابل', Gorgan: 'گرگان', Semnan: 'سمنان', Ardabil: 'اردبیل',
  Ilam: 'ایلام', Sirjan: 'سیرجان', Bojnourd: 'بجنورد', Khorramabad: 'خرم‌آباد',
  'Shahr-e Kord': 'شهرکرد', Dezful: 'دزفول', Fardis: 'فردیس', Birjand: 'بیرجند',
  Yasuj: 'یاسوج', Lahijan: 'لاهیجان', Sari: 'ساری', Shahrud: 'شاهرود', Saveh: 'ساوه',
  Kashan: 'کاشان', Khorramshahr: 'خرمشهر', Sabzawar: 'سبزوار', Jahrom: 'جهرم',
  Borujerd: 'بروجرد', Kish: 'کیش', Amol: 'آمل', Rafsanjan: 'رفسنجان',
  Shahriar: 'شهریار', Eslamshahr: 'اسلامشهر', Kazerun: 'کازرون', Najafabad: 'نجف‌آباد',
  'Qa’em Shahr': 'قائم‌شهر', Pardis: 'پردیس', Qods: 'قدس', Chalus: 'چالوس',
  Nowshahr: 'نوشهر', 'Gonbad-e Kavus': 'گنبد کاووس', Neyshabur: 'نیشابور',
  'Bandar-e Anzali': 'بندر انزلی', Maragheh: 'مراغه',
  Khoy: 'خوی', Abadan: 'آبادان', Malard: 'ملارد', Varamin: 'ورامین',
};

const plain = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').trim();
const province = (s) => PROVINCES[plain(s).replace(/ Province$/, '')] ?? '';
const city = (s) => {
  const c = plain(s).replace(/\s*\(.*\)$/, '').replace(/\t/g, ' ');
  return CITIES[c] ?? c;
};

function fields(line) {
  const out = [];
  let cur = '', q = false;
  for (const ch of line) {
    if (ch === '"') q = !q;
    else if (ch === ',' && !q) { out.push(cur); cur = ''; }
    else cur += ch;
  }
  out.push(cur);
  return out;
}

const ip = (s) => s.split('.').reduce((a, o) => a * 256 + Number(o), 0);

const places = ['\t\t'];
const placeIx = new Map([['\t\t', 0]]);
const place = (key) => {
  if (!placeIx.has(key)) { placeIx.set(key, places.length); places.push(key); }
  return placeIx.get(key);
};

const ir = []; // [start, end, place]
const votes = new Map(); // /16 → Map(country → addresses)
let input = createReadStream(src);
if (src.endsWith('.gz')) input = input.pipe(createGunzip());
for await (const line of createInterface({ input, crlfDelay: Infinity })) {
  if (!line || line.includes(':')) continue; // IPv6
  const [a, b, , country, stateprov, cityName] = fields(line);
  const s = ip(a), e = ip(b);
  if (country === 'IR') {
    ir.push([s, e, place(`IR\t${province(stateprov)}\t${province(stateprov) ? city(cityName) : ''}`)]);
    continue;
  }
  if (country === 'ZZ' || !/^[A-Z]{2}$/.test(country)) continue;
  for (let blk = Math.floor(s / 65536); blk <= Math.floor(e / 65536); blk++) {
    const lo = Math.max(s, blk * 65536), hi = Math.min(e, blk * 65536 + 65535);
    const m = votes.get(blk) ?? new Map();
    m.set(country, (m.get(country) ?? 0) + hi - lo + 1);
    votes.set(blk, m);
  }
}

// Per-/16 country grid, then the exact Iranian ranges laid over it.
const grid = new Array(65536).fill(0);
for (const [blk, m] of votes) {
  let best = '', n = -1;
  for (const [c, v] of m) if (v > n || (v === n && c < best)) { best = c; n = v; }
  grid[blk] = place(`${best}\t\t`);
}
const starts = [];
const push = (start, p) => {
  if (starts.length && starts[starts.length - 1][1] === p) return;
  starts.push([start, p]);
};
ir.sort((x, y) => x[0] - y[0]);
let cursor = 0, k = 0;
const fill = (upto) => { // grid places for [cursor, upto)
  while (cursor < upto) {
    const blk = Math.floor(cursor / 65536);
    push(cursor, grid[blk]);
    cursor = Math.min(upto, (blk + 1) * 65536);
  }
};
for (const [s, e, p] of ir) {
  if (s < cursor) continue; // overlapping input; keep the first
  fill(s);
  push(s, p);
  cursor = e + 1;
  k++;
}
fill(2 ** 32);

const text = Buffer.from(places.join('\n'), 'utf8');
const buf = Buffer.alloc(4 + 4 + text.length + 4 + starts.length * 6);
let o = buf.write('BZG1', 0, 'latin1');
o = buf.writeUInt32BE(text.length, o);
o += text.copy(buf, o);
o = buf.writeUInt32BE(starts.length, o);
for (const [s, p] of starts) {
  o = buf.writeUInt32BE(s, o);
  o = buf.writeUInt16BE(p, o);
}
const out = fileURLToPath(new URL('./ipv4-geo.bin', import.meta.url));
writeFileSync(out, buf);
console.log(`${places.length} places, ${k} Iranian ranges, ${starts.length} runs, ${buf.length} bytes`);
