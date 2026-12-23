import { expect, test, type APIRequestContext } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };

/**
 * The slider's dots on a phone, right to left (UI primitives, #670): the first
 * dot is the current one when the page opens, at 360 and at 390 px. Chrome kept
 * the LAST dot current when a slide's width was a fraction of a pixel; the
 * slide width is rounded down to a pixel, and this reads each slide's own
 * `::scroll-marker` (`--dot` is set only on the current one).
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;

const slide = (i: number) => ({
	id: `dots-s${i}`,
	type: 'box',
	variant: 'card',
	props: {},
	style: { pad: 'l' },
	children: [{ id: `dots-t${i}`, type: 'paragraph', props: { text: `برگ ${i.toLocaleString('fa-IR')}` } }]
});
const sections = [
	{
		width: 'full',
		blocks: [
			{
				id: 'dots-rail',
				type: 'rail',
				variant: 'slider',
				props: { label: 'چهار برگ', dots: true },
				children: [1, 2, 3, 4].map(slide)
			}
		]
	}
];

async function ensurePage(request: APIRequestContext) {
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	if ((await request.get(`${origin}/slider-dots`)).status() === 200) return;
	const res = await request.post(`${origin}/v1/entities/page`, {
		data: { data: { slug: 'slider-dots', title: 'برگ‌ها', published: true, doc: { sections } } }
	});
	expect(res.ok(), await res.text()).toBe(true);
}

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	await ensurePage(request);
	await request.dispose();
});

for (const width of [360, 390]) {
	test(`the first dot is current at ${width} px, right to left`, async ({ browser }) => {
		const context = await browser.newContext({ viewport: { width, height: 740 }, reducedMotion: 'reduce', locale: 'fa-IR' });
		const page = await context.newPage();
		await page.goto(`${origin}/slider-dots`);
		const read = () =>
			page.evaluate(() =>
				[...document.querySelectorAll('.l-rail[data-variant="slider"] > *')].map(
					(t) => getComputedStyle(t, '::scroll-marker').getPropertyValue('--dot').trim() !== ''
				)
			);
		// The browser settles the markers after layout: wait for one to be current, then it must be the first.
		await expect.poll(async () => (await read()).some(Boolean), { timeout: 5000 }).toBe(true);
		expect(await read()).toEqual([true, false, false, false]);
		await context.close();
	});
}
