import { expect, test, type Page } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { makeStoredPage } from './db.mjs';

/**
 * `scroll: drift`: a drifting block never leaves the free space around it. It
 * stands between two cards and between two pictures, in a stack at gap `0` and
 * at gap `l`, and its box is followed through the whole scroll: at no position
 * does it reach into a neighbour, at a phone's width or a desktop's.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = `http://127.0.0.1:${SITES['karbaft'].port}`;
const GAPS = ['0', 'l'] as const;
const NEIGHBOURS = ['cards', 'pictures'] as const;

const text = (id: string) => ({ id, type: 'text', props: { markdown: 'بندی که آهسته‌تر از صفحه می‌رود.' } });
const card = (id: string) => ({ id, type: 'box', props: {}, style: { surface: 'muted', pad: 'm' }, children: [text(`${id}-t`)] });
const picture = (id: string) => ({ id, type: 'image', props: { image_src: '/static/drawings/room-tooth-still.svg', image_alt: 'نقاشی' } });
const filler = (id: string) => ({ blocks: [{ id, type: 'text', props: { markdown: 'متن معمولی صفحه برای پیمایش. '.repeat(60) } }] });

const sections = [
	filler('f-start'),
	...NEIGHBOURS.flatMap((kind) =>
		GAPS.map((gap) => {
			const id = `${kind}-${gap}`;
			const side = kind === 'cards' ? card : picture;
			return {
				blocks: [
					{
						id,
						type: 'stack',
						props: {},
						style: { gap },
						children: [side(`${id}-a`), { ...text(`${id}-drift`), style: { scroll: 'drift' } }, side(`${id}-b`)]
					}
				]
			};
		})
	),
	filler('f-end')
];

test.beforeAll(async ({ playwright }) => {
	const request = await playwright.request.newContext();
	const login = await request.post(`${origin}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await makeStoredPage(request, 'karbaft', origin, 'drift', 'حرکت با پیمایش', sections);
	await request.dispose();
});

/** For each stack: the least space above and below the drifting block, and how far it moved. */
const follow = (page: Page, ids: string[]) =>
	page.evaluate(async (ids) => {
		const frame = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
		const el = (id: string) => document.querySelector(`[id="${id}"]`)!;
		const out: Record<string, { above: number; below: number; moved: number }> = {};
		for (const id of ids) {
			const top = el(id).getBoundingClientRect().top + scrollY;
			const end = top + el(id).getBoundingClientRect().height;
			const seen = { above: Infinity, below: Infinity, moved: 0 };
			for (let y = Math.max(0, top - innerHeight); y <= end; y += 8) {
				scrollTo({ top: y, behavior: 'instant' });
				await frame();
				const box = (part: string) => el(`${id}-${part}`).getBoundingClientRect();
				seen.above = Math.min(seen.above, box('drift').top - box('a').bottom);
				seen.below = Math.min(seen.below, box('b').top - box('drift').bottom);
				const shift = parseFloat(getComputedStyle(el(`${id}-drift`)).translate.split(' ')[1] ?? '0');
				seen.moved = Math.max(seen.moved, Math.abs(shift));
			}
			out[id] = seen;
		}
		return out;
	}, ids);

for (const width of [360, 1280]) {
	test(`a drifting block keeps clear of cards and pictures at ${width}`, async ({ page }) => {
		await page.setViewportSize({ width, height: 800 });
		await page.goto(`${origin}/drift`);
		const seen = await follow(page, NEIGHBOURS.flatMap((kind) => GAPS.map((gap) => `${kind}-${gap}`)));
		for (const [id, s] of Object.entries(seen)) {
			// Half a pixel for the browser's own rounding.
			expect(s.above, `${id} above`).toBeGreaterThanOrEqual(-0.5);
			expect(s.below, `${id} below`).toBeGreaterThanOrEqual(-0.5);
			// Where there is room it does move; at gap 0 there is none.
			if (id.endsWith('-0')) expect(s.moved, id).toBe(0);
			else expect(s.moved, id).toBeGreaterThan(0);
		}
		expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
	});
}
