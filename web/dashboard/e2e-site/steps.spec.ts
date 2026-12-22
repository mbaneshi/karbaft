import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for steps on a node (#670 package 1, ADR 0670): a text
 * node's size, and the site's palette on a section and a box. A page
 * `steps` holds every size on a heading of each level, a paragraph and a
 * button, then a section and a box on every tone and on every blend, each
 * holding a heading, a muted paragraph, a button and a link.
 *
 * Under the three brands × light/dark × 360/1280 px: right to left, no
 * sideways scroll, axe clean, nothing loaded from another host, the same
 * accessibility tree for every brand, every blend band touching both edges
 * of the screen, text on a blend reading against both of its stops as the
 * browser computed them, and every palette ground and its text the same in
 * dark mode as in light. On the site `steps`, which carries its own
 * palette, ground and `2xl`: each sized node's computed font size is its
 * step's value at that width, again under every look and every type pair,
 * and the page's ground is the site's in light mode and the derivation's
 * in dark mode. Baselines on the brand `karbaft`.
 *
 * The pages are created through the API, as full-width.spec.ts creates its
 * own, with the admin user serve.mjs makes for every site. The site
 * `steps` is this file's own, so changing its theme moves no other spec.
 */

type Site = { port: number; theme: Record<string, unknown> };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const SIZES = ['sm', 'md', 'lg', 'xl', '2xl', 'display'] as const;
const TONES = [1, 2, 3, 4, 5, 6].map((n) => `tone-${n}`);
const BLENDS = [1, 2, 3].map((n) => `blend-${n}`);
const PALETTE = [...TONES, ...BLENDS];
/** A sized node of each kind: four heading levels, a paragraph, a button. */
const KINDS = ['h1', 'h2', 'h3', 'h4', 'p', 'b'] as const;

const leaf = (id: string, type: string, props: Record<string, unknown>, extra: Record<string, unknown> = {}) => ({ id, type, props, ...extra });
function sized(kind: (typeof KINDS)[number], size: string) {
	const id = `${kind}-${size}`;
	const style = { style: { size } };
	if (kind === 'p') return leaf(id, 'paragraph', { text: 'نوشته‌ای با این اندازه' }, style);
	if (kind === 'b') return leaf(id, 'button', { label: 'دکمه', href: '/contact', kind: 'primary' }, style);
	return leaf(id, 'heading', { text: 'تیتر', level: Number(kind.slice(1)) }, style);
}
/** What every palette ground holds: a heading, a muted paragraph, a button and a link. */
const held = (at: string) => [
	leaf(`${at}-title`, 'heading', { text: 'تیتری روی این زمینه', level: 3 }),
	leaf(`${at}-muted`, 'paragraph', { text: 'نوشته‌ای کم‌رنگ‌تر که باید خوانا بماند.' }, { variant: 'muted' }),
	leaf(`${at}-cta`, 'button', { label: 'گفت‌وگو با ما', href: '/contact', kind: 'primary' }),
	leaf(`${at}-link`, 'text', { markdown: 'و یک [پیوند به صفحهٔ تماس](/contact) در میان متن.' })
];
const sections = [
	...KINDS.map((kind) => ({ blocks: SIZES.map((size) => sized(kind, size)) })),
	...PALETTE.flatMap((step) => [
		{ id: `band-${step}`, band: step, blocks: held(`band-${step}`) },
		{ blocks: [{ id: `box-${step}`, type: 'box', props: {}, style: { surface: step, pad: 'l', radius: 'card' }, children: held(`box-${step}`) }] }
	])
];

async function login(request: APIRequestContext, site: string) {
	const res = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(res.status()).toBe(204);
}
async function ensurePage(request: APIRequestContext, site: string) {
	await login(request, site);
	if ((await request.get(`${site}/steps`)).status() === 200) return;
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug: 'steps', title: 'اندازه و رنگ', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}
/** Sets the theme; on a version conflict the server names the current version, so retry with it. */
async function setTheme(request: APIRequestContext, site: string, value: Record<string, unknown>) {
	let version = 0;
	for (let i = 0; i < 3; i++) {
		const res = await request.post(`${site}/v1/commands/settings.update`, { data: { group: 'theme', value, version } });
		if (res.ok()) return;
		const body = await res.json();
		expect(res.status(), JSON.stringify(body)).toBe(409);
		version = body.current_version;
	}
	throw new Error('theme version kept changing');
}

/** Opens the page of a site offline and waits for its fonts. */
async function show(page: Page, id: string, external: string[]) {
	await page.route(
		(url) => url.origin !== origin(id),
		(route) => {
			external.push(route.request().url());
			return route.abort();
		}
	);
	const res = await page.goto(`${origin(id)}/steps`);
	expect(res?.status(), `${id}: status`).toBe(200);
	await page.evaluate(() => document.fonts.ready);
}

type Rgb = [number, number, number];
/** WCAG relative luminance and contrast of two sRGB colours. */
function luminance([r, g, b]: Rgb) {
	const lin = (c: number) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4);
	return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}
function contrast(a: Rgb, b: Rgb) {
	const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
	return (hi + 0.05) / (lo + 0.05);
}
/** The `rgb(r, g, b)` colours in a computed value, in order. */
function colours(css: string): Rgb[] {
	const out: Rgb[] = [];
	for (const part of css.split('rgb(').slice(1)) out.push(part.split(')')[0].split(',').map((n) => Number(n.trim())) as Rgb);
	return out;
}

/** What a palette ground and the text on it compute to. */
const ground = (page: Page, id: string) =>
	page.evaluate((id) => {
		// A section carries no id of its own on the page: a band is found from what it holds.
		const el = id.startsWith('band-') ? document.getElementById(`${id}-title`)!.closest('section')! : document.getElementById(id)!;
		const cs = getComputedStyle(el);
		const of = (suffix: string, pick = (e: Element) => e) => getComputedStyle(pick(document.getElementById(`${id}-${suffix}`)!)).color;
		const r = el.getBoundingClientRect();
		return {
			background: cs.backgroundColor,
			image: cs.backgroundImage,
			border: cs.borderImageSource,
			outset: cs.borderImageOutset,
			left: r.left,
			right: r.right,
			text: [of('title'), of('muted'), of('link'), of('link', (e) => e.querySelector('a')!)]
		};
	}, id);

const fontSizes = (page: Page) =>
	page.evaluate(
		([kinds, sizes]) => {
			const out: Record<string, number> = {};
			for (const k of kinds) for (const s of sizes) out[`${k}-${s}`] = parseFloat(getComputedStyle(document.getElementById(`${k}-${s}`)!).fontSize);
			// What each named type step of the site computes to, on a probe the page does not draw.
			const probe = document.createElement('span');
			document.body.append(probe);
			for (const s of ['sm', 'md', 'lg', 'xl']) {
				probe.style.fontSize = `var(--font-size-${s})`;
				out[`step-${s}`] = parseFloat(getComputedStyle(probe).fontSize);
			}
			probe.remove();
			out.rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
			return out;
		},
		[KINDS, SIZES] as unknown as string[][]
	);
/** `clamp(min rem, vw of the width, max rem)` in pixels. */
const fluid = (rem: number, width: number, min: number, vw: number, max: number) => Math.min(Math.max(min * rem, (vw / 100) * width), max * rem);

test.describe.configure({ mode: 'serial' });

/** What each palette ground computed to in light mode, to hold dark mode against. */
const inLight: Record<string, string> = {};

test.beforeAll(async ({ playwright }) => {
	for (const id of [...BRANDS, 'steps']) {
		const request = await playwright.request.newContext();
		await ensurePage(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`sizes and the palette in RTL: ${mode}, ${width} px`, async ({ browser }) => {
			const trees: Record<string, string> = {};
			for (const id of BRANDS) {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const external: string[] = [];
				const page = await context.newPage();
				await show(page, id, external);
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth] as const);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);

				// A size never makes a step smaller than the one before it.
				const sizes = await fontSizes(page);
				for (const kind of KINDS)
					for (let i = 1; i < SIZES.length; i++)
						expect(sizes[`${kind}-${SIZES[i]}`], `${id}: ${kind} ${SIZES[i]} is not below ${SIZES[i - 1]}`).toBeGreaterThanOrEqual(sizes[`${kind}-${SIZES[i - 1]}`]);

				for (const step of PALETTE) {
					for (const at of [`band-${step}`, `box-${step}`]) {
						const g = await ground(page, at);
						// A palette step is the site's colour in both modes: ground and text are the same.
						const drawn = JSON.stringify([g.background, g.image, g.border, g.text]);
						if (mode === 'light') inLight[`${id}-${width}-${at}`] = drawn;
						else expect(drawn, `${id}: ${at} is the same in dark mode as in light`).toBe(inLight[`${id}-${width}-${at}`]);
						const blend = step.startsWith('blend');
						// A blend is drawn from two stops; a tone is one flat colour.
						const stops = blend ? colours(at.startsWith('band') ? g.border : g.image) : colours(g.background);
						expect(stops.length, `${id}: ${at} has ${blend ? 'two stops' : 'one colour'} (${g.image} / ${g.border})`).toBe(blend ? 2 : 1);
						for (const text of g.text)
							for (const stop of stops)
								expect(contrast(colours(text)[0], stop), `${id}: ${at}: text ${text} on rgb(${stop.join(', ')})`).toBeGreaterThanOrEqual(4.5);
					}
					// A band, a tone's too, reaches both edges of the screen through its outset;
					// its own box stays on the page's measure.
					const band = await ground(page, `band-${step}`);
					expect(band.outset, `${id}: band-${step} is outset to the screen's edges`).toBe(`0 ${width}px`);
				}
				if (id === 'karbaft') await expect(page).toHaveScreenshot(`steps-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				trees[id] = await page.locator('main').ariaSnapshot();
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
			// A size or a colour changes how a node looks, never what it is.
			for (const id of BRANDS.slice(1)) expect(trees[id], `${id}: the same accessibility tree as ${BRANDS[0]}`).toBe(trees[BRANDS[0]]);
		});

test.describe('on a site with its own palette, ground and 2xl', () => {
	const site = origin('steps');
	const own = SITES.steps.theme;

	/** Each sized node against its step's value at this width. */
	async function checkSizes(page: Page, width: number, what: string, exact?: { xxl: number; display: number }) {
		const sizes = await fontSizes(page);
		for (const kind of KINDS) {
			for (const s of ['sm', 'md', 'lg', 'xl'])
				expect(Math.abs(sizes[`${kind}-${s}`] - sizes[`step-${s}`]), `${what}: ${kind}-${s} is the site's ${s} (${sizes[`step-${s}`]} px), got ${sizes[`${kind}-${s}`]}`).toBeLessThanOrEqual(0.01);
			// The two fluid steps never fall below the step before them, at any look.
			expect(sizes[`${kind}-2xl`], `${what}: ${kind}-2xl is at least xl`).toBeGreaterThanOrEqual(sizes[`${kind}-xl`] - 0.01);
			expect(sizes[`${kind}-display`], `${what}: ${kind}-display is at least 2xl`).toBeGreaterThanOrEqual(sizes[`${kind}-2xl`] - 0.01);
			if (exact) {
				const want = { '2xl': fluid(sizes.rem, width, 1.5, 4, exact.xxl), display: fluid(sizes.rem, width, 2, 6, exact.display) };
				for (const s of ['2xl', 'display'] as const)
					expect(Math.abs(sizes[`${kind}-${s}`] - want[s]), `${what}: ${kind}-${s} is ${want[s]} px at ${width} px, got ${sizes[`${kind}-${s}`]}`).toBeLessThanOrEqual(0.01);
			}
		}
	}

	for (const width of [360, 1280])
		test(`each size is its step's value, under every look and type pair: ${width} px`, async ({ browser, playwright }) => {
			test.setTimeout(180_000);
			const api = await playwright.request.newContext();
			await login(api, site);
			const schema = JSON.stringify(await (await api.get(`${site}/v1/schema`)).json());
			// The looks and the type pairs the server offers, read from its own theme form.
			const choices = (field: string): string[] => {
				const found: string[][] = [];
				JSON.parse(schema, (k, v) => (k === field && v && Array.isArray(v.enum) ? (found.push(v.enum.filter((x: unknown) => typeof x === 'string')), v) : v));
				return found[0] ?? [];
			};
			const looks = choices('look');
			const pairs = choices('type_pair');
			expect(looks.length, 'the looks the server offers').toBeGreaterThanOrEqual(11);
			expect(pairs.length, 'the type pairs the server offers').toBeGreaterThanOrEqual(6);
			const context = await browser.newContext({ viewport: { width, height: 900 }, locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
			const page = await context.newPage();
			try {
				// The site's own values: its 2xl ends at 3rem; the display step is the platform's 3.5rem.
				await setTheme(api, site, own);
				await show(page, 'steps', []);
				await checkSizes(page, width, 'own theme', { xxl: 3, display: 3.5 });
				for (const look of looks) {
					await setTheme(api, site, { ...own, look });
					await page.reload();
					await page.evaluate(() => document.fonts.ready);
					await checkSizes(page, width, `look ${look}`);
				}
				// A site with a large xl (2rem): on a phone a fluid size sits at its floor, and 2xl still is not under xl.
				const scales = (own as { scales: { type: Record<string, number> } }).scales;
				await setTheme(api, site, { ...own, scales: { ...scales, type: { ...scales.type, xl: 2 } } });
				await page.reload();
				await page.evaluate(() => document.fonts.ready);
				await checkSizes(page, width, 'a large xl');
				expect((await fontSizes(page))['h2-xl'], 'the large xl is drawn').toBeCloseTo(2 * (await fontSizes(page)).rem, 1);
				// Under `editorial`, which sets its own h1 size, a site with its own `display`: the block's size still shows.
				await setTheme(api, site, { ...own, look: 'editorial', scales: { ...scales, type: { ...scales.type, display: 5 } } });
				await page.reload();
				await page.evaluate(() => document.fonts.ready);
				await checkSizes(page, width, 'editorial with its own display', { xxl: 3, display: 5 });
				for (const type_pair of pairs) {
					await setTheme(api, site, { ...own, type_pair });
					await page.reload();
					await page.evaluate(() => document.fonts.ready);
					await checkSizes(page, width, `type pair ${type_pair}`, { xxl: 3, display: 3.5 });
				}
			} finally {
				await setTheme(api, site, own);
				await context.close();
				await api.dispose();
			}
		});

	test("the page's ground is the site's in light mode and the derivation's in dark mode", async ({ browser, playwright }) => {
		const api = await playwright.request.newContext();
		await login(api, site);
		const seen: Record<string, string> = {};
		const { palette: _own, ...plain } = own as { palette: unknown };
		for (const [name, theme] of [
			['own', own],
			['plain', plain]
		] as const) {
			await setTheme(api, site, theme);
			for (const mode of ['light', 'dark'] as const) {
				const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: mode, locale: 'fa-IR', timezoneId: 'Asia/Tehran' });
				const page = await context.newPage();
				await show(page, 'steps', []);
				seen[`${name}-${mode}`] = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
				if (name === 'own') {
					// The site's own tone reaches its band and its box; text on the ground still reads.
					const tone = await ground(page, 'box-tone-2');
					expect(tone.background, `${mode}: the site's own tone-2`).toBe('rgb(56, 200, 190)');
					const text = await page.locator('#p-md').evaluate((e) => getComputedStyle(e).color);
					expect(contrast(colours(text)[0], colours(seen[`own-${mode}`])[0]), `${mode}: text on the ground`).toBeGreaterThanOrEqual(4.5);
					const axe = await new AxeBuilder({ page }).analyze();
					expect(axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`), `${mode}: axe on the own palette`).toEqual([]);
				}
				await context.close();
			}
		}
		await setTheme(api, site, own);
		await api.dispose();
		expect(seen['own-light'], "light: the site's ground").toBe('rgb(255, 248, 237)');
		expect(seen['plain-light'], 'light, no ground: the derivation chooses').not.toBe(seen['own-light']);
		expect(seen['own-dark'], 'dark: the ground changes nothing').toBe(seen['plain-dark']);
	});
});
