import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect, MODES, open, SIZES, test } from './fixtures';
import SCHEMAS from './fixtures/shop.json' with { type: 'json' };

/**
 * The shop section: products as cards, a product's generated form with its
 * photos in order, categories and purchase requests, at 360/1280 ×
 * light/dark, each axe clean; then search, the category filter, ordering
 * photos by keyboard and by dragging, and the menu with the shop on and off.
 * The API is mocked here, on top of `fixtures.ts`; the three schemas are the
 * shop module's own: `fixtures/shop.json` is `schemars::schema_for!` of
 * `Category`, `Product` and `Request`, as `GET /v1/modules` serves them,
 * copied on 2026-12-22 (no test refreshes it yet). Every name and number is made up.
 */
const entity = (type: keyof typeof SCHEMAS, label: string, label_plural: string) => ({ type, label, label_plural, title_field: 'name', schema: SCHEMAS[type] });
const BLOG = { id: 'blog', label: 'وبلاگ', enabled: true, entities: [{ type: 'post', label: 'نوشته', label_plural: 'وبلاگ', title_field: 'title', schema: { type: 'object', properties: {} } }] };
const SHOP = {
	id: 'shop',
	label: 'فروشگاه',
	enabled: true,
	entities: [entity('shop_category', 'دسته', 'دسته‌های کالا'), entity('shop_product', 'کالا', 'کالاها'), entity('shop_request', 'درخواست خرید', 'درخواست‌های خرید')]
};

const at = (day: number, hour: number) => `2026-12-0${day}T${String(hour).padStart(2, '0')}:15:00Z`;
const CATEGORIES = [
	{ id: 'c-case', version: 2, updated_at: at(3, 9), data: { name: 'قاب گوشی', slug: 'cases', position: 1, published: true, attributes: [{ key: 'color', label: 'رنگ', kind: 'text', unit: null, choices: [], required: false, on_site: true, varies: true }] } },
	{ id: 'c-charger', version: 1, updated_at: at(2, 7), data: { name: 'شارژر', slug: 'chargers', position: 2, published: true, attributes: [] } },
	{ id: 'c-cable', version: 1, updated_at: at(1, 6), data: { name: 'کابل', slug: 'cables', position: 3, published: false, attributes: [] } }
];
const photo = (id: string, alt: string) => ({ image: id, alt });
const product = (id: string, name: string, category: string, price_rial: number, over: Record<string, unknown> = {}) => ({
	id,
	version: 3,
	updated_at: at(5, 8),
	data: { name, slug: id, code: id.toUpperCase(), category, price_rial, in_stock: true, photos: [photo(`m-${id}`, name)], description: '', attributes: [], published: true, ...over }
});
const PRODUCTS = [
	product('case-black', 'قاب مشکی ساده', 'c-case', 1250000, { photos: [photo('m-front', 'قاب از روبه‌رو'), photo('m-back', 'قاب از پشت'), photo('m-side', 'قاب از کنار')], description: 'قاب نرم برای استفادهٔ هر روز.' }),
	product('case-clear', 'قاب شفاف ضدضربه', 'c-case', 1800000),
	product('charger-20', 'شارژر دیواری بیست وات', 'c-charger', 3400000, { in_stock: false }),
	product('charger-car', 'شارژر فندکی خودرو', 'c-charger', 2150000, { published: false, photos: [] }),
	product('cable-1m', 'کابل یک‌متری', 'c-cable', 950000),
	product('cable-2m', 'کابل دومتری بافته', 'c-cable', 1450000, { in_stock: false, published: false })
];
const NAMES = Object.fromEntries(CATEGORIES.map((c) => [c.id, c.data.name]));
const request = (id: string, day: number, name: string, productId: string | null, message: string, status: string) => ({
	id,
	version: 1,
	updated_at: at(day, 10),
	data: { name, phone: '09120000000', message, product: productId, page: null, status }
});
const REQUESTS = [
	request('r3', 7, 'خریدار نمونهٔ سه', 'case-black', 'سلام، رنگ دیگری هم دارید؟ برای فردا لازم دارم.', 'new'),
	request('r2', 6, 'خریدار نمونهٔ دو', 'charger-20', 'کی دوباره موجود می‌شود؟', 'contacted'),
	request('r1', 4, 'خریدار نمونهٔ یک', null, '', 'done')
];

/** A flat picture in place of every stored photo: the mock has no media. */
const PICTURE = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 160 120'><rect width='160' height='120' fill='#d9e4ec'/><rect x='58' y='22' width='44' height='76' rx='8' fill='#22303a'/></svg>";

interface Mock {
	shop?: boolean;
	products?: typeof PRODUCTS;
	categories?: typeof CATEGORIES;
	requests?: typeof REQUESTS;
	/** The product list always says there is another page, so the screen stops at its cap. */
	endless?: boolean;
}

/** What the mocked API saw: the searches asked of the product list, and what was saved. */
interface Seen {
	searches: string[];
	saved: { data: Record<string, unknown>; version: number }[];
}

async function mock(page: Page, m: Mock = {}): Promise<Seen> {
	const seen: Seen = { searches: [], saved: [] };
	const products = m.products ?? PRODUCTS;
	const categories = m.categories ?? CATEGORIES;
	const requests = m.requests ?? REQUESTS;
	await page.route('**/v1/modules', (route) => route.fulfill({ json: m.shop === false ? [BLOG, { ...SHOP, enabled: false }] : [BLOG, SHOP] }));
	await page.route('**/media/**', (route) => route.fulfill({ contentType: 'image/svg+xml', body: PICTURE }));
	await page.route('**/v1/entities/shop_**', (route) => {
		const req = route.request();
		const url = new URL(req.url());
		const [type, id, tail] = url.pathname.split('/v1/entities/')[1].split('/');
		const rows = type === 'shop_product' ? products : type === 'shop_category' ? categories : requests;
		if (tail === 'revisions') return route.fulfill({ json: { items: [] } });
		if (req.method() === 'PUT') {
			seen.saved.push(req.postDataJSON());
			return route.fulfill({ json: { version: 4 } });
		}
		if (id) {
			const row = rows.find((r) => r.id === decodeURIComponent(id));
			return row ? route.fulfill({ json: row }) : route.fulfill({ status: 404, json: { title: 'not found', code: 'entity.not_found' } });
		}
		const q = url.searchParams.get('q') ?? '';
		if (type === 'shop_product' && q) seen.searches.push(q);
		// The pages after the first are empty, so no row is listed twice.
		const items = url.searchParams.get('after') ? [] : q ? rows.filter((r) => String(r.data.name).includes(q)) : rows;
		const ref_titles = type === 'shop_product' ? NAMES : type === 'shop_request' ? Object.fromEntries(PRODUCTS.map((p) => [p.id, p.data.name])) : undefined;
		const next = m.endless && type === 'shop_product' ? 'more' : null;
		return route.fulfill({ json: { items, next, ...(ref_titles ? { ref_titles } : {}) } });
	});
	return seen;
}

const VIEWS = {
	products: { path: '/shop', ready: (page: Page) => page.getByRole('link', { name: 'قاب مشکی ساده' }).waitFor() },
	'products-empty': { path: '/shop', mock: { products: [] }, ready: (page: Page) => page.getByText('هنوز کالایی ندارید').waitFor() },
	'product-form': { path: '/shop/products/case-black', ready: (page: Page) => page.getByRole('group', { name: 'عکس‌ها ۳' }).waitFor() },
	categories: { path: '/shop/categories', ready: (page: Page) => page.getByText('قاب گوشی').first().waitFor() },
	requests: { path: '/shop/requests', ready: (page: Page) => page.getByText('خریدار نمونهٔ سه').first().waitFor() }
} satisfies Record<string, { path: string; mock?: Mock; ready: (page: Page) => Promise<void> }>;
type View = keyof typeof VIEWS;

async function show(page: Page, view: View, mode: (typeof MODES)[number]): Promise<Seen> {
	const v: { path: string; mock?: Mock; ready: (page: Page) => Promise<void> } = VIEWS[view];
	const seen = await mock(page, v.mock);
	await open(page, v.path, mode);
	await v.ready(page);
	// Every photo on the page has been drawn (or has given way to its placeholder).
	// Photos below the fold are lazy; ask for all of them so a full-page shot has them.
	await page.evaluate(() => document.querySelectorAll('img').forEach((i) => (i.loading = 'eager')));
	await page.waitForFunction(() => [...document.images].every((i) => i.complete));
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
			});
		}
	}
	for (const mode of MODES) {
		test(`axe: shop ${view} ${mode}`, async ({ page, external }) => {
			void external;
			await show(page, view, mode);
			for (const size of SIZES) {
				await page.setViewportSize(size);
				expect((await new AxeBuilder({ page }).analyze()).violations, `${size.width} px`).toEqual([]);
			}
		});
	}
}

test('a switch half under the save bar answers the first press', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'product-form', 'light');
	const sw = page.locator('#f-in_stock');
	const bar = await page.locator('.entity-form > .actions').evaluate((e) => (e as HTMLElement).offsetHeight);
	const at = (await sw.boundingBox())!;
	// The bar now covers the switch's lower part; the press lands on what is left.
	await page.setViewportSize({ width: 1280, height: Math.round(at.y + at.height - 6 + bar) });
	const before = await sw.getAttribute('aria-checked');
	await page.mouse.click(at.x + at.width / 2, at.y + 5);
	await expect(sw).toHaveAttribute('aria-checked', before === 'true' ? 'false' : 'true');
});

const cards = (page: Page) => page.getByRole('list', { name: 'فهرست کالاها' }).getByRole('listitem');

test('the menu has a shop section in place of the three generic lists; they stay reachable', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'products', 'light');
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('button', { name: 'فروشگاه' })).toHaveAttribute('aria-expanded', 'true');
	await expect(nav.getByRole('link', { name: 'کالاها' })).toHaveAttribute('href', '/admin/shop');
	await expect(nav.getByRole('link', { name: 'کالاها' })).toHaveAttribute('aria-current', 'page');
	await expect(nav.getByRole('link', { name: 'دسته‌های کالا' })).toHaveAttribute('href', '/admin/shop/categories');
	await expect(nav.getByRole('link', { name: 'درخواست‌های خرید' })).toHaveAttribute('href', '/admin/shop/requests');
	await expect(nav.locator('a[href^="/admin/e/shop_"]')).toHaveCount(0);
	// The generic record list of the type still opens by its address.
	await page.goto('/admin/e/shop_product');
	await expect(page.getByRole('heading', { level: 1, name: 'کالاها' })).toBeVisible();
	await expect(page.getByRole('grid', { name: 'کالاها' }).getByText('قاب مشکی ساده')).toBeVisible();
});

test('with the shop off there is no shop section, and its address says so', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await mock(page, { shop: false });
	await open(page, '/shop', 'light');
	await expect(page.getByText('فروشگاه برای این سایت روشن نیست.')).toBeVisible();
	const nav = page.getByRole('navigation', { name: 'منوی اصلی' });
	await expect(nav.getByRole('button', { name: 'فروشگاه' })).toHaveCount(0);
	await expect(nav.locator('a[href^="/admin/shop"]')).toHaveCount(0);
});

test('a card shows the photo, name, category, price and both states', async ({ page, external }) => {
	void external;
	await show(page, 'products', 'light');
	await expect(cards(page)).toHaveCount(6);
	await expect(page.getByText('۶ کالا', { exact: true })).toBeVisible();
	const first = cards(page).first();
	await expect(first.getByRole('img', { name: 'قاب از روبه‌رو' })).toHaveAttribute('src', '/media/m-front?w=480');
	await expect(first).toContainText('قاب گوشی');
	await expect(first).toContainText('۱٬۲۵۰٬۰۰۰ ریال');
	await expect(first).toContainText('موجود');
	await expect(first).toContainText('منتشرشده');
	const draft = cards(page).filter({ hasText: 'شارژر فندکی خودرو' });
	await expect(draft).toContainText('پیش‌نویس');
	await expect(draft).toContainText('بدون عکس');
	await expect(cards(page).filter({ hasText: 'شارژر دیواری بیست وات' })).toContainText('ناموجود');
});

test('search asks the list API; the category filter narrows what was loaded', async ({ page, external }) => {
	void external;
	const seen = await show(page, 'products', 'light');
	await page.getByRole('combobox', { name: 'دسته' }).click();
	await page.getByRole('option', { name: 'شارژر' }).click();
	await expect(cards(page)).toHaveCount(2);
	await expect(page.getByText('۲ از ۶ کالا')).toBeVisible();
	expect(seen.searches).toEqual([]);
	await page.getByRole('searchbox', { name: 'جست‌وجوی کالا' }).fill('فندکی');
	await expect(cards(page)).toHaveCount(1);
	expect(seen.searches).toEqual(['فندکی']);
	await page.getByRole('searchbox', { name: 'جست‌وجوی کالا' }).fill('کابل');
	await expect(page.getByText('کالایی با این مشخصات پیدا نشد')).toBeVisible();
	await page.getByRole('button', { name: 'نمایش همهٔ کالاها' }).click();
	await expect(cards(page)).toHaveCount(6);
});

test('when not every product is loaded the screen says so, above the cards and when a category finds none', async ({ page, external }) => {
	void external;
	await mock(page, { endless: true, categories: [...CATEGORIES, { ...CATEGORIES[2], id: 'c-none', data: { ...CATEGORIES[2].data, name: 'هدفون', slug: 'headphones' } }] });
	await open(page, '/shop', 'light');
	const note = page.getByRole('note').filter({ hasText: 'فقط محصولات بارگذاری‌شده' });
	await expect(note).toBeVisible();
	await page.getByRole('combobox', { name: 'دسته' }).click();
	await page.getByRole('option', { name: 'هدفون' }).click();
	await expect(page.getByText('کالایی با این مشخصات پیدا نشد')).toBeVisible();
	await expect(note).toBeVisible();
});

test('on a phone there is one card to a row, the photo first and the price whole', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await show(page, 'products', 'light');
	const list = (await page.getByRole('list', { name: 'فهرست کالاها' }).boundingBox())!;
	const all = await cards(page).all();
	expect(all.length).toBe(6);
	let below = 0;
	for (const card of all) {
		const box = (await card.boundingBox())!;
		expect(Math.abs(box.x - list.x)).toBeLessThan(1);
		expect(Math.abs(box.width - list.width)).toBeLessThan(1);
		expect(box.y).toBeGreaterThanOrEqual(below);
		below = box.y + box.height;
		const price = card.getByText('ریال');
		const at = (await price.boundingBox())!;
		expect(at.x).toBeGreaterThanOrEqual(box.x);
		expect(at.x + at.width).toBeLessThanOrEqual(box.x + box.width);
		expect(at.y + at.height).toBeLessThanOrEqual(box.y + box.height);
		expect(await price.evaluate((e) => e.scrollWidth <= e.clientWidth && e.scrollHeight <= e.clientHeight)).toBe(true);
		const photo = (await card.getByRole('img').or(card.getByText('بدون عکس')).first().boundingBox())!;
		expect(photo.y).toBeLessThan(at.y);
	}
});

test('a card opens the generated form; «کالای تازه» opens an empty one', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'products', 'light');
	await page.getByRole('link', { name: 'قاب مشکی ساده' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/products\/case-black$/);
	await expect(page.getByRole('textbox', { name: 'نام کالا' })).toHaveValue('قاب مشکی ساده');
	await expect(page.getByRole('link', { name: 'بازگشت به کالاها' })).toHaveAttribute('href', '/admin/shop');
	await page.getByRole('link', { name: 'بازگشت به کالاها' }).click();
	await page.getByRole('button', { name: 'کالای تازه' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/products\/new$/);
	await expect(page.getByRole('heading', { level: 1, name: 'کالای تازه' })).toBeVisible();
	await expect(page.getByRole('textbox', { name: 'نام کالا' })).toHaveValue('');
});

const alts = (page: Page) => page.getByRole('textbox', { name: 'توضیح عکس' }).evaluateAll((els) => els.map((e) => (e as HTMLInputElement).value));
const savedPhotos = (seen: Seen) => (seen.saved.at(-1)?.data.photos as { image: string }[]).map((p) => p.image);

test('photos are put in order from the keyboard, and the order is what is saved', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	const seen = await show(page, 'product-form', 'light');
	expect(await alts(page)).toEqual(['قاب از روبه‌رو', 'قاب از پشت', 'قاب از کنار']);
	const up = page.getByRole('button', { name: 'بردن به بالا: عکس‌ها ۳' });
	await up.focus();
	await page.keyboard.press('Enter');
	expect(await alts(page)).toEqual(['قاب از روبه‌رو', 'قاب از کنار', 'قاب از پشت']);
	// Focus went with the photo: the same key moves it again, to the first place.
	await expect(page.getByRole('button', { name: 'بردن به بالا: عکس‌ها ۲' })).toBeFocused();
	await page.keyboard.press('Enter');
	expect(await alts(page)).toEqual(['قاب از کنار', 'قاب از روبه‌رو', 'قاب از پشت']);
	// First now, so «بردن به بالا» is off and its twin holds focus.
	await expect(page.getByRole('button', { name: 'بردن به بالا: عکس‌ها ۱' })).toBeDisabled();
	await expect(page.getByRole('button', { name: 'بردن به پایین: عکس‌ها ۱' })).toBeFocused();
	await expect(page.getByText('مورد ۲ به جای ۱ رفت.')).toHaveAttribute('aria-live', 'polite');
	await page.getByRole('button', { name: 'ذخیره' }).click();
	await expect(page.getByRole('status').filter({ hasText: 'ذخیره شد.' })).toBeVisible();
	expect(savedPhotos(seen)).toEqual(['m-side', 'm-front', 'm-back']);
	expect(seen.saved.at(-1)?.version).toBe(3);
});

test('a photo is dragged by its handle to a new place', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	const seen = await show(page, 'product-form', 'light');
	const handle = page.getByRole('button', { name: 'کشیدن: عکس‌ها ۱' });
	await handle.scrollIntoViewIfNeeded();
	const from = (await handle.boundingBox())!;
	const last = (await page.getByRole('group', { name: 'عکس‌ها ۳' }).boundingBox())!;
	await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
	await page.mouse.down();
	await page.mouse.move(last.x + last.width / 2, last.y + last.height - 10, { steps: 6 });
	await expect(page.getByRole('group', { name: 'عکس‌ها ۳' })).toHaveAttribute('data-drop', '');
	await page.mouse.up();
	expect(await alts(page)).toEqual(['قاب از پشت', 'قاب از کنار', 'قاب از روبه‌رو']);
	await page.getByRole('button', { name: 'ذخیره' }).click();
	await expect(page.getByRole('status').filter({ hasText: 'ذخیره شد.' })).toBeVisible();
	expect(savedPhotos(seen)).toEqual(['m-back', 'm-side', 'm-front']);
});

test('the order controls are at least 44 px on a phone', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 360, height: 780 });
	await show(page, 'product-form', 'light');
	const group = page.getByRole('group', { name: 'عکس‌ها ۲' });
	for (const name of ['کشیدن: عکس‌ها ۲', 'بردن به بالا: عکس‌ها ۲', 'بردن به پایین: عکس‌ها ۲']) {
		const box = (await group.getByRole('button', { name }).boundingBox())!;
		expect(Math.min(box.width, box.height), name).toBeGreaterThanOrEqual(44);
	}
});

test('requests show who, which product, the message and the status; no phone, no export', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'requests', 'light');
	const grid = page.getByRole('grid', { name: 'درخواست‌های خرید' });
	const first = grid.getByRole('row').nth(1);
	await expect(first).toContainText('خریدار نمونهٔ سه');
	await expect(first).toContainText('قاب مشکی ساده');
	await expect(first).toContainText('سلام، رنگ دیگری هم دارید؟');
	await expect(first).toContainText('تازه');
	await expect(first).toContainText('آذر ۱۴۰۵');
	await expect(grid.getByRole('row').nth(2)).toContainText('تماس گرفته شد');
	// The list never carries the phone number, in either digit script.
	const text = (await page.locator('#main').innerText()).split('۰۹۱۲').join('0912');
	expect(text).not.toContain('0912');
	// Requests come from visitors: nothing to add here, and nothing to take out as a file.
	await expect(page.locator('#main').getByRole('button', { name: 'خروجی' })).toHaveCount(0);
	await expect(page.locator('#main a[download]')).toHaveCount(0);
	await expect(page.getByRole('button', { name: 'درخواست خرید تازه' })).toHaveCount(0);
	// A row opens the request's generated form, where the phone number is.
	await page.getByRole('button', { name: 'باز کردن درخواست «خریدار نمونهٔ سه»' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/requests\/r3$/);
	await expect(page.getByRole('textbox', { name: 'تلفن' })).toHaveValue('09120000000');
});

test('a category opens its form from the list; «دستهٔ تازه» starts a new one', async ({ page, external }) => {
	void external;
	await page.setViewportSize({ width: 1280, height: 860 });
	await show(page, 'categories', 'light');
	const grid = page.getByRole('grid', { name: 'دسته‌های کالا' });
	await expect(grid.getByRole('row').nth(1)).toContainText('۱ ویژگی');
	await expect(grid.getByRole('row').nth(3)).toContainText('پیش‌نویس');
	await page.getByRole('button', { name: 'ویرایش «قاب گوشی»' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/categories\/c-case$/);
	await expect(page.getByRole('textbox', { name: 'نام دسته' })).toHaveValue('قاب گوشی');
	await page.getByRole('link', { name: 'بازگشت به دسته‌های کالا' }).click();
	await page.getByRole('button', { name: 'دستهٔ تازه' }).click();
	await expect(page).toHaveURL(/\/admin\/shop\/categories\/new$/);
});
