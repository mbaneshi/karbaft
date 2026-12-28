import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import brands from './brands.json' with { type: 'json' };
import { storePageDoc } from './db.mjs';

/**
 * Kind `place` (span, span_rows, stay): where a block stands in its parent, made from page
 * data alone. A magazine front page (a lead card two columns wide and two rows tall, a wide
 * card, a closing band across the row) and a product page whose buy box stays in view.
 *
 * Checked at 360 (phone), 700 (the tablet screen) and 1280 px, right to left and left to
 * right (the same page with `dir` turned on the document: every rule is logical, so it
 * mirrors), light and dark: no sideways scroll, the shapes, the data order in the DOM, and the
 * buy box staying put while the page scrolls. Set PLACE_PICS to a folder to save pictures.
 *
 * The three keys are only read in this release, so these pages are stored by hand: what is
 * checked is how a stored page is drawn.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;
const PICS = process.env.PLACE_PICS;

const card = (id: string, title: string, style: Record<string, unknown>) => ({
	id,
	type: 'box',
	props: {},
	style: { pad: 'm', radius: 'card', ...style },
	children: [
		{ id: `${id}-h`, type: 'heading', props: { text: title, level: 2 } },
		{ id: `${id}-p`, type: 'paragraph', props: { text: 'یک خط کوتاه زیر عنوان برای دیدن اندازهٔ کارت' } }
	]
});

const MAG = ['lead', 'n1', 'n2', 'wide', 'n3', 'n4', 'band'];
const magazine = {
	sections: [
		{
			blocks: [
				{
					id: 'mag',
					type: 'grid',
					props: {},
					style: { columns: { base: '1', tablet: '2', desktop: '4' }, gap: 'm' },
					children: [
						card('lead', 'خبر اصلی', { surface: 'brand', span: { base: '1', tablet: '2' }, span_rows: { base: '1', desktop: '2' } }),
						card('n1', 'خبر یک', { surface: 'muted' }),
						card('n2', 'خبر دو', { surface: 'muted' }),
						card('wide', 'گزارش ویژه', { surface: 'muted', span: { base: '1', tablet: '2' } }),
						card('n3', 'خبر سه', { surface: 'muted' }),
						card('n4', 'خبر چهار', { surface: 'muted' }),
						card('band', 'نوار پایانی', { surface: 'inverse', span: 'full' })
					]
				}
			]
		}
	]
};

const PROD = ['details', 'buy'];
const long = Array.from({ length: 9 }, (_, i) => ({
	id: `d-p${i}`,
	type: 'paragraph',
	props: { text: 'توضیحات محصول؛ یک بند بلند برای اینکه صفحه به اندازهٔ کافی بالا و پایین برود. '.repeat(3) }
}));
const product = {
	sections: [
		{
			blocks: [
				{
					id: 'prod',
					type: 'grid',
					props: {},
					style: { columns: { base: '1', tablet: '3' }, gap: 'm' },
					children: [
						{ id: 'details', type: 'box', props: {}, style: { pad: 'm', span: { base: '1', tablet: '2' } }, children: [{ id: 'd-h', type: 'heading', props: { text: 'تخته بادی', level: 1 } }, ...long] },
						card('buy', 'خرید', { surface: 'inverse', stay: { base: 'off', tablet: 'on' } })
					]
				}
			]
		}
	]
};

const stackPage = {
	sections: [
		{
			blocks: [
				{
					id: 'col',
					type: 'stack',
					props: {},
					children: [
						card('stay-box', 'می‌ماند', { surface: 'muted', stay: { base: 'off', tablet: 'on' } }),
						card('plain-box', 'عادی', { surface: 'muted' })
					]
				},
				{
					id: 'veil',
					type: 'box',
					props: {},
					style: { surface: 'inverse', scrim: 'strong', pad: 'm', stay: { base: 'on', desktop: 'off' } },
					children: [{ id: 'veil-p', type: 'paragraph', props: { text: 'نوشتهٔ روی پرده' } }]
				}
			]
		}
	]
};

test.beforeAll(async ({ playwright }) => {
	const request: APIRequestContext = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	// Safe to repeat: every worker runs this. A page is made without the place keys, which no
	// door writes, and then given its document in the database. A create that lost the race to
	// another worker is fine: the page is there, and every worker stores the same document.
	for (const [slug, doc] of [['place-magazine', magazine], ['place-product', product], ['place-stack', stackPage]] as const) {
		const plain = JSON.parse(JSON.stringify(doc, (key, value) => (['span', 'span_rows', 'stay'].includes(key) ? undefined : value)));
		const res = await request.post(`${origin}/v1/entities/page`, { data: { data: { slug, title: slug, published: true, doc: plain } } });
		if (!res.ok()) expect((await request.get(`${origin}/${slug}`)).status(), await res.text()).toBe(200);
		storePageDoc('karbaft', slug, doc);
	}
	await request.dispose();
});

type Box = { x: number; y: number; width: number; height: number };
const rect = async (page: Page, id: string): Promise<Box> => (await page.locator(`#${id}`).boundingBox())!;
const near = (a: number, b: number, tol = 3) => Math.abs(a - b) <= tol;
const ids = (page: Page, grid: string) => page.locator(`#${grid} > *`).evaluateAll((els) => els.map((e) => e.id));

for (const mode of ['light', 'dark'] as const)
	for (const dir of ['rtl', 'ltr'] as const)
		for (const width of [360, 700, 1280])
			test(`magazine: ${dir}, ${mode}, ${width} px`, async ({ browser }) => {
				const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: mode, reducedMotion: 'reduce' });
				const page = await context.newPage();
				await page.goto(`${origin}/place-magazine`);
				await page.evaluate((d) => {
					document.documentElement.dir = d;
				}, dir);
				await page.evaluate(() => document.fonts.ready);
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, 'no sideways scroll').toBeLessThanOrEqual(inner);
				expect(await ids(page, 'mag'), 'the DOM order is the data order').toEqual(MAG);

				const b: Record<string, Box> = {};
				for (const id of MAG) b[id] = await rect(page, id);
				const grid = await rect(page, 'mag');
				const startOf = (a: Box, c: Box) => (dir === 'rtl' ? a.x > c.x : a.x < c.x);
				if (width < 640) {
					for (const id of MAG) expect(near(b[id].width, grid.width), `${id} is as wide as the grid`).toBe(true);
					expect(b.lead.height, 'a phone leaves no tall hole').toBeLessThan(b.n1.height * 1.8);
				} else if (width < 768) {
					expect(near(b.lead.width, grid.width) && near(b.wide.width, grid.width)).toBe(true);
					expect(near(b.n1.y, b.n2.y), 'n1 and n2 share a row').toBe(true);
				} else {
					const col = b.n1.width;
					const gap = Math.abs(b.n2.x - b.n1.x) - col;
					expect(near(b.lead.width, col * 2 + gap, 4), 'the lead is two columns wide').toBe(true);
					expect(b.lead.height, 'the lead spans two rows').toBeGreaterThan(b.n1.height + gap);
					expect(near(b.lead.y + b.lead.height, b.wide.y + b.wide.height, 4), 'the lead ends where its second row ends').toBe(true);
					expect(startOf(b.lead, b.n1), `the lead is at the line start (${dir})`).toBe(true);
					expect(near(b.band.width, grid.width) && b.band.y > b.n4.y, 'the band is the whole row, last').toBe(true);
				}
				if (PICS) {
					mkdirSync(PICS, { recursive: true });
					await page.screenshot({ path: `${PICS}/magazine-${dir}-${mode}-${width}.png`, fullPage: true });
				}
				await context.close();
			});

for (const width of [360, 700, 1280])
	test(`product: the buy box stays from the tablet screen, ${width} px`, async ({ browser }) => {
		const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'reduce' });
		const page = await context.newPage();
		await page.goto(`${origin}/place-product`);
		await page.evaluate(() => document.fonts.ready);
		const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
		expect(scroll).toBeLessThanOrEqual(inner);
		expect(await ids(page, 'prod'), 'the DOM order is the data order').toEqual(PROD);
		await page.evaluate(() => window.scrollTo(0, 700));
		const position = await page.evaluate(() => getComputedStyle(document.getElementById('buy')!).position);
		const after = await rect(page, 'buy');
		if (width < 640) expect(position, 'a phone keeps the buy box in its place').toBe('static');
		else {
			expect(position).toBe('sticky');
			expect(after.y, 'the buy box stays in view').toBeGreaterThanOrEqual(0);
			expect(after.y).toBeLessThan(60);
		}
		if (PICS) {
			mkdirSync(PICS, { recursive: true });
			await page.screenshot({ path: `${PICS}/product-${width}.png` });
		}
		await context.close();
	});

for (const width of [700, 1280])
	test(`a staying box in a stack is as wide as its neighbour, ${width} px`, async ({ browser }) => {
		const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'reduce' });
		const page = await context.newPage();
		await page.goto(`${origin}/place-stack`);
		await page.evaluate(() => document.fonts.ready);
		const [stay, plain] = [await rect(page, 'stay-box'), await rect(page, 'plain-box')];
		expect(await page.evaluate(() => getComputedStyle(document.getElementById('stay-box')!).position)).toBe('sticky');
		expect(near(stay.width, plain.width, 1), 'a column item keeps its width').toBe(true);
		await context.close();
	});

test('turning stay off on the desktop screen keeps a scrim box as a positioning context', async ({ browser }) => {
	for (const [width, want] of [[360, 'sticky'], [1280, 'relative']] as const) {
		const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'reduce' });
		const page = await context.newPage();
		await page.goto(`${origin}/place-stack`);
		await page.evaluate(() => document.fonts.ready);
		const [position, layer] = await page.evaluate(() => {
			const el = document.getElementById('veil')!;
			return [getComputedStyle(el).position, getComputedStyle(el, '::before').position];
		});
		expect(position, `${width} px`).toBe(want);
		expect(layer, 'the veil is a layer of the box').toBe('absolute');
		await context.close();
	}
});

test('a page that does not use the place keys writes none of their rules', async ({ page }) => {
	await page.goto(`${origin}/`);
	const css = await page.evaluate(() => [...document.querySelectorAll('style')].map((s) => s.textContent).join(''));
	expect(css).not.toContain('grid-column:span');
	expect(css).not.toContain('grid-row:span');
	expect(css).not.toContain('position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack))');
});
