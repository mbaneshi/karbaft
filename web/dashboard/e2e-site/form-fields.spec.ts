import AxeBuilder from '@axe-core/playwright';
import { expect, test, type APIRequestContext, type Locator } from '@playwright/test';
import brands from './brands.json' with { type: 'json' };
import { makeStoredPage } from './db.mjs';

/**
 * A form that lists its own fields (#670). Page `form-fields` holds the bar
 * (name, phone and button in one row) and the stack, each at full width and
 * in half a grid. Under two brands × 360/1280 px: the bar is one row where it
 * fits and a column at 360, the consent line stands under it, no sideways
 * scroll, axe clean, and a refused submit moves the focus to its field.
 */
const SITES = brands as unknown as Record<string, { port: number }>;
const origin = (id: string) => `http://127.0.0.1:${SITES[id].port}`;
const share = (field: string) => ({ field, width: 'share' });
const form = (id: string, fields: unknown[]) => ({ id, type: 'form', variant: 'compact', props: { target: 'lead', submit_label: 'درخواست', fields } });
const BAR = [share('name'), share('phone'), share('submit')];
const STACK = [{ field: 'name' }, { field: 'phone' }];
const half = (id: string, child: unknown) => ({
	id,
	type: 'grid',
	props: {},
	style: { columns: { base: '1', desktop: '2' } },
	children: [{ id: `${id}-h`, type: 'heading', props: { text: 'درخواست', level: 2 } }, child]
});
const sections = [
	{ blocks: [{ id: 'title', type: 'heading', props: { text: 'خانه‌های فرم', level: 1 } }] },
	{ blocks: [form('bar', BAR)] },
	{ blocks: [form('stack', STACK)] },
	{ blocks: [half('g-bar', form('bar-half', BAR))] },
	{ blocks: [half('g-stack', form('stack-half', STACK))] }
];

// A form with a list in what gives a child its content's width: a row, and a
// centred box. A form that measured itself as a size container had no width
// there (42 px); `plain` is a form without a list, for comparison.
const row = (id: string, child: unknown) => ({ id, type: 'stack', props: {}, style: { direction: 'row', gap: 'm' }, children: [child, { id: `${id}-t`, type: 'paragraph', props: { text: 'یک متن کوتاه کنار فرم' } }] });
const centred = (id: string, child: unknown) => ({ id, type: 'box', props: {}, style: { align: 'center', pad: 'l' }, children: [child] });
const plain = (id: string) => ({ id, type: 'form', variant: 'compact', props: { target: 'lead' } });
const held = [
	{ blocks: [{ id: 'held-title', type: 'heading', props: { text: 'فرم در چیدمان', level: 1 } }] },
	...[row, centred].flatMap((hold, n) => [
		{ blocks: [hold(`h${n}-bar`, form(`held${n}-bar`, BAR))] },
		{ blocks: [hold(`h${n}-stack`, form(`held${n}-stack`, STACK))] },
		{ blocks: [hold(`h${n}-plain`, plain(`held${n}-plain`))] }
	])
];

// An optional question whose label takes two lines on a phone, in a stacked
// list and in a bar.
const LONG = ['نام شرکت یا کسب‌وکار شما چیست', 'از کجا با ما آشنا شده‌اید دوست عزیز'];
const asked = (id: string, fields: unknown[], label: string) => ({ ...form(id, fields), props: { ...(form(id, fields) as any).props, questions: [{ label, kind: 'text', required: false }] } });
const long = [
	{ blocks: [{ id: 'long-title', type: 'heading', props: { text: 'برچسب بلند', level: 1 } }] },
	...LONG.flatMap((label, n) => [{ blocks: [asked(`long${n}-stack`, STACK, label)] }, { blocks: [asked(`long${n}-bar`, BAR, label)] }])
];

// The list is only read in this release (docs/architecture/STORED_SHAPES.md):
// no door writes it, so the page's sections are put into its row.
async function ensurePage(request: APIRequestContext, brand: string, site: string) {
	const login = await request.post(`${site}/v1/auth/login`, { data: { username: 'admin', password: 'e2e-password-123' } });
	expect(login.status()).toBe(204);
	await makeStoredPage(request, brand, site, 'form-fields', 'خانه‌های فرم', sections);
	await makeStoredPage(request, brand, site, 'form-held', 'فرم در چیدمان', held);
	await makeStoredPage(request, brand, site, 'form-long', 'برچسب بلند', long);
}

const boxes = async (f: Locator) => {
	const of = async (s: string) => (await f.locator(s).boundingBox())!;
	return { name: await of('[name=name]'), phone: await of('[name=phone]'), button: await of('button'), tick: await of('[name=consent]') };
};
const bottom = (b: { y: number; height: number }) => b.y + b.height;

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ playwright }) => {
	for (const id of ['karbaft', 'law']) {
		const request = await playwright.request.newContext();
		await ensurePage(request, id, origin(id));
		await request.dispose();
	}
});

for (const brand of ['karbaft', 'law'])
	for (const width of [360, 1280])
		test(`form fields on ${brand}, ${width} px`, async ({ page }) => {
			await page.setViewportSize({ width, height: 900 });
			await page.goto(`${origin(brand)}/form-fields`);
			const at = (id: string) => boxes(page.locator(`[id="${id}"] form`));

			const bar = await at('bar');
			if (width === 1280) {
				expect(Math.abs(bar.name.y - bar.phone.y), 'one row').toBeLessThan(1);
				expect(bar.phone.x + bar.phone.width, 'the phone follows the name').toBeLessThan(bar.name.x);
				expect(bar.button.x + bar.button.width, 'the button follows the phone').toBeLessThan(bar.phone.x);
				expect(Math.abs(bottom(bar.button) - bottom(bar.name)), 'the button ends with the inputs').toBeLessThan(2);
				expect(Math.abs(bar.button.height - bar.name.height), 'the button is as tall as a field').toBeLessThan(1);
			} else {
				expect(bar.phone.y, 'a column on a phone').toBeGreaterThan(bottom(bar.name));
				expect(bar.button.y).toBeGreaterThan(bottom(bar.phone));
				expect(bar.button.y - bottom(bar.phone), 'no hole above the button').toBeLessThan(40);
			}
			for (const b of [bar, await at('bar-half')]) expect(b.tick.y, 'consent under the bar').toBeGreaterThan(bottom(b.button));
			for (const b of [await at('stack'), await at('stack-half')]) {
				expect(b.phone.y).toBeGreaterThan(bottom(b.name));
				expect(b.tick.y).toBeGreaterThan(bottom(b.phone));
				expect(b.button.y).toBeGreaterThan(bottom(b.tick));
				expect(Math.abs(b.name.width - b.phone.width)).toBeLessThan(1);
			}
			expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 'no sideways scroll').toBeLessThanOrEqual(0);
			expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id)).toEqual([]);

			// A sample site puts its line above each button (`sample_site::closed_forms`).
			await page.evaluate(() => {
				for (const b of document.querySelectorAll('form.lead button'))
					b.insertAdjacentHTML('beforebegin', '<p class="note muted sample-closed" style="grid-column:1/-1;margin:0">این سایت نمونه است؛ فرم‌ها بسته‌اند و چیزی ثبت نمی‌شود.</p>');
			});
			expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 'the line fits').toBeLessThanOrEqual(0);
			const said = page.locator('[id="bar"] .sample-closed');
			const line = (await said.boundingBox())!;
			expect(bottom(line), 'the line is above the button').toBeLessThan((await at('bar')).button.y);
			await page.reload();

			// Refused by the server, not stopped by the browser: nothing is filed.
			if (brand !== 'karbaft' || width !== 1280) return;
			const f = page.locator('[id="bar"] form');
			await f.evaluate((el: HTMLFormElement) => (el.noValidate = true));
			await f.locator('[name=name]').fill('مریم');
			await f.locator('[name=phone]').fill('12');
			await f.locator('[name=consent]').check();
			await f.locator('button').click();
			await expect(page.locator('[id="bar"] [name=phone]')).toBeFocused();
			await expect(page.locator('[id="bar"] [name=name]')).toHaveValue('مریم');
			// The error line under the phone does not pull the button down: it stays beside the fields.
			await expect(page.locator('[id="bar"] .field-error')).toBeVisible();
			const refused = await at('bar');
			expect(Math.abs(refused.button.y - refused.phone.y), 'the button stays beside the fields').toBeLessThan(2);
			expect(Math.abs(refused.button.height - refused.phone.height), 'as tall as a field').toBeLessThan(1);
		});

for (const width of [360, 1280])
	test(`a form with a list keeps its width in a row and in a centred box, ${width} px`, async ({ page }) => {
		await page.setViewportSize({ width, height: 900 });
		await page.goto(`${origin('karbaft')}/form-held`);
		const of = async (id: string) => {
			const f = page.locator(`[id="${id}"] form`);
			return { form: (await f.boundingBox())!.width, name: (await f.locator('[name=name]').boundingBox())!.width };
		};
		for (const n of [0, 1]) {
			const without = await of(`held${n}-plain`);
			for (const kind of ['bar', 'stack']) {
				const w = await of(`held${n}-${kind}`);
				// As wide as a form without a list in the same place, or wider; never a sliver.
				expect(w.form, `held${n}-${kind}: the form's width`).toBeGreaterThanOrEqual(without.form - 1);
				expect(w.name, `held${n}-${kind}: the name's width`).toBeGreaterThan(160);
			}
		}
		expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 'no sideways scroll').toBeLessThanOrEqual(0);
	});

// The dark theme, and a required field left empty. The browser's own check is
// switched off, so the server's line is what shows: there is no other mark
// for a required field on the page.
for (const width of [360, 1280])
	test(`a refused form in the dark theme, and an empty required field, ${width} px`, async ({ browser }) => {
		const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: 'dark', locale: 'fa-IR' });
		const page = await context.newPage();
		await page.goto(`${origin('karbaft')}/form-fields`);
		expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id), 'dark').toEqual([]);
		for (const id of ['bar', 'stack']) {
			const f = page.locator(`[id="${id}"] form`);
			await f.evaluate((el: HTMLFormElement) => (el.noValidate = true));
			await f.locator('[name=phone]').fill('09123456789');
			await f.locator('[name=consent]').check();
			await f.locator('button').click();
			// The name is required: its line stands under it, it has the focus, the phone is kept.
			const name = page.locator(`[id="${id}"] [name=name]`);
			await expect(name).toBeFocused();
			await expect(name).toHaveAttribute('aria-invalid', 'true');
			await expect(page.locator(`[id="${id}"] .field-error`)).toHaveCount(1);
			await expect(page.locator(`[id="${id}"] [name=phone]`)).toHaveValue('09123456789');
			expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id), `${id}: dark, refused`).toEqual([]);
			expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 'no sideways scroll').toBeLessThanOrEqual(0);
		}
		await context.close();
	});

test('the word for optional never stands alone under a long label, 360 px', async ({ page }) => {
	await page.setViewportSize({ width: 360, height: 900 });
	await page.goto(`${origin('karbaft')}/form-long`);
	const found = await page.evaluate(() =>
		[...document.querySelectorAll('form.lead label')]
			.filter((l) => l.textContent!.includes('(اختیاری)'))
			.map((l) => {
				const node = l.firstChild as Text;
				const at = node.data.indexOf('(اختیاری)');
				const tops = (from: number, to: number) => {
					const r = document.createRange();
					r.setStart(node, from);
					r.setEnd(node, to);
					return [...r.getClientRects()].map((x) => Math.round(x.top));
				};
				const last = node.data.slice(0, at).trimEnd().lastIndexOf(' ') + 1;
				return { lines: new Set(tops(0, node.data.length)).size, word: tops(at, node.data.length)[0], last: tops(last, at - 1).pop() };
			})
	);
	expect(found.length).toBe(4);
	for (const f of found) {
		// The label does take two lines here, and the word is on the line of the label's last word.
		expect(f.lines, 'a label of two lines').toBe(2);
		expect(f.word, 'the word beside the last word').toBe(f.last);
	}
	expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 'no sideways scroll').toBeLessThanOrEqual(0);
});

