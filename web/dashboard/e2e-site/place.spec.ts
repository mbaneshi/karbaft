import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { mkdirSync } from 'node:fs';
import brands from './brands.json' with { type: 'json' };

/**
 * A grid child's `span` (UI primitives, #670): a magazine front page with unequal
 * cards made from page data alone. One lead card takes two columns and two
 * rows from the desktop screen, a wide card two columns, a closing band the
 * whole row; on a phone every card is one cell under the other.
 *
 * Checked at 360, 700 (the tablet screen), 768 and 1280 px, right to left and
 * left to right (the same page with `dir` turned on the document: every rule
 * is logical, so it mirrors), light and dark: no sideways scroll, the card
 * shapes, and the order in the page is the order in the data. Set SPAN_PICS to
 * a folder to also save a picture of each.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;
const PICS = process.env.SPAN_PICS;

const card = (id: string, title: string, span: unknown, surface: string) => ({
	id,
	type: 'box',
	props: {},
	style: { surface, pad: 'm', radius: 'card', ...(span === undefined ? {} : { span }) },
	children: [
		{ id: `${id}-h`, type: 'heading', props: { text: title, level: 2 } },
		{ id: `${id}-p`, type: 'paragraph', props: { text: 'یک خط کوتاه زیر عنوان برای دیدن اندازهٔ کارت' } }
	]
});

const ORDER = ['lead', 'n1', 'n2', 'wide', 'n3', 'n4', 'n5', 'n6', 'band'];
const doc = {
	sections: [
		{
			blocks: [
				{
					id: 'mag',
					type: 'grid',
					props: {},
					style: { columns: { base: '1', tablet: '2', desktop: '4' }, gap: 'm' },
					children: [
						card('lead', 'خبر اصلی', { base: '1', tablet: '2', desktop: '2x2' }, 'brand'),
						card('n1', 'خبر یک', undefined, 'muted'),
						card('n2', 'خبر دو', undefined, 'muted'),
						card('wide', 'گزارش ویژه', { base: '1', tablet: '2', desktop: '2' }, 'muted'),
						card('n3', 'خبر سه', undefined, 'muted'),
						card('n4', 'خبر چهار', undefined, 'muted'),
						card('n5', 'خبر پنج', undefined, 'muted'),
						card('n6', 'خبر شش', undefined, 'muted'),
						card('band', 'نوار پایانی', 'full', 'inverse')
					]
				}
			]
		}
	]
};

test.beforeAll(async ({ playwright }) => {
	const request: APIRequestContext = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	const res = await request.post(`${origin}/v1/entities/page`, {
		data: { data: { slug: 'grid-span', title: 'مجله', published: true, doc } }
	});
	expect(res.ok(), await res.text()).toBe(true);
	await request.dispose();
});

type Box = { x: number; y: number; width: number; height: number };
async function boxes(page: Page): Promise<Record<string, Box>> {
	const out: Record<string, Box> = {};
	for (const id of ORDER) out[id] = (await page.locator(`#${id}`).boundingBox())!;
	return out;
}
const near = (a: number, b: number, tol = 3) => Math.abs(a - b) <= tol;

for (const mode of ['light', 'dark'] as const)
	for (const dir of ['rtl', 'ltr'] as const)
		for (const width of [360, 700, 768, 1280])
			test(`unequal cards are right: ${dir}, ${mode}, ${width} px`, async ({ browser }) => {
				const context = await browser.newContext({
					viewport: { width, height: 900 },
					colorScheme: mode,
					reducedMotion: 'reduce',
					locale: 'fa-IR',
					timezoneId: 'Asia/Tehran'
				});
				const page = await context.newPage();
				await page.goto(`${origin}/grid-span`);
				await page.evaluate((d) => {
					document.documentElement.dir = d;
					if (d === 'ltr') document.documentElement.lang = 'en';
				}, dir);
				await page.evaluate(() => document.fonts.ready);
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth]);
				expect(scroll, 'no sideways scroll').toBeLessThanOrEqual(inner);

				// The order in the page is the order in the data: the reading and the keyboard order.
				const ids = await page.locator('#mag > *').evaluateAll((els) => els.map((e) => e.id));
				expect(ids).toEqual(ORDER);

				const b = await boxes(page);
				const grid = (await page.locator('#mag').boundingBox())!;
				const gap = b.n2.x === b.n1.x ? b.n2.y - (b.n1.y + b.n1.height) : Math.abs(b.n2.x - (b.n1.x + b.n1.width)) > 0 ? Math.abs(b.n2.x - b.n1.x) - b.n1.width : 0;
				const startOf = (a: Box, c: Box) => (dir === 'rtl' ? a.x > c.x : a.x < c.x); // a begins before c along the line

				if (width < 640) {
					// A phone: one column, every card one cell, in the data order, and the lead leaves no tall hole.
					for (const id of ORDER) {
						expect(near(b[id].width, grid.width), `${id} is as wide as the grid`).toBe(true);
						expect(near(b[id].x, grid.x), `${id} starts the column`).toBe(true);
					}
					for (let i = 1; i < ORDER.length; i++) expect(b[ORDER[i]].y, `${ORDER[i]} is under ${ORDER[i - 1]}`).toBeGreaterThan(b[ORDER[i - 1]].y);
					expect(near(b.n1.y - (b.lead.y + b.lead.height), gap, 3), 'the lead leaves no hole').toBe(true);
					expect(b.lead.height, 'the lead is one row, not two').toBeLessThan(b.n1.height * 1.8);
				} else if (width < 768) {
					// The tablet screen: two columns. The lead and the wide card take the row, the others share one.
					expect(near(b.lead.width, grid.width) && near(b.wide.width, grid.width) && near(b.band.width, grid.width)).toBe(true);
					expect(near(b.n1.y, b.n2.y), 'n1 and n2 share a row').toBe(true);
					expect(near(b.n1.width * 2 + gap, grid.width, 4), 'two equal columns').toBe(true);
					expect(startOf(b.n1, b.n2), 'n1 comes first along the line').toBe(true);
				} else {
					// The desktop screen: four columns. The lead is two wide and two tall, at the start.
					const col = b.n1.width;
					expect(near(b.n1.width, b.n2.width), 'equal columns').toBe(true);
					expect(near(b.lead.width, col * 2 + gap, 4), 'the lead is two columns wide').toBe(true);
					expect(near(b.wide.width, col * 2 + gap, 4), 'the wide card is two columns wide').toBe(true);
					expect(near(b.lead.y, b.n1.y), 'the lead and n1 share the top').toBe(true);
					expect(b.lead.y + b.lead.height, 'the lead is two rows tall').toBeGreaterThanOrEqual(b.wide.y + b.wide.height - 2);
					expect(near(b.band.width, grid.width), 'the band is the whole row').toBe(true);
					expect(b.band.y, 'the band comes last').toBeGreaterThan(b.n6.y + b.n6.height - 2);
					// The start of the line is the lead's: right in right to left, left in left to right.
					expect(startOf(b.lead, b.n1), `the lead is at the start (${dir})`).toBe(true);
				}
				if (PICS) {
					mkdirSync(PICS, { recursive: true });
					await page.screenshot({ path: `${PICS}/span-${dir}-${mode}-${width}.png`, fullPage: true });
				}
				await context.close();
			});

test('a page that does not use span writes no span rule', async ({ page }) => {
	await page.goto(`${origin}/`);
	const css = await page.evaluate(() => [...document.querySelectorAll('style')].map((s) => s.textContent).join(''));
	expect(css).not.toContain('grid-column:span');
	expect(css).not.toContain('grid-row:span');
});
