import AxeBuilder from '@axe-core/playwright';
import type { Locator, Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import READS from './sales-reads.json' with { type: 'json' };

/**
 * The sales desk, a deal's "why, and what next", its payment fields and the numbers board (#377):
 * screenshots at 360/1280 × light/dark, axe, and at 360 the stage under the
 * business name with no cell clipped. The API is mocked here; every name,
 * number and amount is made up.
 */
const stages = ['discovered', 'qualified', 'demo_prepared', 'ready_for_contact', 'contacted', 'responded', 'meeting', 'demo', 'proposal', 'negotiation', 'won', 'payment_received', 'onboarding', 'delivered', 'active', 'lost'];
const labels = ['شناسایی‌شده', 'واجد شرایط', 'دمو آماده', 'آماده تماس', 'تماس گرفته شد', 'پاسخ دریافت شد', 'جلسه هماهنگ شد', 'نمایش محصول', 'پیشنهاد ارسال شد', 'در حال مذاکره', 'قرارداد بستیم', 'پرداخت دریافت شد', 'راه‌اندازی شد', 'تحویل شد', 'فعال', 'از دست رفته'];
const sources = ['unknown', 'own_network', 'referral', 'discovery', 'inbound_form', 'partner', 'other'];
const sourceLabels = ['نامشخص', 'شبکهٔ خودمان', 'معرفی', 'کشف (جست‌وجوی خودمان)', 'فرم ورودی', 'شریک', 'دیگر'];

const entity = (type: string, label: string, properties: object) => ({ type, label, label_plural: label, schema: { type: 'object', properties } });
const MODULES = [
	{
		id: 'crm',
		name: 'crm',
		enabled: true,
		entities: [
			entity('crm_opportunity', 'فرصت فروش', {
				stage: { enum: stages, 'x-labels': labels },
				owner: { type: 'string' },
				next_action: { type: 'string' },
				acquisition_source: { enum: sources, 'x-labels': sourceLabels },
				next_step: { enum: ['none', 'complete_number', 'look_at_site', 'prepare_sample', 'not_suitable'], 'x-labels': ['انتخاب نشده', 'کامل‌کردن شماره', 'دیدن سایت', 'ساختن سایت نمونه', 'مناسب نیست'] }
			}),
			entity('crm_business', 'کسب‌وکار', { source: { enum: ['osm', 'manual'], 'x-labels': ['نقشهٔ باز (OSM)', 'دستی'] } }),
			entity('crm_activity', 'فعالیت', { kind: { enum: ['call', 'message', 'demo'], 'x-labels': ['تماس تلفنی', 'پیام', 'نمایش محصول'] } })
		]
	}
];

const plan = ['discovered', 'qualified', 'demo_prepared', 'contacted', 'responded', 'meeting', 'proposal', 'negotiation', 'payment_received', 'onboarding', 'lost'];
const row = (id: string, data: object) => ({ id, version: 1, data });
const BUSINESSES = plan.map((_, i) => row(`b${i}`, { name: `کلینیک نمونهٔ ${(i + 1).toLocaleString('fa-IR')}`, category: 'دندانپزشکی', city: 'شیراز', phone: `0713000${1000 + i}`, ...(i ? {} : { source: 'osm', collected_at: '2026-12-07T06:00:00.000Z', usage_restrictions: '© OpenStreetMap contributors, ODbL', website: 'https://clinic.example' }) }));
const DEALS = plan.map((stage, i) =>
	row(`o${i}`, {
		business: `b${i}`,
		title: 'سایت و نوبت‌دهی',
		stage,
		owner: i === 5 ? '' : 'admin',
		next_action: i === 6 ? '' : 'تماس برای قرار بعدی',
		next_follow_up: i < 8 ? `2026-12-${String(6 + i).padStart(2, '0')}T05:30:00.000Z` : null,
		estimated_value_rial: 60_000_000 + 10_000_000 * i,
		lost_reason: stage === 'lost' ? 'هزینه' : '',
		...(i ? {} : { next_step: 'look_at_site', observed_problems: 'سایت دارد، ولی صفحهٔ اول آن برای نمایش روی گوشی تنظیم نشده است (۱۶ آذر ۱۴۰۵)' })
	})
);
const ACTIVITIES = plan.slice(0, 6).map((_, i) => row(`a${i}`, { opportunity: `o${i}`, kind: ['call', 'message', 'demo'][i % 3], occurred_at: `2026-12-0${1 + i}T09:00:00.000Z` }));
const ENTITIES: Record<string, unknown[]> = { crm_opportunity: DEALS, crm_business: BUSINESSES, crm_activity: ACTIVITIES, crm_contact: [] };

const step = (opportunity: string, from: string, to: string) => ({ opportunity, from, to, at: '2026-12-07T08:00:00.000Z', actor: 'u1', actor_kind: 'human' });
const COMMANDS: Record<string, unknown> = {
	'crm.first_contact.prepare': {
		text: 'سلام، وقتتان به خیر.\nاز کاربافت مزاحم می‌شوم.\nنگاهی به حضور «کلینیک نمونهٔ ۱» در وب انداختم؛ صفحهٔ اول سایت شما برای نمایش روی گوشی تنظیم نشده است.\nاگر وقت داشته باشید چند دقیقه صحبت کنیم. اگر مایل نیستید، بفرمایید تا دیگر مزاحم نشوم.'
	},
	'crm.contact.closed': { businesses: [] },
	'crm.payments': {
		payments: [{ id: 1, opportunity: 'o8', business: 'b8', amount_rial: 250_000_000, paid_on: '2026-12-07', reference: 'TEST-1001', verified_by: 'admin', verified_at: '2026-12-07T09:00:00.000Z' }]
	},
	'crm.stage_history': {
		since: '2026-12-07T07:00:00.000Z',
		changes: [step('o3', 'discovered', 'qualified'), step('o3', 'qualified', 'contacted'), step('o4', 'discovered', 'qualified'), step('o4', 'qualified', 'contacted'), step('o4', 'contacted', 'responded')]
	}
};

async function mock(page: Page) {
	await page.route('**/v1/modules', (route) => route.fulfill({ json: MODULES }));
	await page.route('**/v1/entities/**', (route) => {
		const type = new URL(route.request().url()).pathname.split('/').pop() ?? '';
		return route.fulfill({ json: { items: ENTITIES[type] ?? [], next: null, ref_titles: {} } });
	});
	// Made from the data above by `routes/sales/numbers/answer.ts`.
	await page.route('**/v1/reads/*', (route) => {
		const name = new URL(route.request().url()).pathname.split('/').pop() ?? '';
		return route.fulfill({ json: READS[name as keyof typeof READS] });
	});
	await page.route('**/v1/commands/crm.*', (route) => {
		const name = new URL(route.request().url()).pathname.split('/').pop() ?? '';
		return name in COMMANDS ? route.fulfill({ json: COMMANDS[name] }) : route.fulfill({ status: 204 });
	});
}

const views = {
	desk: async (page: Page) => {
		await page.getByTestId('deals').waitFor();
	},
	/** A found deal's dialog, opened from where a phone or a wide screen offers it. */
	why: async (page: Page) => {
		const name = page.viewportSize()!.width < 600 ? 'چرا و بعد چه' : 'تغییر';
		await page.locator('[data-testid=deal][data-stage=discovered]').getByRole('button', { name }).click();
		await page.getByTestId('why').waitFor();
	},
	/** The same dialog, scrolled to the first contact a person makes. */
	contact: async (page: Page) => {
		await views.why(page);
		const box = page.getByTestId('first-contact');
		await box.waitFor();
		await box.evaluate((el) => el.scrollIntoView({ block: 'start' }));
	},
	numbers: async (page: Page) => {
		await page.getByRole('heading', { level: 2 }).first().waitFor();
	},
	/** The dialog of the customer-stage deal with no payment, its evidence filled in. */
	payment: async (page: Page) => {
		await page.locator('[data-testid=deal][data-stage=onboarding]').getByRole('button', { name: page.viewportSize()!.width < 600 ? 'چرا و بعد چه' : 'تغییر' }).click();
		const box = page.getByTestId('payment');
		await box.getByLabel('مبلغ دریافت‌شده', { exact: false }).fill('۲۵۰۰۰۰۰۰');
		await box.getByLabel('تاریخ دریافت').click();
		await page.getByRole('button', { name: 'امروز' }).click();
		await box.getByLabel('شمارهٔ پیگیری', { exact: false }).fill('TEST-1002');
		await box.getByLabel('شمارهٔ پیگیری', { exact: false }).blur();
	}
};

async function show(page: Page, view: keyof typeof views, mode: (typeof MODES)[number]) {
	await mock(page);
	await open(page, view === 'numbers' ? '/sales/numbers' : '/sales', mode);
	await views[view](page);
}

for (const view of Object.keys(views) as (keyof typeof views)[]) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`sales ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`sales-${view}-${size.width}-${mode}.png`, { fullPage: !['payment', 'why', 'contact'].includes(view) });
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: sales ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

const rect = async (of: Locator) => (await of.boundingBox()) as NonNullable<Awaited<ReturnType<Locator['boundingBox']>>>;

test('sales desk at 360: ten compact cards, one row of stages, nothing off the screen', async ({ page, external }) => {
	void external;
	await page.setViewportSize(SIZES[0]);
	await show(page, 'desk', 'light');
	await expect(page.locator('table')).toHaveCount(0);
	const deals = page.getByTestId('deal');
	await expect(deals).toHaveCount(10);
	for (const deal of await deals.all()) {
		const card = await rect(deal);
		expect(card.x).toBeGreaterThanOrEqual(0);
		expect(card.x + card.width).toBeLessThanOrEqual(SIZES[0].width);
		expect((await rect(deal.locator('a.tel'))).height).toBeGreaterThanOrEqual(44);
	}
	const chips = await page.getByTestId('stage-chips').locator('button').evaluateAll((all) => new Set(all.map((c) => (c as HTMLElement).offsetTop)).size);
	expect(chips).toBe(1);
	expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(SIZES[0].width);
	await page.getByRole('button', { name: /مورد دیگر/ }).click();
	await expect(deals).toHaveCount(plan.length);
});

test('a deal at 360: why and what next is inside the screen', async ({ page, external }) => {
	void external;
	await page.setViewportSize(SIZES[0]);
	await show(page, 'why', 'light');
	const why = page.getByTestId('why');
	const box = await rect(why);
	expect(box.x).toBeGreaterThanOrEqual(0);
	expect(box.x + box.width).toBeLessThanOrEqual(SIZES[0].width);
	expect(await why.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
});

for (const width of [1280, 1024]) {
	test(`sales desk at ${width}: the last column is on the screen`, async ({ page, external }) => {
		void external;
		await page.setViewportSize({ width, height: 800 });
		await show(page, 'desk', 'light');
		for (const cell of await page.locator('[data-testid=deals] tr > :last-child').all()) {
			const box = await rect(cell);
			expect(box.x).toBeGreaterThanOrEqual(0);
			expect(box.x + box.width).toBeLessThanOrEqual(width);
		}
		// Nor does the table scroll inside itself.
		expect(await page.locator('.table-wrap').evaluate((e) => e.scrollWidth - e.clientWidth)).toBeLessThanOrEqual(1);
	});
}

test('sales numbers at 360: the week stays put while the figures scroll', async ({ page, external }) => {
	void external;
	await page.setViewportSize(SIZES[0]);
	await show(page, 'numbers', 'light');
	const region = page.getByRole('group', { name: '۸ هفتهٔ گذشته' });
	const week = region.locator('tbody th').first();
	const before = await rect(week);
	await region.focus();
	await region.evaluate((e) => (e.scrollLeft = -e.scrollWidth));
	expect((await rect(week)).x).toBeCloseTo(before.x, 0);
	expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(SIZES[0].width);
});
