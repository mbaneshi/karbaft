import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { makeStoredPage } from './db.mjs';
import brands from './brands.json' with { type: 'json' };

/**
 * The look's measure of contrast (#670, line A): the text of every badge and
 * of every painted box against the ground it really stands on, in pixels.
 * axe and the theme's own gate judge a solid pair; a blend is a gradient and
 * a split badge has two grounds, and neither is measured by them.
 *
 * A page `contrast` holds a badge of each surface in each fill, a sticker of
 * each (large text), and a box of each surface with a line of text and a
 * link. Under the three brands, light and dark: the weakest pixel behind each
 * text gives at least 4.5 to 1, 3 to 1 for large text (WCAG 1.4.3). A pale
 * pair planted in the page turns the same measure red.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const SURFACES = [undefined, 'light', 'muted', 'brand', 'inverse', 'tone-1', 'tone-2', 'tone-3', 'tone-4', 'tone-5', 'tone-6', 'blend-1', 'blend-2', 'blend-3'] as const;
const FILLS = ['full', 'half', 'outline'] as const;
const name = (s?: string) => s ?? 'none';
const row = (id: string, children: unknown[]) => ({ id, type: 'stack', props: {}, style: { direction: 'row', gap: 'm' }, children });
const badge = (id: string, variant: string, text: string, fill: string, surface?: string) => ({ id, type: 'badge', variant, props: { text, fill }, style: surface ? { surface } : {} });

const sections = [
	{ blocks: [{ id: 'title', type: 'heading', props: { text: 'تباین', level: 1 } }] },
	...SURFACES.map((s) => ({
		blocks: [
			row(`r-${name(s)}`, FILLS.map((f) => badge(`b-${name(s)}-${f}`, 'default', 'اکنون', f, s))),
			row(`s-${name(s)}`, FILLS.map((f) => badge(`k-${name(s)}-${f}`, 'sticker', 'رایگان', f, s))),
			{
				id: `x-${name(s)}`,
				type: 'box',
				props: {},
				style: { pad: 'm', ...(s ? { surface: s } : {}) },
				children: [{ id: `t-${name(s)}`, type: 'text', props: { markdown: 'یک خط نوشته با [یک پیوند](/) در آن.' } }]
			}
		]
	}))
];

async function ensurePage(request: APIRequestContext, id: string) {
	const site = origin(id);
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await makeStoredPage(request, id, site, 'contrast', 'تباین', sections);
}

type Measured = { id: string; ratio: number; needs: number; color: string };

/**
 * Every text of `selector`, with the weakest contrast between its colour and
 * a pixel of what is painted behind its letters. Two pictures of the whole
 * page, one with the text hidden: where the two differ a letter stands, and
 * the picture without text says what its ground is there. (A text's box also
 * holds the round edge of a pill: that is no ground of a letter.)
 */
async function measure(page: Page, selector: string): Promise<Measured[]> {
	const texts = await page.evaluate((selector) => {
		const out: { id: string; color: string; large: boolean; x: number; y: number; w: number; h: number }[] = [];
		for (const el of document.querySelectorAll<HTMLElement>(selector)) {
			const range = document.createRange();
			range.selectNodeContents(el);
			const r = range.getBoundingClientRect();
			const c = getComputedStyle(el);
			const size = parseFloat(c.fontSize);
			const id = el.id || el.closest('[id]')!.id + (el.tagName === 'A' ? ' link' : '');
			// WCAG large text: 24 px, or 18.66 px and bold.
			out.push({ id, color: c.color, large: size >= 24 || (size >= 18.66 && Number(c.fontWeight) >= 700), x: r.left + scrollX, y: r.top + scrollY, w: r.width, h: r.height });
		}
		return out;
	}, selector);
	const shown = await page.screenshot({ fullPage: true });
	const hide = await page.addStyleTag({ content: '*{color:transparent!important;-webkit-text-fill-color:transparent!important;text-shadow:none!important;text-decoration-color:transparent!important}' });
	const png = await page.screenshot({ fullPage: true });
	await hide.evaluate((e) => e.remove());
	return page.evaluate(
		async ([urls, texts]) => {
			const [ground, letters] = await Promise.all(
				(urls as string[]).map(async (url) => {
					const bitmap = await createImageBitmap(await (await fetch(url)).blob());
					const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
					const context = canvas.getContext('2d')!;
					context.drawImage(bitmap, 0, 0);
					return context;
				})
			);
			const scale = ground.canvas.width / document.documentElement.scrollWidth;
			const light = (r: number, g: number, b: number) => {
				const f = (v: number) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4);
				return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
			};
			return (texts as { id: string; color: string; large: boolean; x: number; y: number; w: number; h: number }[]).map((t) => {
				const [r, g, b] = t.color.match(/rgba?\(([^)]*)\)/)![1].split(/[ ,/]+/).slice(0, 3).map(Number);
				const text = light(r, g, b);
				const box = [Math.floor(t.x * scale), Math.floor(t.y * scale), Math.max(1, Math.ceil(t.w * scale)), Math.max(1, Math.ceil(t.h * scale))] as const;
				const [d, l] = [ground.getImageData(...box).data, letters.getImageData(...box).data];
				let ratio = Infinity;
				for (let i = 0; i < d.length; i += 4) {
					// A letter stands here: the two pictures differ.
					if (![0, 1, 2].some((c) => Math.abs(d[i + c] - l[i + c]) > 8)) continue;
					const under = light(d[i], d[i + 1], d[i + 2]);
					ratio = Math.min(ratio, (Math.max(text, under) + 0.05) / (Math.min(text, under) + 0.05));
				}
				// No letter found (the text is its ground's colour): the weakest there is.
				return { id: t.id, ratio: ratio === Infinity ? 1 : Math.round(ratio * 100) / 100, needs: t.large ? 3 : 4.5, color: t.color };
			});
		},
		[[png, shown].map((p) => `data:image/png;base64,${p.toString('base64')}`), texts] as const
	);
}

const TEXTS = '.l-badge > span, .l-box p, .l-box p a';
const weak = (all: Measured[]) => all.filter((m) => m.ratio < m.needs).map((m) => `${m.id}: ${m.ratio} to 1, needs ${m.needs} (${m.color})`);

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensurePage(request, id);
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	test(`every badge and painted box has its contrast, measured on its ground: ${mode}`, async ({ browser }) => {
		for (const id of BRANDS) {
			const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: mode, reducedMotion: 'reduce', locale: 'fa-IR' });
			const page = await context.newPage();
			expect((await page.goto(`${origin(id)}/contrast`))?.status(), `${id}: status`).toBe(200);
			await page.evaluate(() => document.fonts.ready);
			const all = await measure(page, TEXTS);
			// 14 surfaces × (3 badges + 3 stickers + a line and its link).
			expect(all.length, `${id}: every text was measured`).toBe(SURFACES.length * 8);
			expect(weak(all), `${id}, ${mode}: texts under their contrast`).toEqual([]);
			await context.close();
		}
	});

test('a planted pale pair turns the measure red', async ({ browser }) => {
	const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: 'light', locale: 'fa-IR' });
	const page = await context.newPage();
	await page.goto(`${origin('karbaft')}/contrast`);
	await page.evaluate(() => document.fonts.ready);
	// One badge's text made pale on its own ground, and one line of text in a box.
	await page.addStyleTag({ content: '[id="b-none-outline"]>span{color:#9aa0a6!important}[id="t-light"] p{color:#b0b0b0!important}' });
	const found = weak(await measure(page, TEXTS)).map((line) => line.split(':')[0]);
	expect(found).toContain('b-none-outline');
	expect(found).toContain('t-light');
	await context.close();
});
