import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { makeStoredPage } from './db.mjs';
import brands from './brands.json' with { type: 'json' };

/**
 * FD-27 conformance for the badge (#670 package 2, ADR 0670). A page
 * `badges` holds each variant in each fill on no surface, a band surface, a
 * tone and a blend; number badges of one, two and three Persian digits at
 * several sizes; a badge alone in a centred box, first in a card, in a grid
 * and in a row.
 *
 * Under the three brands × light/dark × 360/1280 px: right to left, no
 * sideways scroll, axe clean, nothing from another host, the same
 * accessibility tree for every brand, every full or outline number badge a circle with its
 * digits inside it, a half badge's label inside its filled half, and no
 * badge stretched by what holds it. Baselines on the brand `karbaft`.
 */

type Site = { port: number };
const SITES = brands as unknown as Record<string, Site>;
const BRANDS = ['karbaft', 'law', 'light-accent'] as const;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;

const FILLS = ['full', 'half', 'outline'] as const;
const VARIANTS = ['default', 'number', 'sticker'] as const;
const GROUNDS = [undefined, 'muted', 'tone-1', 'blend-1'] as const;
const DIGITS = ['۱', '۱۰', '۱۰۰'];
const SIZES = [undefined, 'sm', 'xl', 'display'] as const;

const badge = (id: string, text: string, variant: string, fill: string, style: Record<string, unknown> = {}) => ({
	id,
	type: 'badge',
	variant,
	props: { text, fill },
	style
});
const row = (id: string, children: unknown[]) => ({ id, type: 'stack', props: {}, style: { direction: 'row', gap: 'm' }, children });
const label = (variant: string) => (variant === 'number' ? '۱' : variant === 'sticker' ? 'رایگان' : 'اکنون');

const sections = [
	{ blocks: [{ id: 'title', type: 'heading', props: { text: 'نشان‌ها', level: 1 } }] },
	...GROUNDS.map((ground) => ({
		blocks: VARIANTS.map((variant) =>
			row(
				`row-${ground ?? 'none'}-${variant}`,
				FILLS.map((fill) => badge(`${variant}-${fill}-${ground ?? 'none'}`, label(variant), variant, fill, ground ? { surface: ground } : {}))
			)
		)
	})),
	{ blocks: SIZES.map((size) => row(`row-n-${size ?? 'none'}`, DIGITS.map((d, i) => badge(`n${i + 1}-${size ?? 'none'}`, d, 'number', 'full', size ? { size } : {})))) },
	{ blocks: [badge('half-xl', 'در حال ساخت', 'default', 'half', { size: 'xl' })] },
	{ blocks: [{ id: 'centred', type: 'box', props: {}, style: { align: 'center', pad: 'l' }, children: [badge('alone', '۱۰', 'number', 'full', { size: 'display' })] }] },
	{
		blocks: [
			{
				id: 'cards',
				type: 'grid',
				props: {},
				style: { columns: { base: '1', tablet: '3' }, gap: 'l' },
				children: [1, 2, 3].map((n) => ({
					id: `card-${n}`,
					type: 'box',
					variant: 'card',
					props: {},
					style: { pad: 'l' },
					children: [
						badge(`card-n${n}`, DIGITS[n - 1], 'number', 'full', { surface: 'tone-1', size: 'lg' }),
						{ id: `card-h${n}`, type: 'heading', props: { text: 'یک گام', level: 2 } }
					]
				}))
			},
			{ id: 'cells', type: 'grid', props: {}, style: { columns: '2' }, children: [badge('cell-n', '۲', 'number', 'full'), badge('cell-p', 'نو', 'default', 'full')] }
		]
	},
	{ blocks: [badge('first', 'یکم', 'default', 'full'), badge('second', 'دوم', 'default', 'outline')] }
];

async function ensurePage(request: APIRequestContext, id: string) {
	const site = origin(id);
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await makeStoredPage(request, id, site, 'badges', 'نشان‌ها', sections);
}

/** Every badge's box, and whether its label stays inside it. */
const badges = (page: Page) =>
	page.evaluate(() =>
		[...document.querySelectorAll<HTMLElement>('.l-badge')].map((el) => {
			const r = el.getBoundingClientRect();
			const span = el.querySelector('span')!;
			const text = document.createRange();
			text.selectNodeContents(span);
			const t = text.getBoundingClientRect();
			const s = span.getBoundingClientRect();
			const parent = el.parentElement!.getBoundingClientRect();
			return {
				id: el.id,
				number: el.classList.contains('l-badge-number'),
				digits: span.textContent!.trim().length,
				oneLine: t.height < parseFloat(getComputedStyle(span).fontSize) * 2,
				half: el.dataset.fill === 'half',
				left: r.left,
				right: r.right,
				top: r.top,
				bottom: r.bottom,
				width: r.width,
				height: r.height,
				inside: t.left >= r.left - 0.5 && t.right <= r.right + 0.5 && t.top >= r.top - 0.5 && t.bottom <= r.bottom + 0.5,
				inHalf: t.left >= s.left - 0.5 && t.right <= s.right + 0.5,
				halfWidth: s.width,
				// The filled half reaches the outline above, below and at the start side.
				halfFills: Math.abs(s.top - r.top - 2) <= 0.5 && Math.abs(r.bottom - s.bottom - 2) <= 0.5 && Math.abs(r.right - s.right - 2) <= 0.5,
				parentMiddle: (parent.left + parent.right) / 2,
				parentWidth: parent.width
			};
		})
	);

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of BRANDS) {
		const request = await playwright.request.newContext();
		await ensurePage(request, id);
		await request.dispose();
	}
});

for (const mode of ['light', 'dark'] as const)
	for (const width of [360, 1280])
		test(`badges in RTL: ${mode}, ${width} px`, async ({ browser }) => {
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
				await page.route(
					(url) => url.origin !== origin(id),
					(route) => {
						external.push(route.request().url());
						return route.abort();
					}
				);
				expect((await page.goto(`${origin(id)}/badges`))?.status(), `${id}: status`).toBe(200);
				await page.evaluate(() => document.fonts.ready);
				expect(await page.evaluate(() => document.documentElement.dir), `${id}: direction`).toBe('rtl');
				const [scroll, inner] = await page.evaluate(() => [document.documentElement.scrollWidth, window.innerWidth] as const);
				expect(scroll, `${id}: no sideways scroll`).toBeLessThanOrEqual(inner);

				const all = await badges(page);
				const by = Object.fromEntries(all.map((b) => [b.id, b]));
				for (const b of all) {
					expect(b.inside, `${id}: ${b.id}: the label is not clipped`).toBe(true);
					// One and two digits stand in a circle; a third makes it a pill of the same height.
					if (b.number && !b.half && b.digits < 3) expect(Math.abs(b.width - b.height), `${id}: ${b.id} is a circle (${b.width} × ${b.height})`).toBeLessThanOrEqual(0.5);
					if (b.number && !b.half && b.digits >= 3) expect(b.width, `${id}: ${b.id} is a pill (${b.width} × ${b.height})`).toBeGreaterThan(b.height + 1);
					if (b.half) {
						expect(b.inHalf, `${id}: ${b.id}: the label is in the filled half`).toBe(true);
						expect(b.halfFills, `${id}: ${b.id}: the half is filled to the outline`).toBe(true);
						// The label stands on one line; its half is one half where there is room, and
						// where there is not, the badge fills its line and the pale half keeps a width.
						expect(b.oneLine, `${id}: ${b.id}: the label is on one line`).toBe(true);
						if (b.width < b.parentWidth - 1) expect(b.halfWidth, `${id}: ${b.id}: one half`).toBeLessThan(b.width / 2 + 1);
						expect(b.width - b.halfWidth, `${id}: ${b.id}: the pale half is there`).toBeGreaterThanOrEqual(16);
					}
				}
				// Alone in a centred box it is centred; a grid cell and a card do not stretch it.
				expect(Math.abs((by.alone.left + by.alone.right) / 2 - by.alone.parentMiddle), `${id}: centred in its box`).toBeLessThanOrEqual(1);
				for (const at of ['cell-p', 'card-n1', 'first']) expect(by[at].width, `${id}: ${at} is not stretched`).toBeLessThan(by[at].parentWidth / 2);
				// Two badges directly in a section stand one under the other.
				expect(by.second.top, `${id}: a badge is a block of its own`).toBeGreaterThanOrEqual(by.first.bottom);

				if (id === 'karbaft') await expect(page).toHaveScreenshot(`badge-${mode}-${width}.png`, { fullPage: true });
				const axe = await new AxeBuilder({ page }).analyze();
				expect(
					axe.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`),
					`${id}: axe`
				).toEqual([]);
				trees[id] = await page.locator('main').ariaSnapshot();
				expect(external, `${id}: requests left the site`).toEqual([]);
				await context.close();
			}
			for (const id of BRANDS.slice(1)) expect(trees[id], `${id}: the same accessibility tree as ${BRANDS[0]}`).toBe(trees[BRANDS[0]]);
		});
