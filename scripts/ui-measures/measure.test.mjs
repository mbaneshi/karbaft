// For each measure, a page that passes and one that is refused. Invented
// content, the site's own fonts, and MP4 files made here (boxes only: nothing
// is decoded). Run: node --test scripts/ui-measures/measure.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import http from 'node:http';
import { after, before, test } from 'node:test';
import { browserType, measurePage } from './measure.mjs';

const font = (name) => readFileSync(new URL(`../../themes/default/static/${name}.woff2`, import.meta.url));
const files = new Map(['vazirmatn', 'markazi-text', 'estedad', 'lalezar'].map((n) => [`/${n}.woff2`, font(n)]));
files.set('/large.woff2', Buffer.concat([font('vazirmatn'), Buffer.alloc(60 * 1024)]));

// A TrueType file whose character map has only A to Z.
function latinOnly() {
	const head = Buffer.alloc(28);
	head.writeUInt32BE(0x00010000, 0);
	head.writeUInt16BE(1, 4);
	head.write('cmap', 12, 'latin1');
	const map = Buffer.alloc(12 + 28);
	map.writeUInt16BE(1, 2);
	map.writeUInt16BE(3, 4);
	map.writeUInt16BE(10, 6);
	map.writeUInt32BE(12, 8);
	map.writeUInt16BE(12, 12);
	map.writeUInt32BE(28, 16);
	map.writeUInt32BE(1, 24);
	[65, 90, 1].forEach((v, i) => map.writeUInt32BE(v, 28 + i * 4));
	head.writeUInt32BE(28, 20);
	head.writeUInt32BE(map.length, 24);
	return Buffer.concat([head, map]);
}
files.set('/latin.ttf', latinOnly());

function box(type, ...parts) {
	const body = Buffer.concat(parts);
	const head = Buffer.alloc(8);
	head.writeUInt32BE(8 + body.length, 0);
	head.write(type, 4, 'latin1');
	return Buffer.concat([head, body]);
}
function mp4({ seconds = 4, bytes = 100 * 1024, codec = 'avc1' } = {}) {
	const mvhd = Buffer.alloc(100);
	mvhd.writeUInt32BE(1000, 12);
	mvhd.writeUInt32BE(seconds * 1000, 16);
	const stsd = Buffer.alloc(8 + 16);
	stsd.writeUInt32BE(1, 4);
	stsd.writeUInt32BE(16, 8);
	stsd.write(codec, 12, 'latin1');
	const head = Buffer.concat([box('ftyp', Buffer.from('isom')), box('moov', box('mvhd', mvhd), box('trak', box('mdia', box('minf', box('stbl', box('stsd', stsd))))))]);
	return Buffer.concat([head, box('mdat', Buffer.alloc(Math.max(0, bytes - head.length - 8)))]);
}
files.set('/good.mp4', mp4());
files.set('/fast.mp4', mp4({ seconds: 1, bytes: 400 * 1024 }));
files.set('/big-loop.mp4', mp4({ seconds: 20, bytes: 3 * 1024 * 1024 }));
files.set('/hevc.mp4', mp4({ codec: 'hvc1' }));
files.set('/long.mp4', mp4({ seconds: 30 }));
files.set('/poster.png', Buffer.alloc(2000, 1));
files.set('/big-poster.png', Buffer.alloc(120 * 1024, 1));

let server, browser, base, foreign;
before(async () => {
	server = http.createServer((req, res) => {
		const body = files.get(req.url);
		if (!body) return res.writeHead(404).end();
		const type = req.url.endsWith('.mp4') ? 'video/mp4' : req.url.endsWith('.png') ? 'image/png' : /woff2|ttf/.test(req.url) ? 'font/woff2' : 'text/html; charset=utf-8';
		res.writeHead(200, { 'content-type': type, 'access-control-allow-origin': '*', 'content-length': body.length }).end(body);
	});
	await new Promise((done) => server.listen(0, done));
	base = `http://127.0.0.1:${server.address().port}`;
	foreign = `http://localhost:${server.address().port}`;
	browser = await browserType().launch();
});
after(async () => {
	await browser.close();
	server.close();
});

let count = 0;
async function measured(body, css = '') {
	const path = `/page-${++count}`;
	files.set(path, Buffer.from(`<!doctype html><html lang="fa" dir="rtl"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><link rel="icon" href="data:,"><style>body{margin:0;padding:8px;font-family:Vazirmatn,sans-serif}video{width:100%;height:200px}${css}</style><body>${body}</body></html>`));
	return measurePage(browser, base + path);
}
const face = (family, file, extra = '') => `@font-face{font-family:"${family}";src:url(${file});font-display:optional;${extra}}`;
const TEXT = 'دندان‌پزشکی نمونه: شنبه تا چهارشنبه، نه تا هفده. ';
const inFonts = (...faces) => measured(faces.map(([f]) => `<p style="font-family:'${f}'">${TEXT}</p>`).join(''), faces.map((f) => face(...f)).join(''));
const names = (refusals) => [...new Set(refusals.map((r) => r.measure))].sort();
const hitAt = (level) => (all, measure, found) => {
	const hit = all.find((r) => r.measure === measure && found.test(r.found));
	assert.ok(hit, `${measure} ${found} in ${JSON.stringify(all)}`);
	assert.equal(hit.level, level, measure);
	assert.ok(hit.limit && hit.change && hit.passes);
};
const refused = hitAt('refuse');
const warned = hitAt('warn');
const stopping = (all) => all.filter((r) => r.level === 'refuse');

const VAZIR = ['Vazirmatn', '/vazirmatn.woff2'];
const video = (attributes, src = '/good.mp4') => `<video ${attributes} src="${src}"></video>`;
const QUIET = 'controls preload="none" poster="/poster.png"';

test('a page with the site face and a quiet video passes every measure', async () => {
	assert.deepEqual(await inFonts(VAZIR), []);
	assert.deepEqual(await measured(video(QUIET)), []);
});

test('source: a font or video from another host is refused', async () => {
	refused(await inFonts(['Vazirmatn', `${foreign}/vazirmatn.woff2`]), 'font source', /localhost/);
	refused(await measured(video(QUIET, `${foreign}/good.mp4`)), 'video source', /localhost/);
});

test('font weight warns: a page, a file and the number of faces', async () => {
	const r = await inFonts(VAZIR, ['E', '/estedad.woff2'], ['L', '/lalezar.woff2'], ['M', '/markazi-text.woff2', 'size-adjust:125%']);
	warned(r, 'font weight', /on a first view/);
	warned(r, 'font weight', /3 faces/);
	assert.deepEqual(stopping(r), []);
	warned(await inFonts(['Big', '/large.woff2']), 'font weight', /KiB/);
});

test('font letters warns for a face without Persian, not for the site faces', async () => {
	warned(await inFonts(['A', '/latin.ttf']), 'font letters', /lacks/);
	assert.ok(!names(await inFonts(['E', '/estedad.woff2'])).includes('font letters'));
});

test('font fit warns; the size-adjust it names passes', async () => {
	assert.deepEqual(await inFonts(VAZIR, ['M', '/markazi-text.woff2', 'size-adjust:125%']), []);
	const r = await inFonts(VAZIR, ['M', '/markazi-text.woff2']);
	warned(r, 'font fit', /against Vazirmatn/);
	const nearest = r.find((f) => f.measure === 'font fit').passes.replace(' ', ':');
	assert.ok(!names(await inFonts(VAZIR, ['M', '/markazi-text.woff2', nearest])).includes('font fit'), nearest);
});

test('font jump on swap warns for a late face that moves the page', async () => {
	const body = `<h1 style="font-family:M,sans-serif">${TEXT.repeat(8)}</h1><p>${TEXT.repeat(10)}</p>`;
	const css = (display) => `@font-face{font-family:M;src:url(/markazi-text.woff2);font-display:${display};size-adjust:125%;line-gap-override:150%}`;
	warned(await measured(body, css('swap')), 'font jump on swap', /0\./);
	assert.ok(!names(await measured(body, css('optional'))).includes('font jump on swap'));
});

test('narrow screen: wider than 360 px is refused', async () => {
	refused(await measured(video(QUIET) + '<div style="width:500px">x</div>'), 'narrow screen', /px wide/);
});

test('video weight before play and a heavy poster warn', async () => {
	const early = await measured(video('controls preload="auto"'));
	warned(early, 'video weight before play', /fetched/);
	assert.deepEqual(stopping(early), []);
	warned(await measured(video('controls preload="none" poster="/big-poster.png"')), 'video weight before play', /poster/);
});

test('bit rate and size warn; a codec that cannot be counted on is refused', async () => {
	warned(await measured(video(QUIET, '/fast.mp4')), 'video bit rate', /Mbit/);
	warned(await measured(video(`${QUIET} muted loop`, '/big-loop.mp4')), 'video size', /KiB/);
	refused(await measured(video(QUIET, '/hevc.mp4')), 'video format', /hvc1/);
});

// A silent loop that starts only where motion is not reduced, by attribute.
const loop = (extra = '') =>
	`<video id="v" autoplay muted loop playsinline ${extra}><source src="/good.mp4" media="(prefers-reduced-motion: no-preference)"></video>`;
const button = (attributes, label = 'توقف') =>
	`<button ${attributes} onclick="const v=document.getElementById('v');v.paused?v.play():v.pause()">${label}</button>`;

test('a silent self-starting loop with a stop passes, with a warning for its bytes', async () => {
	for (const body of [loop('controls'), loop() + button('')]) {
		const r = await measured(body);
		assert.deepEqual(stopping(r), [], JSON.stringify(r));
		warned(r, 'video weight before play', /fetched/);
	}
});

test('a loop that starts from a script stands still under reduced motion, or is refused', async () => {
	const still = '<video id="v" muted loop preload="none" src="/good.mp4"></video>' + button('');
	const start = (when) => `<script>if(${when})document.getElementById('v').play()</script>`;
	assert.deepEqual(stopping(await measured(still + start("!matchMedia('(prefers-reduced-motion: reduce)').matches"))), []);
	refused(await measured(still + start('true')), 'video reduced motion', /moves by itself/);
	refused(await measured(video('controls autoplay muted loop')), 'video reduced motion', /moves by itself/);
});

test('endless motion without a stop, and a button a keyboard or a name cannot prove', async () => {
	refused(await measured(loop()), 'video endless motion', /no stop/);
	refused(await measured(loop() + button('tabindex="-1"')), 'video endless motion', /no stop/);
	refused(await measured(loop() + '<div onclick="document.getElementById(\'v\').pause()">توقف</div>'), 'video endless motion', /no stop/);
	refused(await measured(loop() + button('', '')), 'video keyboard', /no accessible name/);
});

test('a video a keyboard cannot start is refused; a named button that starts it passes', async () => {
	refused(await measured('<video id="v" preload="none" src="/good.mp4"></video>'), 'video keyboard', /cannot be started/);
	refused(await measured(video('controls preload="none" tabindex="-1"')), 'video keyboard', /cannot be started/);
	assert.deepEqual(await measured('<video id="v" preload="none" src="/good.mp4"></video>' + button('', 'پخش')), []);
});

test('sound that starts by itself, and long motion that ends, stay refused as open questions', async () => {
	refused(await measured(video('controls autoplay')), 'video sound', /without a press/);
	refused(await measured('<video muted autoplay><source src="/long.mp4" media="(prefers-reduced-motion: no-preference)"></video>'), 'video long motion', /30 s/);
});

test('text over video: contrast and covered are refused, so is unknown readability', async () => {
	const over = (style, outer = '') => measured(`<div style="position:relative">${video(QUIET)}<span style="position:absolute;top:20px;right:20px;${style}">نوبت آنلاین</span></div>${outer}`);
	assert.deepEqual(await over('color:#fff;background:#000'), []);
	refused(await over('color:#fff'), 'video text over frames', /no opaque layer/);
	refused(await over('color:#777;background:#666'), 'video text contrast', /:1/);
	refused(await over('color:#fff;background:#000;z-index:-1'), 'video covers', /behind the video/);
});

test('more than 2 KiB of script beside a video warns', async () => {
	const noise = Array.from({ length: 900 }, (_, i) => (i * 2654435761).toString(36)).join(';');
	warned(await measured(video(QUIET) + `<script>/*${noise}*/</script>`), 'video script', /gzipped/);
	assert.deepEqual(await measured(video(QUIET) + '<script>window.ready=1</script>'), []);
});

test('with the page as it was, only what was added or changed is reported', async () => {
	const wide = '<div style="width:500px">x</div>';
	files.set('/was', Buffer.from(`<!doctype html><meta charset="utf-8"><body style="margin:0">${wide}`));
	files.set('/now', Buffer.from(`<!doctype html><meta charset="utf-8"><body style="margin:0">${wide}${loop()}`));
	const r = await measurePage(browser, `${base}/now`, { before: `${base}/was` });
	assert.ok(!names(r).includes('narrow screen'), JSON.stringify(r));
	refused(r, 'video endless motion', /no stop/);
});
