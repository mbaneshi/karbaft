#!/usr/bin/env node
// The pictures on the «ساخت دمو» form's cards: each pack, and each of its
// looks, is applied with its sample rows to a fresh site, and the first
// screen is taken at 360×640 with reduced motion. Writes a 180 px and a
// 360 px WebP per card and the manifest the form reads.
//
// Run in the image CI takes screenshots in, so the fonts render the same
// (the version is web/dashboard's @playwright/test):
//   cargo build -p karb-server
//   docker run --rm --ipc=host -v "$PWD":/src -w /src \
//     mcr.microsoft.com/playwright:v1.66.0-noble node scripts/pack-previews.mjs
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const karb = process.env.KARB ?? join(root, 'target/debug/karb');
const packs = join(root, 'packs');
const out = process.env.OUT ?? join(root, 'web/dashboard/static/pack-previews');
const manifestPath = process.env.MANIFEST ?? join(root, 'web/dashboard/src/lib/pack-previews.json');
const { chromium } = createRequire(join(root, 'web/dashboard/package.json'))('@playwright/test');

/** The pack and its media, as the unit test that guards the pictures counts them. */
function packHash(dir) {
	const hash = createHash('sha256');
	const add = (name) => {
		hash.update(name + '\0');
		hash.update(readFileSync(join(dir, name)));
	};
	add('pack.json');
	if (existsSync(join(dir, 'demo.json'))) add('demo.json');
	if (existsSync(join(dir, 'media'))) for (const f of readdirSync(join(dir, 'media')).sort()) add(`media/${f}`);
	return hash.digest('hex');
}

const freePort = () =>
	new Promise((done) => {
		const s = createServer().listen(0, '127.0.0.1', () => {
			const { port } = s.address();
			s.close(() => done(port));
		});
	});

async function firstScreen(browser, dir, look) {
	const work = mkdtempSync(join(tmpdir(), 'pack-preview-'));
	const port = await freePort();
	const base = `http://127.0.0.1:${port}/`;
	const config = join(work, 'site.toml');
	writeFileSync(config, `data_dir = ${JSON.stringify(join(work, 'data'))}\nbind = "127.0.0.1:${port}"\nbase_url = "${base}"\n`);
	const vars = join(work, 'vars.txt');
	writeFileSync(vars, 'business_name=نمونهٔ کاربافت\ncity=شیراز\n');
	const direction = look ? ['--direction', look] : [];
	execFileSync(karb, ['pack', 'apply', '--config', config, '--pack', dir, '--vars', vars, '--demo', ...direction], { stdio: ['ignore', 'ignore', 'inherit'] });
	const server = spawn(karb, ['serve', '--config', config], { stdio: 'ignore' });
	try {
		const context = await browser.newContext({ viewport: { width: 360, height: 640 }, reducedMotion: 'reduce', locale: 'fa-IR' });
		const page = await context.newPage();
		for (let tries = 0; ; tries++) {
			try {
				await page.goto(base, { waitUntil: 'networkidle' });
				break;
			} catch (e) {
				if (tries > 100) throw e;
				await new Promise((r) => setTimeout(r, 100));
			}
		}
		await page.evaluate(() => document.fonts.ready);
		// A drawing that draws itself is an image, and an image does not hear of
		// the reduced motion set here: take the picture once nothing changes.
		let png = await page.screenshot();
		for (let same = 0, tries = 0; same < 3 && tries < 40; tries++) {
			await page.waitForTimeout(250);
			const next = await page.screenshot();
			same = next.equals(png) ? same + 1 : 0;
			png = next;
		}
		await context.close();
		return png;
	} finally {
		server.kill();
		rmSync(work, { recursive: true, force: true });
	}
}

/** Chromium is the encoder: the image has no other WebP tool. */
async function webp(page, png, width) {
	const url = await page.evaluate(
		async ([data, w]) => {
			const image = await createImageBitmap(await (await fetch(data)).blob(), { resizeWidth: w, resizeQuality: 'high' });
			const canvas = document.createElement('canvas');
			canvas.width = image.width;
			canvas.height = image.height;
			canvas.getContext('2d').drawImage(image, 0, 0);
			return canvas.toDataURL('image/webp', w < 200 ? 0.75 : 0.8);
		},
		[`data:image/png;base64,${png.toString('base64')}`, width]
	);
	return Buffer.from(url.split(',')[1], 'base64');
}

const names = readdirSync(packs)
	.filter((n) => existsSync(join(packs, n, 'pack.json')))
	.sort();
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const manifest = {};
const browser = await chromium.launch();
const encoder = await browser.newPage();
for (const name of names) {
	const dir = join(packs, name);
	const pack = JSON.parse(readFileSync(join(dir, 'pack.json'), 'utf8'));
	const looks = [{ id: '' }, ...(pack.directions ?? [])];
	manifest[pack.id] = { hash: packHash(dir), looks: {} };
	for (const look of looks) {
		const png = await firstScreen(browser, dir, look.id);
		const stem = look.id ? `${pack.id}--${look.id}` : pack.id;
		for (const width of [180, 360]) writeFileSync(join(out, `${stem}-${width}.webp`), await webp(encoder, png, width));
		const theme = { ...pack.theme, ...look.theme };
		manifest[pack.id].looks[look.id] = { primary: theme.primary, accent: theme.accent };
		console.log(stem);
	}
}
await browser.close();
writeFileSync(manifestPath, JSON.stringify(manifest, null, '\t') + '\n');
