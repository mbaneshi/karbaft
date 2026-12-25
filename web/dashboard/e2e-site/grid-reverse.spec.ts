import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * A grid's `flow` (UI primitives, #670): ONE picture block stands above the
 * words on a phone and beside them from the tablet screen; swapping that one
 * picture shows on both sizes.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;
const FIRST = '/static/drawings/room-tooth-still.svg';
const SECOND = '/static/drawings/hero-tooth-still.svg';

const doc = (src: string) => ({
	sections: [
		{
			blocks: [
				{
					id: 'flow-grid',
					type: 'grid',
					props: {},
					style: { columns: { base: '1', tablet: '2' }, gap: 'l', flow: { base: 'reverse', tablet: 'normal' } },
					children: [
						{ id: 'flow-words', type: 'paragraph', props: { text: 'نوشتهٔ سمت آغاز' } },
						{ id: 'flow-pic', type: 'image', props: { image_src: src, image_alt: 'نقاشی' } }
					]
				}
			]
		}
	]
});

let entity: { id: string; version: number };

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	const request: APIRequestContext = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	const res = await request.post(`${origin}/v1/entities/page`, {
		data: { data: { slug: 'grid-flow', title: 'ترتیب', published: true, doc: doc(FIRST) } }
	});
	expect(res.ok(), await res.text()).toBe(true);
	entity = await res.json();
	await request.dispose();
});

async function boxes(browser: import('@playwright/test').Browser, width: number) {
	const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: 'reduce', locale: 'fa-IR' });
	const page = await context.newPage();
	await page.goto(`${origin}/grid-flow`);
	const pic = await page.locator('#flow-pic img').boundingBox();
	const words = await page.locator('#flow-words').boundingBox();
	const src = await page.locator('#flow-pic img').getAttribute('src');
	await context.close();
	return { pic: pic!, words: words!, src };
}

test('one picture is above the words at 360 and beside them at 1280', async ({ browser }) => {
	const phone = await boxes(browser, 360);
	expect(phone.pic.y + phone.pic.height).toBeLessThanOrEqual(phone.words.y + 1);
	const wide = await boxes(browser, 1280);
	// Beside: they share a row, and in right to left the first block (the words) is at the start (right).
	expect(Math.abs(wide.pic.y - wide.words.y)).toBeLessThan(wide.pic.height);
	expect(wide.words.x).toBeGreaterThan(wide.pic.x);
});

test('a swapped picture shows at both sizes', async ({ browser, playwright }) => {
	const request = await playwright.request.newContext();
	await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	const res = await request.put(`${origin}/v1/entities/page/${entity.id}`, {
		data: { data: { slug: 'grid-flow', title: 'ترتیب', published: true, doc: doc(SECOND) }, version: entity.version }
	});
	expect(res.ok(), await res.text()).toBe(true);
	await request.dispose();
	for (const width of [360, 1280]) {
		const b = await boxes(browser, width);
		expect(b.src).toContain('hero-tooth-still');
	}
});
