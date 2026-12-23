import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { addAdmin } from './user.mjs';

/**
 * FD-27 conformance for the `frame` block (a device drawn around a picture
 * of a site; `docs/superpowers/specs/2026-12-22-frame-block-design.md`):
 * a browser frame around one image and a phone around a small tree with a
 * link and a form, under the three brands × light/dark × 360/1280 px.
 * Evidence: right-to-left, no sideways scroll, a phone never wider than its
 * column, the address left to right, each frame one named image, nothing
 * inside reachable by keyboard or pointer, axe clean, nothing loaded from
 * another host, and the same accessibility tree for every brand.
 * Two pictures are kept as baselines, because the device is a drawing:
 * the browser frame at 1280 px light and the phone at 360 px dark.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const leaf = (id: string, type: string, props: Record<string, unknown>) => ({
	id,
	type,
	props
});
const frame = (id: string, variant: string, props: Record<string, unknown>, children: unknown[], style = {}) => ({
	id,
	type: 'frame',
	variant,
	props,
	style,
	children
});

const BROWSER_LABEL = 'نمونهٔ سایت یک مطب در مرورگر';
const PHONE_LABEL = 'همان سایت روی گوشی';

const sections = [
	leaf('title', 'heading', { text: 'قاب دستگاه', level: 1 }),
	leaf('before', 'button', { label: 'پیش از قاب', href: '/contact' }),
	frame('in-browser', 'browser', { label: BROWSER_LABEL, address: 'shoma.karbaft.ir' }, [
		leaf('shot', 'image', {
			image_src: '/static/samples/room.svg',
			image_alt: 'نمای سایت'
		})
	]),
	{
		id: 'side',
		type: 'grid',
		props: {},
		style: { tracks: 'start_wide', gap: 'l' },
		children: [
			leaf('side-text', 'text', {
				markdown: 'ستونی کنار گوشی، تا گوشی در ستون باریک بنشیند.'
			}),
			frame(
				'in-phone',
				'phone',
				{ label: PHONE_LABEL },
				[
					{
						id: 'screen',
						type: 'box',
						props: {},
						style: { pad: 's' },
						children: [
							leaf('screen-title', 'heading', {
								text: 'مطب دکتر نمونه',
								level: 3
							}),
							leaf('screen-line', 'paragraph', {
								text: 'نوبت‌دهی آنلاین، هر روز هفته.'
							}),
							leaf('screen-cta', 'button', {
								label: 'نوبت بگیرید',
								href: '/contact'
							})
						]
					}
				],
				{ align: 'center' }
			)
		]
	},
	// Eight previews in one wall: each frame about 200 px wide on a desktop
	// screen, a browser beside a phone beside a browser.
	{
		id: 'wall',
		type: 'grid',
		props: {},
		style: { columns: { base: '2', desktop: '6' }, gap: 's' },
		children: [0, 1, 2, 3, 4, 5].map((i) =>
			frame(`wall-${i}`, i % 2 ? 'phone' : 'browser', { label: `نمونهٔ ${i + 1} از شش`, address: 'nemooneh.karbaft.ir/a/long/address' }, [
				leaf(`wall-shot-${i}`, 'image', { image_src: '/static/samples/room.svg', image_alt: 'نمای سایت' })
			])
		)
	},
	leaf('after', 'button', { label: 'پس از قاب', href: '/contact' })
].map((b) => ({ blocks: [b] }));

async function ensureFramePage(request: APIRequestContext, id: string) {
	const site = origin(id);
	if ((await request.get(`${site}/frames`)).status() === 200) return;
	const { username, password } = addAdmin(id);
	const login = await request.post(`${site}/v1/auth/login`, {
		data: { username, password }
	});
	expect(login.status()).toBe(204);
	const res = await request.post(`${site}/v1/entities/page`, {
		data: {
			data: {
				slug: 'frames',
				title: 'قاب دستگاه',
				published: true,
				doc: { sections }
			}
		}
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureFramePage(request, id);
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		for (const motion of ['reduce', 'no-preference'] as const)
			test(`both frames, right to left: ${mode}, ${width} px, motion ${motion}`, async ({ browser }) => {
				const trees: Record<string, string> = {};
				for (const id of BRANDS) {
					const context = await browser.newContext({
						viewport: { width, height: 900 },
						colorScheme: mode,
						reducedMotion: motion,
						locale: 'fa-IR',
						timezoneId: 'Asia/Tehran'
					});
					const page = await context.newPage();
					const external: string[] = [];
					await page.route(
						(url) => url.origin !== origin(id),
						(route) => {
							external.push(route.request().url());
							return route.abort();
						}
					);
					await page.goto(`${origin(id)}/frames`);
					await page.evaluate(() => document.fonts.ready);
					await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
					expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
					const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
					expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);

					// Each frame is one image with its label as its name.
					await expect(page.getByRole('img', { name: BROWSER_LABEL }), `${id}: browser frame`).toBeVisible();
					await expect(page.getByRole('img', { name: PHONE_LABEL }), `${id}: phone frame`).toBeVisible();
					// What a frame holds is not in the accessibility tree a second time.
					await expect(page.getByRole('link', { name: 'نوبت بگیرید' })).toHaveCount(0);
					await expect(page.getByRole('heading', { name: 'مطب دکتر نمونه' })).toHaveCount(0);

					// A phone never outgrows its column; nothing inside a frame spills out of it.
					const fits = await page.evaluate(() =>
						[...document.querySelectorAll('.l-frame')].every((f) => {
							const outer = f.getBoundingClientRect();
							const column = f.parentElement!.getBoundingClientRect();
							const inside = [...f.querySelectorAll('.frame-device, .frame-screen > *')].every((e) => {
								const r = e.getBoundingClientRect();
								return r.left >= outer.left - 1 && r.right <= outer.right + 1;
							});
							return inside && outer.left >= column.left - 1 && outer.right <= column.right + 1;
						})
					);
					expect(fits, `${id}: each frame fits its column`).toBe(true);
					// The wall: narrow frames side by side, each no wider than its cell.
					const wall = await page.evaluate(() => [...document.querySelectorAll('#wall > .l-frame')].map((f) => Math.round(f.getBoundingClientRect().width)));
					expect(wall.length, `${id}: the wall`).toBe(6);
					for (const w of wall) expect(w, `${id}: a wall frame's width`).toBeLessThanOrEqual(width >= 1280 ? 210 : 180);

					// The device follows the page; the address reads left to right.
					const address = page.locator('#in-browser .frame-address');
					expect(await address.evaluate((e) => getComputedStyle(e).direction), `${id}: address direction`).toBe('ltr');
					const [dots, addr] = await page.evaluate(() => {
						const x = (s: string) => document.querySelector(s)!.getBoundingClientRect();
						return [x('#in-browser .frame-dots').right, x('#in-browser .frame-address').right];
					});
					expect(dots, `${id}: the dots sit at the start side`).toBeGreaterThan(addr);

					// Keyboard (this suite runs Chromium only): from the button before the frames, focus goes to the
					// button after them and to nothing inside.
					await page.locator('#before').focus();
					const visited: string[] = [];
					for (let i = 0; i < 6; i++) {
						await page.keyboard.press('Tab');
						const at = await page.evaluate(() => {
							const a = document.activeElement;
							return a ? (a.closest('.l-frame') ? 'inside' : a.id || a.tagName) : '';
						});
						visited.push(at);
						if (at === 'after') break;
					}
					expect(visited, `${id}: keyboard path`).not.toContain('inside');
					expect(visited, `${id}: keyboard path`).toContain('after');
					// Pointer: a click on the link inside goes nowhere.
					const box = await page.locator('#screen-cta').boundingBox();
					if (box) await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
					expect(new URL(page.url()).pathname, `${id}: a click inside a frame`).toBe('/frames');

					const axe = await new AxeBuilder({ page }).analyze();
					expect(
						axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
						`${id}: axe`
					).toEqual([]);
					// The device is a drawing, so two pictures of it are kept (reduced
					// motion, one brand): the browser at 1280 light, the phone at 360 dark.
					if (id === 'karbaft' && motion === 'reduce' && width === 1280 && mode === 'light')
						await expect(page.locator('#in-browser')).toHaveScreenshot('frame-browser-1280-light.png');
					if (id === 'karbaft' && motion === 'reduce' && width === 360 && mode === 'dark')
						await expect(page.locator('#in-phone')).toHaveScreenshot('frame-phone-360-dark.png');
					trees[id] = await page.locator('body').ariaSnapshot();
					expect(external, `${id}: requests left the site`).toEqual([]);
					await context.close();
				}
				for (const id of BRANDS) expect(trees[id], `${id}: accessibility tree`).toBe(trees.karbaft);
			});

/** Five of these stand on a front page: an image keeps its shape in the frame, at the width of a phone. */
test('an image keeps its shape in a frame at 360, and a phone without align is centred', async ({ browser }) => {
	const context = await browser.newContext({ viewport: { width: 360, height: 900 } });
	const page = await context.newPage();
	await page.goto(`${origin('karbaft')}/frames`);
	await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode()))));
	const shapes = await page.evaluate(() =>
		[...document.querySelectorAll<HTMLImageElement>('.frame-screen img')].map((i) => {
			const r = i.getBoundingClientRect();
			return Math.abs(r.width / r.height - i.naturalWidth / i.naturalHeight);
		})
	);
	expect(shapes.length).toBeGreaterThan(0);
	for (const off of shapes) expect(off).toBeLessThan(0.05);
	// The wall's phones set no align: each sits in the middle of its column.
	const lean = await page.evaluate(() =>
		[...document.querySelectorAll('#wall > .l-frame[data-variant="phone"]')].map((f) => {
			const outer = f.getBoundingClientRect();
			const device = f.querySelector('.frame-device')!.getBoundingClientRect();
			return Math.abs(device.left - outer.left - (outer.right - device.right));
		})
	);
	expect(lean.length).toBe(3);
	for (const off of lean) expect(off).toBeLessThan(1.5);
	await context.close();
});
