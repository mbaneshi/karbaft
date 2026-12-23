import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Browser, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * The surface of a piece (#670): a box's `shadow` and the `hover` steps
 * `grow`, `underline` and `bar`, in the browser. A shadow moves nothing, a
 * hard one turns with the line and reads on the ground behind it, the two
 * link cues also show to the keyboard, forced colours keep an edge, nothing
 * scrolls sideways on a phone, axe is clean. Baselines on one brand.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent', 'scales', 'scales-compact'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const leaf = (id: string, type: string, props: Record<string, unknown>) => ({ id, type, props });
const box = (id: string, style: Record<string, unknown>, variant?: string) => ({
	id,
	type: 'box',
	...(variant ? { variant } : {}),
	props: {},
	style,
	children: [
		leaf(`${id}-text`, 'text', { markdown: 'یک کادر نمونه با [یک پیوند](/) در متن.' }),
		leaf(`${id}-go`, 'button', { label: 'گفت‌وگو با ما', href: '/' })
	]
});

const BANDS = ['none', 'light', 'muted', 'brand', 'inverse'] as const;
const SURFACES = BANDS;
/** One hard box on every ground: a section of each band, a box of each surface. */
const grounds = () =>
	BANDS.map((band) => ({
		...(band === 'none' ? {} : { band }),
		blocks: SURFACES.map((s) => box(`g-${band}-${s}`, { shadow: 'hard', pad: 'm', ...(s === 'none' ? {} : { surface: s }) }))
	}));
/** A hard box standing in a painted box. */
const nested = () => [
	{
		blocks: (['brand', 'inverse', 'muted'] as const).map((outer) => ({
			id: `o-${outer}`,
			type: 'box',
			props: {},
			style: { surface: outer, pad: 'l' },
			children: [box(`n-${outer}`, { shadow: 'hard', surface: 'light', pad: 'm' }), box(`p-${outer}`, { shadow: 'hard', pad: 'm' })]
		}))
	}
];

const steps = (shadows: boolean) => {
	const s = (shadow: string, more: Record<string, unknown> = {}) => ({ ...(shadows ? { shadow } : {}), pad: 'm', radius: 'card', ...more });
	return [
		{
			blocks: [
				box('soft', s('soft')),
				box('deep', s('deep', { hover: 'grow' })),
				box('hard', s('hard', { hover: 'glow' })),
				box('flat', s('none'), 'card'),
				box('under', s('soft', { hover: 'underline' })),
				box('barred', s('soft', { hover: 'bar' }))
			]
		}
	];
};

const PAGES: Record<string, () => unknown[]> = {
	surface: () => steps(true),
	'surface-off': () => steps(false),
	'surface-grounds': () => [...grounds(), ...nested()]
};

const title = { blocks: [leaf('title', 'heading', { text: 'سایه و اشاره‌گر', level: 1 })] };

async function ensurePages(request: APIRequestContext, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	for (const [slug, sections] of Object.entries(PAGES)) {
		if ((await request.get(`${site}/${slug}`)).status() === 200) continue;
		const res = await request.post(`${site}/v1/entities/page`, {
			data: { data: { slug, title: 'سایه و اشاره‌گر', published: true, doc: { sections: [title, ...sections()] } } }
		});
		expect(res.ok(), await res.text()).toBe(true);
	}
}

async function open(browser: Browser, id: string, slug: string, opts: { mode?: 'light' | 'dark'; width?: number; forced?: boolean } = {}) {
	const context = await browser.newContext({
		viewport: { width: opts.width ?? 1280, height: 900 },
		colorScheme: opts.mode ?? 'light',
		reducedMotion: 'reduce',
		forcedColors: opts.forced ? 'active' : 'none',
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
	const res = await page.goto(`${origin(id)}/${slug}`);
	expect(res?.status(), `${id}/${slug}: status`).toBe(200);
	await page.evaluate(() => document.fonts.ready);
	return { context, page, external };
}

const rects = (page: Page) =>
	page.evaluate(() =>
		Array.from(document.querySelectorAll('main .block')).map((e) => {
			const r = e.getBoundingClientRect();
			return [e.id, Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)];
		})
	);
const style = (page: Page, selector: string, prop: string) =>
	page.locator(selector).first().evaluate((e, p) => getComputedStyle(e).getPropertyValue(p), prop);

/** Every hard box's shadow against the ground behind it: WCAG contrast and the sideways offset. */
const hardShadows = (page: Page) =>
	page.evaluate(() => {
		const rgb = (c: string) => (c.match(/rgba?\(([^)]*)\)/)![1].split(/[ ,/]+/).slice(0, 3).map(Number) as [number, number, number]);
		const light = ([r, g, b]: [number, number, number]) => {
			const f = (v: number) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : (((v / 255 + 0.055) / 1.055) ** 2.4));
			return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
		};
		const ground = (e: Element) => {
			for (let at = e.parentElement; at; at = at.parentElement) {
				const bg = getComputedStyle(at).backgroundColor;
				if (bg !== 'rgba(0, 0, 0, 0)' && bg !== 'transparent') return bg;
			}
			return 'rgb(255, 255, 255)';
		};
		return Array.from(document.querySelectorAll('.l-box[data-shadow="hard"]')).map((e) => {
			const shadow = getComputedStyle(e).boxShadow;
			const [a, b] = [light(rgb(shadow)), light(rgb(ground(e)))];
			const x = Number(shadow.replace(/rgba?\([^)]*\)/, '').trim().split(/\s+/)[0].replace('px', ''));
			return { id: e.id, ratio: (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05), x };
		});
	});

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensurePages(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`shadows in RTL: ${mode}, ${width} px`, async ({ browser }) => {
			for (const id of BRANDS) {
				const off = await open(browser, id, 'surface-off', { mode, width });
				const before = await rects(off.page);
				await off.context.close();

				const { context, page, external } = await open(browser, id, 'surface', { mode, width });
				expect(await rects(page), `${id}: a shadow moves nothing`).toEqual(before);
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${id}: nothing scrolls sideways`).toBeLessThanOrEqual(inner);
				for (const name of ['soft', 'deep', 'hard']) expect(await style(page, `#${name}`, 'box-shadow'), `${id}: ${name}`).not.toBe('none');
				expect(await style(page, '#flat', 'box-shadow'), `${id}: none takes the card's shadow`).toBe('none');
				if (id === 'karbaft') await expect(page).toHaveScreenshot(`surface-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
		});

for (const mode of ['light', 'dark'] as const)
	test(`a hard shadow reads on every ground and turns with the line: ${mode}`, async ({ browser }) => {
		for (const id of BRANDS) {
			const { context, page } = await open(browser, id, 'surface-grounds', { mode });
			for (const dir of ['rtl', 'ltr']) {
				await page.evaluate((d) => (document.documentElement.dir = d), dir);
				const shadows = await hardShadows(page);
				expect(shadows.length, `${id}: every hard box`).toBe(31);
				expect(
					shadows.filter((s) => s.ratio < 3).map((s) => `${s.id} ${s.ratio.toFixed(2)}`),
					`${id} ${dir}: shadows that do not read`
				).toEqual([]);
				expect(
					shadows.filter((s) => (dir === 'rtl' ? s.x >= 0 : s.x <= 0)).map((s) => `${s.id} ${s.x}`),
					`${id} ${dir}: offset to the end of the line`
				).toEqual([]);
			}
			await context.close();
		}
	});

test('underline and bar show to the pointer and the keyboard', async ({ browser }) => {
	for (const id of BRANDS) {
		const { context, page } = await open(browser, id, 'surface');
		expect(await style(page, '#under-go', 'text-decoration-line')).toBe('none');
		await page.locator('#under-go').hover();
		expect(await style(page, '#under-go', 'text-decoration-line')).toBe('underline');
		expect(await style(page, '#barred-go', 'background-size')).toBe('0px 2px');
		await page.locator('#barred-go').focus();
		await page.keyboard.press('Shift+Tab');
		await page.keyboard.press('Tab');
		expect(await style(page, '#barred-go', 'background-size'), `${id}: the bar on focus`).toBe('100% 2px');
		await context.close();
	}
});

test('soft and deep draw a lighter edge in dark mode only', async ({ browser }) => {
	for (const id of BRANDS) {
		for (const [mode, forced, edged] of [
			['light', '', false],
			['dark', '', true],
			['light', 'dark', true],
			['dark', 'light', false]
		] as const) {
			const { context, page } = await open(browser, id, 'surface', { mode });
			if (forced) await page.evaluate((m) => (document.documentElement.dataset.colorMode = m), forced);
			for (const name of ['soft', 'deep'])
				// The edge is the only ring with no offset, no blur and a 1px spread.
				expect((await style(page, `#${name}`, 'box-shadow')).includes('0px 0px 0px 1px'), `${id} ${mode} forced ${forced}: ${name}`).toBe(edged);
			await context.close();
		}
	}
});

test('forced colours give a shadowed box an edge', async ({ browser }) => {
	const { context, page } = await open(browser, 'karbaft', 'surface', { forced: true });
	for (const name of ['soft', 'deep', 'hard']) expect(await style(page, `#${name}`, 'outline-style')).toBe('solid');
	await context.close();
});
