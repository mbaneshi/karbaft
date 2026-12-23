import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import brands from './brands.json' with { type: 'json' };
import { settled } from './settled';

/**
 * The eight industry packs at version 2 (UI primitives stage 5d-2, #670):
 * each pack's home, built on twins and layout containers, as a page
 * `v2-<pack>` on the `karbaft` brand's site with the page builder on, at
 * light and dark × 360 and 1280 px: right to left, no sideways scroll, axe
 * clean, nothing loaded from another host, no path left unfilled.
 * Screenshots at light 360 and light 1280 (16 baselines), for the founder
 * to see that the arrangement differs from pack to pack. Every pack is shown
 * in the `karbaft` brand's theme, not its own look; each pack's own look is
 * 5e's review page. The content is compared with version 1 by code
 * (crates/server/tests/page_snapshots.rs:
 * every_pack_v2_page_shows_the_v1_content).
 *
 * The pages are made through the API with the admin user serve.mjs makes;
 * the pack's `{{var|default}}` placeholders are filled here the way
 * `karb pack apply` fills them, with a business name and a city (the other
 * keys are left to their fallbacks, and an optional member is taken out). A home
 * that refers to a `media/` file of its pack (the dental pack's placeholder
 * pictures) has each file uploaded as site media first, as apply does.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const SITE = 'karbaft';
const origin = `http://127.0.0.1:${SITES[SITE].port}`;
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PACKS = ['dental', 'engineering', 'handicrafts', 'law-office', 'mobile-shop', 'professional', 'restaurant', 'salon'] as const;
const VARS: Record<string, string> = { business_name: 'نمونهٔ کاربافت', city: 'شیراز' };

/** Uploads one picture of a pack as site media; its public path. */
async function upload(request: APIRequestContext, pack: string, file: string): Promise<string> {
	const bytes = readFileSync(join(ROOT, 'packs', pack, 'media', file));
	const start = await request.post(`${origin}/v1/storage/uploads`, {
		data: { kind: 'media', filename: file, content_type: file.endsWith('.jpg') ? 'image/jpeg' : 'image/webp', size_bytes: bytes.length }
	});
	expect(start.status(), `${pack}/${file}: ${await start.text()}`).toBe(201);
	const plan = (await start.json()) as { file: { id: string }; part_size: number; parts: { url: string; headers: [string, string][] }[] };
	const parts: { part_number: number; etag: string }[] = [];
	for (const [i, part] of plan.parts.entries()) {
		const res = await request.put(new URL(part.url, origin).href, {
			data: bytes.subarray(i * plan.part_size, (i + 1) * plan.part_size),
			headers: Object.fromEntries(part.headers)
		});
		expect(res.ok(), `${pack}/${file}: part ${i + 1}`).toBe(true);
		parts.push({ part_number: i + 1, etag: res.headers()['etag'] });
	}
	const done = await request.post(`${origin}/v1/storage/uploads/${plan.file.id}/complete`, { data: { parts } });
	expect(done.ok(), `${pack}/${file}: ${await done.text()}`).toBe(true);
	return `/media/${plan.file.id}`;
}

/** The pack's home doc with its placeholders filled and its pictures uploaded. */
async function home(request: APIRequestContext, pack: string): Promise<unknown> {
	const text = readFileSync(join(ROOT, 'packs', pack, 'pack.json'), 'utf8');
	const filled = text.replace(/\{\{([a-z_]+)(?:\|([^}]*))?\}\}/g, (_, name: string, fallback?: string) => VARS[name] ?? fallback ?? '');
	// A member whose whole value is `{{key?}}` is taken out when the key has no value.
	const p = JSON.parse(filled, (_, v) => {
		if (v && typeof v === 'object' && !Array.isArray(v))
			for (const [k, x] of Object.entries(v)) if (typeof x === 'string' && /^\{\{[a-z_]+\?\}\}$/.test(x)) delete v[k];
		return v;
	}) as { version: number; pages: { slug: string; doc: unknown }[] };
	expect(p.version, `${pack}: version 2 or later`).toBeGreaterThanOrEqual(2);
	let doc = JSON.stringify(p.pages.find((pg) => pg.slug === 'home')!.doc);
	for (const file of new Set([...doc.matchAll(/"media\/([A-Za-z0-9._-]+)"/g)].map((m) => m[1])))
		doc = doc.replaceAll(`"media/${file}"`, JSON.stringify(await upload(request, pack, file)));
	return JSON.parse(doc);
}

/** Sets a settings group; on a version conflict retries with the version the server names. */
async function setGroup(request: APIRequestContext, group: string, value: unknown) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${origin}/v1/commands/settings.update`, { data: { group, value, version } });
		if (res.ok()) return;
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error(`${group} version kept changing`);
}

// One test opens every pack's home, waits until it is still and reads it with
// axe: about three seconds a page on a CI runner, so the default 30 is too near.
test.describe.configure({ mode: 'serial', timeout: 120_000 });

test.beforeAll(async ({ playwright }) => {
	test.setTimeout(120_000); // eight packs with their pictures are uploaded here
	const request = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await setGroup(request, 'layout', { enabled: true });
	for (const pack of PACKS) {
		const slug = `v2-${pack}`;
		if ((await request.get(`${origin}/${slug}`)).status() === 200) continue;
		const res = await request.post(`${origin}/v1/entities/page`, {
			data: { data: { slug, title: `نسخهٔ ۲: ${pack}`, published: true, doc: await home(request, pack) } }
		});
		expect(res.ok(), `${pack}: ${await res.text()}`).toBe(true);
	}
	await request.dispose();
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`every v2 pack home in RTL at 360 and 1280: ${mode}, ${width} px`, async ({ browser }) => {
			for (const pack of PACKS) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const page = await context.newPage();
				const external: string[] = [];
				await page.route(
					(url) => url.origin !== origin,
					(route) => {
						external.push(route.request().url());
						return route.abort();
					}
				);
				await page.goto(`${origin}/v2-${pack}`);
				await page.evaluate(() => document.fonts.ready);
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.dir), `${pack}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${pack}: no sideways scroll`).toBeLessThanOrEqual(inner);
				// The page opens with one title in plain sight, whether the pack uses
				// the hero twin or a first section of its own.
				await expect(page.locator('main h1'), `${pack}: one title`).toHaveCount(1);
				await expect(page.locator('main h1'), `${pack}: the title is in the first screen`).toBeInViewport();
				expect(await page.locator('main').innerText(), `${pack}: no path left`).not.toContain('{{');
				if (mode === 'light') {
					await settled(page);
					await expect(page).toHaveScreenshot(`packs-v2-${pack}-${width}.png`, { fullPage: true });
				}
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${pack}: axe`
				).toEqual([]);
				expect(external, `${pack}: requests left the site`).toEqual([]);
				await context.close();
			}
		});
