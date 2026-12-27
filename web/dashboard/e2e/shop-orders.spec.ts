import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import SAMPLE from './fixtures/screens/orders.json' with { type: 'json' };
import SCHEMAS from './fixtures/shop.json' with { type: 'json' };

/**
 * The shop's order screens: the list with its three queues, one order (a
 * card payment the buyer claims, and a cancelled one), the delivery methods
 * and the sales settings, at 360/1280 × light/dark, each axe clean; then the
 * actions, the menu's count and a person without the permission. The API is
 * mocked here; the schemas are the shop module's, as `GET /v1/modules`
 * serves them. Every name and number is made up.
 */
type Type = keyof typeof SCHEMAS;
const entity = (type: Type, label: string, label_plural: string, title_field: string) => ({ type, label, label_plural, title_field, schema: SCHEMAS[type] });
const SHOP = {
	id: 'shop',
	label: 'فروشگاه',
	enabled: true,
	entities: [
		entity('shop_category', 'دسته', 'دسته‌های کالا', 'name'),
		entity('shop_product', 'کالا', 'کالاها', 'name'),
		entity('shop_request', 'درخواست خرید', 'درخواست‌های خرید', 'name'),
		entity('shop_order', 'سفارش', 'سفارش‌ها', 'title'),
		entity('shop_delivery_method', 'روش ارسال', 'روش‌های ارسال', 'name'),
		entity('shop_settings', 'تنظیمات فروش', 'تنظیمات فروش', 'key'),
		entity('shop_payment_claim', 'اعلام پرداخت', 'اعلام‌های پرداخت', 'title')
	]
};

const at = (day: number, hour: number) => `2026-12-0${day}T${String(hour).padStart(2, '0')}:15:00.000Z`;
const order = (number: number, day: number, state: string, payment_state: string, payment_method: string, over: Record<string, unknown> = {}) => ({
	id: `o${number}`,
	version: 1,
	updated_at: at(day, 9),
	data: {
		// Every key the server sends (`dashboard_shapes`), then this row's own.
		...SAMPLE['GET /v1/entities/shop_order'].items[0].data,
		title: `سفارش ${number}`,
		number,
		state,
		payment_state,
		payment_method,
		lines: [
			{ slug: 'case', name: 'قاب مشکی ساده', price_rial: 1250000, qty: 2, total_rial: 2500000 },
			{ slug: 'glass', name: 'محافظ صفحهٔ شیشه‌ای تمام‌پوشش برای گوشی سیزده پرو', price_rial: 900000, qty: 1, total_rial: 900000 }
		],
		items_rial: 3400000,
		delivery_name: 'پیک درون شهر',
		delivery_rial: 600000,
		total_rial: 4000000,
		name: 'خریدار نمونه',
		mobile: '09120000000',
		province: 'تهران',
		city: 'تهران',
		address: 'خیابان نمونه، کوچهٔ دوم، پلاک ۱۲، واحد ۳',
		postal_code: '1234567890',
		note: 'لطفاً عصر بیاورید.',
		cancel_reason: '',
		placed_at: at(day, 9),
		...over
	}
});
const ORDERS = [
	order(1006, 7, 'new', 'claimed', 'card'),
	order(1005, 6, 'new', 'unpaid', 'on_delivery', { name: 'خریدار دوم' }),
	order(1004, 5, 'confirmed', 'paid', 'card', { name: 'خریدار سوم' }),
	order(1003, 4, 'packed', 'unpaid', 'on_delivery', { name: 'خریدار چهارم' }),
	order(1002, 3, 'delivered', 'paid', 'card', { name: 'خریدار پنجم' }),
	order(1001, 2, 'cancelled', 'paid', 'card', { name: 'خریدار ششم', cancel_reason: 'کالا تمام شده بود.' })
];
const CLAIMS = [
	{ id: 'p1', version: 1, data: { order: 'o1006', digits: '1234', said_at: at(7, 10) } },
	{ id: 'p0', version: 1, data: { order: 'o1001', digits: '998877', said_at: at(2, 10) } }
];
const revision = (version: number, day: number, hour: number, state: string, payment_state: string, over: Record<string, unknown> = {}) => ({
	at: at(day, hour),
	actor: 'u1',
	actor_kind: 'human',
	actor_name: 'admin',
	event: version === 1 ? 'created' : 'updated',
	version,
	data: { state, payment_state },
	...over
});
const visitor = { actor: 'visitor', actor_kind: 'visitor', actor_name: null };
const REVISIONS: Record<string, unknown[]> = {
	o1006: [revision(1, 7, 9, 'new', 'unpaid', visitor)],
	o1001: [revision(3, 2, 14, 'cancelled', 'paid'), revision(2, 2, 12, 'new', 'paid'), revision(1, 2, 9, 'new', 'unpaid', visitor)]
};
const DELIVERY = [
	{ id: 'd1', version: 1, updated_at: at(1, 8), data: { name: 'تحویل حضوری', price_rial: 0, position: 1, active: true } },
	{ id: 'd2', version: 1, updated_at: at(1, 8), data: { name: 'پیک درون شهر', price_rial: 600000, position: 2, active: true } },
	{ id: 'd3', version: 1, updated_at: at(1, 8), data: { name: 'پست', price_rial: 900000, position: 3, active: false } }
];
const SETTINGS = [
	{ id: 's1', version: 2, updated_at: at(1, 8), data: { key: 'site', on_delivery: true, card: true, card_number: '6037990000000006', card_holder: 'فروشگاه نمونه', after_note: 'برای هماهنگی تماس می‌گیریم.' } }
];

interface Mock {
	orders?: typeof ORDERS;
	delivery?: typeof DELIVERY;
	perms?: string[];
	/** The order list answers 403. */
	forbidden?: boolean;
}
interface Seen {
	commands: { name: string; input: Record<string, unknown> }[];
	saved: { data: Record<string, unknown> }[];
}

async function mock(page: Page, m: Mock = {}): Promise<Seen> {
	const seen: Seen = { commands: [], saved: [] };
	const orders = structuredClone(m.orders ?? ORDERS);
	await page.route('**/v1/auth/me', (route) => route.fulfill({ json: { sub: 'u1', username: 'admin', perms: m.perms ?? ['*:*'] } }));
	await page.route('**/v1/modules', (route) => route.fulfill({ json: [SHOP] }));
	await page.route('**/v1/commands/shop_order.*', (route) => {
		const name = new URL(route.request().url()).pathname.split('/v1/commands/')[1];
		if (name === 'shop_order.waiting') return route.fulfill({ json: { new: orders.filter((o) => o.data.state === 'new').length, payment_claimed: 2, oldest_hours: 3 } });
		const input = route.request().postDataJSON();
		seen.commands.push({ name, input });
		const target = orders.find((o) => o.id === input.id)!;
		if (name === 'shop_order.confirm_payment') target.data.payment_state = 'paid';
		if (name === 'shop_order.set_state') target.data.state = input.state;
		if (name === 'shop_order.close_money') target.data.payment_state = input.outcome === 'returned' ? 'refunded' : 'unpaid';
		if (name === 'shop_order.step_back') {
			if (input.step === 'payment') target.data.payment_state = 'unpaid';
			else target.data.state = 'new';
		}
		if (name === 'shop_order.cancel') {
			target.data.state = 'cancelled';
			target.data.cancel_reason = input.reason;
		}
		return route.fulfill({ json: { state: target.data.state, payment_state: target.data.payment_state } });
	});
	await page.route('**/v1/entities/shop_**', (route) => {
		const req = route.request();
		const [type, id, tail] = new URL(req.url()).pathname.split('/v1/entities/')[1].split('/');
		if (m.forbidden && type === 'shop_order') return route.fulfill({ status: 403, json: { title: 'Forbidden', code: 'auth.forbidden' } });
		const tables: Record<string, { id: string }[]> = { shop_order: orders, shop_payment_claim: CLAIMS, shop_delivery_method: m.delivery ?? DELIVERY, shop_settings: SETTINGS };
		const rows = tables[type] ?? [];
		if (tail === 'revisions') return route.fulfill({ json: { items: type === 'shop_order' ? (REVISIONS[id] ?? []) : [] } });
		if (req.method() === 'PUT') {
			seen.saved.push(req.postDataJSON());
			return route.fulfill({ json: { version: 3 } });
		}
		if (id) {
			const row = rows.find((r) => r.id === decodeURIComponent(id));
			return row ? route.fulfill({ json: row }) : route.fulfill({ status: 404, json: { title: 'not found', code: 'entity.not_found' } });
		}
		return route.fulfill({ json: { items: rows, next: null } });
	});
	return seen;
}

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name });

const VIEWS = {
	orders: { path: '/shop/orders', ready: (page: Page) => page.getByRole('grid', { name: 'سفارش‌ها' }).getByText('خریدار دوم').waitFor() },
	'orders-empty': { path: '/shop/orders', mock: { orders: [] }, ready: (page: Page) => page.getByText('هنوز سفارشی نرسیده است').waitFor() },
	'order-claimed': { path: '/shop/orders/o1006', ready: (page: Page) => heading(page, 'سفارش ۱۰۰۶').waitFor() },
	'order-cancelled': { path: '/shop/orders/o1001', ready: (page: Page) => heading(page, 'سفارش ۱۰۰۱').waitFor() },
	delivery: { path: '/shop/delivery', ready: (page: Page) => page.getByText('تحویل حضوری').first().waitFor() },
	settings: { path: '/shop/settings', ready: (page: Page) => page.getByRole('textbox', { name: 'شمارهٔ کارت' }).waitFor() }
} satisfies Record<string, { path: string; mock?: Mock; ready: (page: Page) => Promise<void> }>;
type View = keyof typeof VIEWS;

async function show(page: Page, view: View, mode: (typeof MODES)[number]): Promise<Seen> {
	const v: { path: string; mock?: Mock; ready: (page: Page) => Promise<void> } = VIEWS[view];
	const seen = await mock(page, v.mock);
	await open(page, v.path, mode);
	await v.ready(page);
	return seen;
}

for (const view of Object.keys(VIEWS) as View[]) {
	for (const size of SIZES) {
		for (const mode of MODES) {
			test(`shop ${view} ${size.width} ${mode}`, async ({ page, external }) => {
				void external;
				await page.setViewportSize(size);
				await show(page, view, mode);
				await expect(page).toHaveScreenshot(`${view}-${size.width}-${mode}.png`, { fullPage: true });
				expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(size.width);
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: shop ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
		});
	}
}

const rows = (page: Page) => page.getByRole('grid', { name: 'سفارش‌ها' }).locator('tbody').getByRole('row');

test('the three queues and the state filter narrow the list; the address stays bare', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'orders', 'light');
	await expect(rows(page)).toHaveCount(6);
	await expect(rows(page).first()).toContainText('۱۰۰۶');
	await page.getByRole('button', { name: 'تازه (۲)' }).click();
	await expect(rows(page)).toHaveCount(2);
	await page.getByRole('button', { name: 'بررسی پرداخت (۲)' }).click();
	await expect(rows(page)).toHaveCount(2);
	await expect(rows(page).first()).toContainText('خریدار می‌گوید پرداخت کرده');
	await expect(rows(page).nth(1)).toContainText('پول رسیده؛ باید برگردانید');
	await page.getByRole('button', { name: 'برای ارسال (۲)' }).click();
	await expect(rows(page)).toHaveCount(2);
	await page.getByRole('combobox', { name: 'وضعیت سفارش' }).click();
	await page.getByRole('option', { name: 'تحویل شد' }).click();
	await expect(rows(page)).toHaveCount(1);
	await expect(page).toHaveURL(/\/admin\/shop\/orders$/);
	await page.getByRole('button', { name: 'باز کردن سفارش ۱۰۰۲' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/orders\/o1002$/);
});

test('the menu counts the new orders', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'orders', 'light');
	const link = page.getByRole('navigation', { name: 'منوی اصلی' }).getByRole('link', { name: 'سفارش‌ها ۲ سفارش تازه' });
	await expect(link).toHaveAttribute('aria-current', 'page');
});

test('on a phone: money confirmed, the order moved, and the history and title hold no buyer', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	const seen = await show(page, 'order-claimed', 'light');
	const history = page.getByRole('region', { name: 'تاریخچه' });
	await expect(history.getByRole('listitem').first()).toContainText('خریدار گفت پرداخت کرده است');
	await expect(history).not.toContainText('سیستم');
	expect(await page.title()).not.toContain('خریدار');
	expect(await page.evaluate(() => JSON.stringify(Object.entries(localStorage)))).not.toMatch(/09120000000|خریدار/);
	// What to do comes before the goods.
	const next = (await page.getByRole('heading', { name: 'کار بعدی' }).boundingBox())!;
	const goods = (await page.getByRole('heading', { name: 'کالاها' }).boundingBox())!;
	expect(next.y).toBeLessThan(goods.y);

	await page.getByRole('button', { name: 'پول رسیده است' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'بله، رسیده' }).click();
	await expect(page.getByRole('button', { name: 'پول رسیده است' })).toHaveCount(0);
	await page.getByRole('button', { name: 'تأیید سفارش' }).click();
	await expect(page.getByRole('button', { name: 'بسته‌بندی شد' })).toBeVisible();
	expect(seen.commands).toEqual([
		{ name: 'shop_order.confirm_payment', input: { id: 'o1006', seen_state: 'new', seen_payment: 'claimed' } },
		{ name: 'shop_order.set_state', input: { id: 'o1006', state: 'confirmed', seen_state: 'new', seen_payment: 'paid' } }
	]);
});

test('cancelling asks for a reason, from the keyboard', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	const seen = await show(page, 'order-claimed', 'light');
	await page.getByRole('button', { name: 'لغو سفارش' }).focus();
	await page.keyboard.press('Enter');
	const dialog = page.getByRole('dialog', { name: 'لغو این سفارش؟' });
	await dialog.getByRole('button', { name: 'سفارش لغو شود' }).click();
	await expect(dialog.getByText('دلیل لغو را بنویسید.')).toBeVisible();
	expect(seen.commands).toEqual([]);
	await dialog.getByRole('textbox', { name: 'دلیل لغو' }).fill('خریدار منصرف شد');
	await page.keyboard.press('Enter');
	await expect(dialog).toHaveCount(0);
	expect(seen.commands).toEqual([{ name: 'shop_order.cancel', input: { id: 'o1006', reason: 'خریدار منصرف شد', seen_state: 'new', seen_payment: 'claimed' } }]);
	await expect(page.getByText('دلیل لغو: خریدار منصرف شد').first()).toBeVisible();
	// The claim outlives the order: it is still to be checked.
	await expect(page.getByRole('button', { name: 'پول را برگرداندم' })).toBeVisible();
	await expect(page.getByRole('button', { name: 'پولی نرسیده بود' })).toBeVisible();
});

test('on a phone: the money of a cancelled order is returned with its day, and the case closes', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	const seen = await show(page, 'order-cancelled', 'light');
	await page.getByRole('button', { name: 'پول را برگرداندم' }).click();
	const dialog = page.getByRole('dialog', { name: 'برگشت پول ثبت شود؟' });
	expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
	await dialog.getByRole('button', { name: 'ثبت شود' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'پول را برگرداندم' })).toHaveCount(0);
	expect(seen.commands).toEqual([
		{ name: 'shop_order.close_money', input: { id: 'o1001', outcome: 'returned', day: expect.stringMatching(/^\d{4}-\d\d-\d\d$/), seen_state: 'cancelled', seen_payment: 'paid' } }
	]);
	await expect(page.getByText('بازپرداخت شد').first()).toBeVisible();
});

test('a wrong tap is taken back, one step, with its reason', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	const seen = await show(page, 'order-cancelled', 'light');
	await page.getByRole('button', { name: 'تأیید پرداخت اشتباه بود' }).click();
	const dialog = page.getByRole('dialog', { name: 'تأیید پرداخت پس گرفته شود؟' });
	await dialog.getByRole('button', { name: 'برگردان' }).click();
	await expect(dialog.getByText('دلیل برگشت را بنویسید.')).toBeVisible();
	expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
	await dialog.getByRole('textbox', { name: 'دلیل برگشت' }).fill('اشتباه زدم');
	await dialog.getByRole('button', { name: 'برگردان' }).click();
	await expect(dialog).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'تأیید پرداخت اشتباه بود' })).toHaveCount(0);
	expect(seen.commands).toEqual([
		{ name: 'shop_order.step_back', input: { id: 'o1001', step: 'payment', reason: 'اشتباه زدم', seen_state: 'cancelled', seen_payment: 'paid' } }
	]);

	await open(page, '/shop/orders/o1004', 'light');
	await page.getByRole('button', { name: 'برگشت به «تازه»' }).click();
	const back = page.getByRole('dialog', { name: 'سفارش به «تازه» برگردد؟' });
	await back.getByRole('textbox', { name: 'دلیل برگشت' }).fill('زود تأیید شد');
	await back.getByRole('button', { name: 'برگردان' }).click();
	await expect(back).toHaveCount(0);
	expect(seen.commands.at(-1)).toEqual({ name: 'shop_order.step_back', input: { id: 'o1004', step: 'state', reason: 'زود تأیید شد', seen_state: 'confirmed', seen_payment: 'paid' } });
});

test('a person without the permission is told so, and gets no count', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await mock(page, { perms: ['shop_product:read'], forbidden: true });
	await open(page, '/shop/orders', 'light');
	await expect(page.getByText('اجازهٔ دیدن این بخش را ندارید.')).toBeVisible();
	await expect(page.getByRole('navigation', { name: 'منوی اصلی' }).getByRole('link', { name: /سفارش تازه/ })).toHaveCount(0);
});

test('with no delivery method, orders and sales settings point to adding one', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await mock(page, { orders: [], delivery: [] });
	const note = page.getByRole('note').filter({ hasText: 'برای گرفتن سفارش، اول یک روش ارسال اضافه کنید' });
	for (const path of ['/shop/orders', '/shop/settings']) {
		await open(page, path, 'light');
		await expect(note.getByRole('link', { name: 'یک روش ارسال اضافه کنید' })).toHaveAttribute('href', '/admin/shop/delivery');
		expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
	}
});

test('the sales settings save the one row, and are not deleted here', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	const seen = await show(page, 'settings', 'light');
	await expect(page.getByRole('button', { name: 'حذف' })).toHaveCount(0);
	// Nothing is erased until a period is set, and the page says which it is.
	await expect(page.getByText('نام، موبایل و نشانی خریدارها پیش شما می‌ماند')).toBeVisible();
	await page.getByRole('textbox', { name: 'به نام' }).fill('فروشگاه تازه');
	await page.getByRole('textbox', { name: 'پاک کردن مشخصات خریدار پس از (روز)' }).fill('90');
	await page.getByRole('button', { name: 'ذخیره' }).click();
	await expect(page.getByRole('status').filter({ hasText: 'ذخیره شد.' })).toBeVisible();
	expect(seen.saved.at(-1)?.data).toMatchObject({ key: 'site', card_holder: 'فروشگاه تازه', blank_after_days: 90 });
	await expect(page.getByText('۹۰ روز پس از ثبت سفارش پاک می‌شود')).toBeVisible();
});
