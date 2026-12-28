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

/**
 * The connector (a line joining a stack's or a grid's blocks): a law office's
 * case file, down a column, and a dentist's answers, above three columns.
 */
const step = (id: string, i: number) =>
	node(`${id}-${i}`, 'box', { enter: 'rise' }, [
		leaf(`${id}-${i}-h`, 'heading', { text: `گام ${i}`, level: 3 }),
		text(`${id}-${i}-t`, 'مدارک را می‌گیریم، می‌خوانیم و راه پیش رو را می‌گوییم.')
	]);
const joined = [
	node('case', 'stack', { direction: 'column', gap: 'm', connector: 'line', sequence: 'calm' }, [1, 2, 3, 4, 5].map((i) => step('case', i))),
	node('answers', 'grid', { columns: { base: '1', tablet: '3' }, gap: 'l', connector: 'line', sequence: 'quick' }, [1, 2, 3].map((i) => step('answers', i)))
].map((b) => ({ blocks: [b] }));

test.describe('the connector', () => {
	test.beforeAll(async ({ playwright }) => {
		for (const id of BRANDS) {
			const request = await playwright.request.newContext();
			const site = origin(id);
			const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
			expect(login.status()).toBe(204);
			if ((await request.get(`${site}/connector`)).status() !== 200) {
				const res = await request.post(`${site}/v1/entities/page`, {
					data: { data: { slug: 'connector', title: 'خط پیوند', published: true, doc: { sections: joined } } }
				});
				expect(res.ok(), await res.text()).toBe(true);
			}
			await request.dispose();
		}
	});

	for (const mode of ['light', 'dark'] as const)
		for (const width of [360, 1280])
			test(`stands whole beside or above its blocks: ${mode}, ${width} px`, async ({ browser }) => {
				for (const id of BRANDS) {
					const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: mode, reducedMotion: 'reduce' });
					const page = await context.newPage();
					await page.goto(`${origin(id)}/connector`);
					expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
					const rail = (block: string) =>
						page.locator(`#${block}`).evaluate((e) => {
							const s = getComputedStyle(e);
							const child = e.firstElementChild!.getBoundingClientRect();
							const box = e.getBoundingClientRect();
							return {
								right: s.borderRightWidth,
								top: s.borderTopWidth,
								clear: s.borderRightColor === 'rgba(0, 0, 0, 0)' || s.borderTopColor === 'rgba(0, 0, 0, 0)',
								child: child.width,
								beside: box.right - child.right,
								drawn: getComputedStyle(e, '::before').content
							};
						});
					// Right to left: the rail of a column is on the right.
					const down = await rail('case');
					expect([down.right, down.top, down.clear, down.drawn], `${id}: the column`).toEqual(['2px', '0px', false, 'none']);
					expect(down.beside, `${id}: room beside the rail`).toBeGreaterThan(8);
					expect(down.child, `${id}: blocks keep their width`).toBeGreaterThanOrEqual(250);
					const across = await rail('answers');
					expect([across.right, across.top, across.clear], `${id}: the grid`).toEqual(width < 600 ? ['2px', '0px', false] : ['0px', '2px', false]);
					expect(across.child).toBeGreaterThanOrEqual(250);
					await context.close();
				}
			});

	test('is drawn once on the clock in the first section, and whole when in view below', async ({ browser }) => {
		for (const width of [360, 1280]) {
			const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'no-preference' });
			const page = await context.newPage();
			const started = Date.now();
			await page.goto(`${origin('karbaft')}/connector`);
			const scale = (block: string) => page.locator(`#${block}`).evaluate((e) => getComputedStyle(e, '::before').transform);
			const whole = (transform: string) => transform === 'none' || transform === 'matrix(1, 0, 0, 1, 0, 0)';
			// The line is there to be drawn: an unmoved transform on nothing would prove nothing.
			for (const block of ['case', 'answers']) expect(await page.locator(`#${block}`).evaluate((e) => getComputedStyle(e, '::before').content)).toBe('""');
			await expect.poll(async () => whole(await scale('case')), { timeout: 3500 }).toBe(true);
			expect(Date.now() - started, 'the opening line, at most three seconds').toBeLessThan(3500);
			await page.locator('#answers').scrollIntoViewIfNeeded();
			await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
			await expect.poll(async () => whole(await scale('answers'))).toBe(true);
			await context.close();
		}
	});

	/**
	 * The worst case of "in view": a short container that has only just fully
	 * entered, at the bottom of the screen, in the middle of a page and as its
	 * last one.
	 */
	test('is whole as soon as a short container is in full view, the last one too', async ({ browser }) => {
		const short = (id: string) => node(id, 'stack', { connector: 'line', sequence: 'calm' }, [step(id, 1), step(id, 2)]);
		const filler = (id: string) => node(id, 'box', { height: 'screen' }, [text(`${id}-t`, 'فاصله')]);
		const request = await (await browser.newContext()).request;
		const site = origin('karbaft');
		const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
		expect(login.status()).toBe(204);
		if ((await request.get(`${site}/connector-short`)).status() !== 200) {
			const doc = { sections: [filler('f1'), short('middle'), filler('f2'), short('last')].map((b) => ({ blocks: [b] })) };
			const res = await request.post(`${site}/v1/entities/page`, {
				data: { data: { slug: 'connector-short', title: 'کوتاه', published: true, doc } }
			});
			expect(res.ok(), await res.text()).toBe(true);
		}
		for (const width of [360, 1280]) {
			const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'no-preference' });
			const page = await context.newPage();
			await page.goto(`${site}/connector-short`);
			const scale = (block: string) => page.locator(`#${block}`).evaluate((e) => getComputedStyle(e, '::before').transform);
			const whole = (transform: string) => transform === 'none' || transform === 'matrix(1, 0, 0, 1, 0, 0)';
			// Still to be drawn below the screen, so the checks after mean something.
			expect(whole(await scale('middle'))).toBe(false);
			for (const block of ['middle', 'last']) {
				// One pixel past the end: a position may round to a fraction short of full view.
				await page.locator(`#${block}`).evaluate((e) => {
					e.scrollIntoView({ block: 'end', behavior: 'instant' });
					window.scrollBy({ top: 1, behavior: 'instant' });
				});
				await expect.poll(async () => whole(await scale(block)), { message: `${block} at ${width}` }).toBe(true);
			}
			await context.close();
		}
	});
});
