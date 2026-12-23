import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for the layout primitives (UI primitives stage 5b,
 * #670): one page arranging blocks in a box with a backdrop, a stack that
 * turns into a row from the tablet screen up, grids of one to three equal
 * and of two unequal columns, a divider and a centred stack, under the
 * three brands × light/dark × 360/1280 px. Evidence: right-to-left, no
 * sideways scroll, axe clean, nothing loaded from another host, and the
 * same accessibility tree for every brand. No screenshot baselines
 * (decision B12): the founder sees the primitives on a real page.
 *
 * The page is created through the API, as catalogue.spec.ts creates its
 * own, with the admin user serve.mjs makes for every brand's site.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const SAMPLES = ['room', 'smile', 'tooth', 'person', 'room', 'smile'];

const leaf = (id: string, type: string, props: Record<string, unknown>) => ({ id, type, props });
const node = (id: string, type: string, style: Record<string, unknown>, children: unknown[], props = {}) => ({
	id,
	type,
	props,
	style,
	children
});
const button = (id: string, label: string, kind = 'primary') => leaf(id, 'button', { label, href: '/contact', kind });
const text = (id: string, markdown: string) => leaf(id, 'text', { markdown });
const image = (id: string, sample: string) =>
	leaf(id, 'image', { image_src: `/static/samples/${sample}.svg`, image_alt: `نمونهٔ تصویر ${id}` });

// The longest term and value the block allows, without a space to break at.
const facts = {
	items: [
		{ term: 'ن'.repeat(60), value: 'م'.repeat(300) },
		{ term: 'تلفن', value: '۰۲۱ ۰۰۰۰ ۰۰۰۰', href: 'tel:02100000000' },
		{ term: 'ساعت کار', value: 'شنبه تا چهارشنبه، ۹ تا ۱۷' }
	]
};

const sections = [
	node(
		'hero-box',
		'box',
		{ surface: 'inverse', scrim: 'strong', height: 'half', radius: 'card', pad: 'l', align: 'center' },
		[
			leaf('hero-title', 'heading', { text: 'کار شما، به سادهٔ ممکن', level: 1 }),
			text('hero-text', 'یک کادر با تصویر زمینه، پرده و متنی که خوانا می‌ماند.'),
			button('hero-cta', 'گفت‌وگو با ما')
		],
		{ backdrop: '/static/samples/room.svg' }
	),
	node('row', 'stack', { direction: { base: 'column', tablet: 'row' }, gap: 'm', justify: 'between' }, [
		button('row-1', 'خدمات'),
		button('row-2', 'نمونه‌کارها', 'quiet'),
		button('row-3', 'تماس', 'quiet')
	]),
	node(
		'gallery',
		'grid',
		{ columns: { base: '1', tablet: '2', desktop: '3' } },
		SAMPLES.map((s, i) => image(`img-${i + 1}`, s))
	),
	node('pair', 'grid', { tracks: 'start_wide', gap: 'l' }, [
		text('pair-text', 'ستون پهن‌تر در آغاز، ستون باریک‌تر در پایان؛ روی گوشی زیر هم.'),
		image('pair-image', 'person')
	]),
	leaf('rule', 'divider', {}),
	node('brand-plain', 'stack', {}, [button('brand-1', 'رنگ اصلی سایت', 'brand')]),
	node('facts-rows', 'stack', {}, [{ ...leaf('facts-r', 'facts', facts), variant: 'rows' }]),
	node('facts-cells', 'stack', {}, [{ ...leaf('facts-c', 'facts', facts), variant: 'cells' }]),
	node('closing', 'stack', { align: 'center' }, [
		leaf('closing-title', 'heading', { text: 'آماده‌اید؟', level: 2 }),
		text('closing-text', 'یک پشتهٔ وسط‌چین با تیتر و متن.')
	])
]
	.map((b) => ({ blocks: [b] }) as { blocks: unknown[]; band?: string })
	.concat({ band: 'brand', blocks: [button('brand-2', 'رنگ اصلی سایت', 'brand')] });

const ensureLayoutPage = (request: APIRequestContext, site: string) => ensurePage(request, site, 'layout', 'چیدمان', sections);

async function ensurePage(request: APIRequestContext, site: string, slug: string, title: string, sections: unknown[]) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${site}/${slug}`)).status() === 200) return;
	const res = await request.post(`${site}/v1/entities/page`, {
		data: { data: { slug, title, published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensureLayoutPage(request, origin(id));
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`every primitive in RTL at 360 and 1280: ${mode}, ${width} px`, async ({ browser }) => {
			const trees: Record<string, string> = {};
			for (const id of BRANDS) {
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
					(url) => url.origin !== origin(id),
					(route) => {
						external.push(route.request().url());
						return route.abort();
					}
				);
				await page.goto(`${origin(id)}/layout`);
				await page.evaluate(() => document.fonts.ready);
				await page.evaluate(() => Promise.all([...document.images].map((i) => ((i.loading = 'eager'), i.decode().catch(() => {})))));
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);
				for (const c of ['hero-box', 'row', 'gallery', 'pair', 'rule', 'brand-plain', 'facts-rows', 'facts-cells', 'brand-2', 'closing'])
					await expect(page.locator(`#${c}`), `${id}: ${c} renders`).toBeVisible();
				// The stack is a row from the tablet screen up, a column below it.
				const flow = await page.locator('#row').evaluate((e) => getComputedStyle(e).flexDirection);
				expect(flow, `${id}: the stack's direction`).toBe(width >= 1280 ? 'row' : 'column');
				const columns = await page.locator('#gallery').evaluate((e) => getComputedStyle(e).gridTemplateColumns.split(' ').length);
				expect(columns, `${id}: the grid's columns`).toBe(width >= 1280 ? 3 : 1);
				// Term over value on a phone, term at the inline start beside it on a wide screen.
				const [term, value] = await Promise.all(
					['dt', 'dd'].map((t) => page.locator(`#facts-r ${t}`).nth(2).boundingBox())
				);
				if (width >= 1280) expect(term!.x, `${id}: the term is at the start`).toBeGreaterThan(value!.x);
				else expect(value!.y, `${id}: the value is under the term`).toBeGreaterThan(term!.y);
				// A brand button stands out from a brand band, and takes its pair swapped there.
				const colours = (sel: string) =>
					page.locator(sel).evaluate((e) => [getComputedStyle(e).backgroundColor, getComputedStyle(e).color]);
				const plain = await colours('#brand-1 > span');
				expect(await colours('#brand-2 > span'), `${id}: brand on brand`).toEqual([plain[1], plain[0]]);
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				trees[id] = await page.locator('body').ariaSnapshot();
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
			for (const id of BRANDS) expect(trees[id], `${id}: accessibility tree`).toBe(trees.karbaft);
		});

for (const variant of ['default', 'compact'] as const)
	test(`a ${variant} form in a three-column grid keeps its inputs inside the form`, async ({ page }) => {
		const site = origin('karbaft');
		await ensurePage(page.request, site, `narrow-form-${variant}`, 'فرم در ستون باریک', [
			{
				blocks: [
					node('cols', 'grid', { columns: { base: '1', tablet: '3' } }, [
						{ ...leaf('signup', 'form', { title: 'ثبت‌نام', target: 'lead' }), ...(variant === 'compact' && { variant }) },
						text('beside-1', 'ستون دوم.'),
						text('beside-2', 'ستون سوم.')
					])
				]
			}
		]);
		for (const width of [360, 768, 1280]) {
			await page.setViewportSize({ width, height: 900 });
			await page.goto(`${site}/narrow-form-${variant}`);
			await page.evaluate(() => document.fonts.ready);
			const form = (await page.locator('main form.lead').boundingBox())!;
			const inputs = page.locator('main form.lead :is([name=name], [name=phone], [name=message])');
			await expect(inputs).toHaveCount(variant === 'compact' ? 2 : 3);
			for (const input of await inputs.all()) {
				const box = (await input.boundingBox())!;
				expect(box.x, `${width}: starts inside the form`).toBeGreaterThanOrEqual(form.x - 0.5);
				expect(box.x + box.width, `${width}: ends inside the form`).toBeLessThanOrEqual(form.x + form.width + 0.5);
			}
			const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
			expect(scroll, `${width}: no sideways scroll`).toBeLessThanOrEqual(inner);
		}
	});
