import { render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { session } from '$lib/session.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import type { EntityRow, FieldSchema, ModuleInfo } from '$lib/types';
import { listUpTo, PAGE, shopInfo } from './data';
import { categoryRow, countLine, enumLabel, excerpt, firstPhoto, freeName, hiddenBy, inCategory, productCard, requestRow, slugOf } from './logic';
import { SHOP } from './messages';
import { SHOP as EN_SHOP } from './en/messages';
import { SHOP as PT_SHOP } from './pt/messages';
import Products from './+page.svelte';

const row = (id: string, data: Record<string, unknown>): EntityRow => ({ id, version: 1, data, updated_at: '2026-12-07T08:30:00Z' });
const product = (id: string, over: Record<string, unknown> = {}) =>
	row(id, { name: `کالای ${id}`, category: 'c1', price_rial: 1250000, in_stock: true, published: true, photos: [], ...over });

const ent = (type: string) => ({ type, label: type, label_plural: type, title_field: 'name', schema: { type: 'object', properties: {} } });
const shop = (enabled = true) =>
	({ id: 'shop', label: 'فروشگاه', enabled, entities: ['shop_category', 'shop_product', 'shop_request'].map(ent) }) as unknown as ModuleInfo;

beforeEach(() => {
	vi.mocked(mods.modules).mockReset();
	vi.mocked(entities.listEntities).mockReset();
});

// These screens count in rial; the shell sets the currency once `/v1/site/info` has answered.
beforeEach(() => {
	session.currency = 'IRR';
});

describe('what a buyer sees', () => {
	const published = new Set(['c1']);

	it('a product needs its own switch and a published category', () => {
		expect(hiddenBy('shop_product', { published: true, category: 'c1' }, published)).toEqual([]);
		expect(hiddenBy('shop_product', { published: false, category: 'c2' }, published)).toEqual(['unpublished', 'category']);
		// With no category chosen yet it goes into the published one made for it.
		expect(hiddenBy('shop_product', { published: true }, published)).toEqual([]);
		// Who may not read categories is told nothing about them.
		expect(hiddenBy('shop_product', { published: true, category: 'c2' }, null)).toEqual([]);
	});

	it('a category and a delivery method need their own switch', () => {
		expect(hiddenBy('shop_category', {}, null)).toEqual(['unpublished']);
		expect(hiddenBy('shop_delivery_method', { active: false }, null)).toEqual(['inactive']);
		expect(hiddenBy('shop_delivery_method', { active: true }, null)).toEqual([]);
	});
});

describe('an address made from a name', () => {
	it('takes the Latin words and digits, and numbers a name that has none', () => {
		expect(slugOf('قاب Galaxy A۵۵')).toBe('galaxy-a55');
		expect(slugOf('لیوان ۲')).toBe('');
		expect(freeName('', 'p', new Set(['p-1']))).toBe('p-2');
		expect(freeName('mug', 'p', new Set())).toBe('mug');
		expect(freeName('mug', 'p', new Set(['mug', 'mug-2']))).toBe('mug-3');
	});
});

describe('a product card', () => {
	const names = { c1: 'قاب گوشی' };

	it('writes the price in the site\'s currency: euros on a euro site, bare while it is not known', () => {
		const names2 = { c1: 'قاب گوشی' };
		session.currency = 'EUR';
		expect(productCard(product('p1', {}), names2).value).toContain('€');
		expect(productCard(product('p1', {}), names2).value).not.toMatch(/ریال|تومان/);
		session.currency = '';
		expect(productCard(product('p1', {}), names2).value).not.toMatch(/€|ریال|تومان/);
		session.currency = 'IRR';
	});

	it('shows the first photo, the category, the price in rials and both states', () => {
		const card = productCard(product('p1', { photos: [{ image: 'm-1', alt: 'از جلو' }, { image: 'm-2', alt: 'از پشت' }] }), names);
		expect(card).toEqual({
			id: 'p1',
			title: 'کالای p1',
			image: '/media/m-1?w=480',
			alt: 'از جلو',
			note: 'قاب گوشی',
			value: '۱٬۲۵۰٬۰۰۰ ریال',
			badges: [
				{ text: 'موجود', tone: 'success' },
				{ text: 'منتشرشده', tone: 'success' }
			]
		});
	});

	it('a zero price reads as the public page does, not as "0 rial"', () => {
		expect(productCard(product('p0', { price_rial: 0 }), names).value).toBe(SHOP.priceCall);
	});

	it('says out of stock and draft in words, and has no photo address without a photo', () => {
		const card = productCard(product('p2', { in_stock: false, published: false }), names);
		expect(card.image).toBeNull();
		expect(card.badges).toEqual([{ text: 'ناموجود', tone: 'warning' }, { text: 'پیش‌نویس' }]);
	});

	it('names a missing category and survives a row with no name or price', () => {
		const card = productCard(row('p3', { category: 'gone' }), names);
		expect(card.note).toBe(SHOP.noCategory);
		expect(card.title).toBe('p3');
		expect(card.value).toBe('');
	});

	it('the first photo is the first item that names a stored file', () => {
		expect(firstPhoto({ photos: [{ image: '', alt: 'خالی' }, { alt: 'بی‌عکس' }, { image: 'm-9' }] })).toEqual({ image: 'm-9', alt: '' });
		expect(firstPhoto({ photos: 'x' })).toBeNull();
		expect(firstPhoto({})).toBeNull();
	});
});

describe('the list around the cards', () => {
	const rows = [product('a'), product('b', { category: 'c2' }), product('c')];

	it('narrows to one category, or keeps everything', () => {
		expect(inCategory(rows, 'c1').map((r) => r.id)).toEqual(['a', 'c']);
		expect(inCategory(rows, '')).toBe(rows);
		expect(inCategory(rows, 'none')).toEqual([]);
	});

	it('counts in Persian digits, and says «از» only when narrowed', () => {
		expect(countLine(12, 12)).toBe('۱۲ کالا');
		expect(countLine(3, 12)).toBe('۳ از ۱۲ کالا');
	});
});

describe('rows of the categories and requests tables', () => {
	const status: FieldSchema = { type: 'string', enum: ['new', 'contacted', 'done'], 'x-labels': ['تازه', 'تماس گرفته شد', 'انجام شد'] };

	it('a request shows who, which product, one line of the message, the status in words and when', () => {
		const r = row('r1', { name: 'خریدار نمونه', phone: '09120000000', product: 'p1', message: 'سلام،\nرنگ   مشکی موجود است؟', status: 'contacted' });
		expect(requestRow(r, { p1: 'قاب مشکی' }, status, 'حذف‌شده').cells).toEqual({
			name: { state: 'value', value: 'خریدار نمونه' },
			product: { state: 'value', value: 'قاب مشکی' },
			message: { state: 'value', value: 'سلام، رنگ مشکی موجود است؟' },
			status: { state: 'value', value: 'تماس گرفته شد' },
			updated_at: { state: 'value', value: '2026-12-07T08:30:00Z' }
		});
	});

	it('the phone number is not a column of the list', () => {
		const r = row('r1', { name: 'خریدار نمونه', phone: '09120000000', message: '' });
		expect(JSON.stringify(requestRow(r, {}, status, 'حذف‌شده'))).not.toContain('09120000000');
	});

	it('a request with no product, a removed product, no message and no status', () => {
		const none = requestRow(row('r2', { name: 'الف' }), {}, status, 'حذف‌شده').cells;
		expect(none.product).toEqual({ state: 'value', value: null });
		expect(none.message).toEqual({ state: 'value', value: null });
		expect(none.status).toEqual({ state: 'value', value: 'تازه' });
		expect(requestRow(row('r3', { name: 'ب', product: 'gone' }), {}, status, 'حذف‌شده').cells.product).toEqual({ state: 'value', value: 'حذف‌شده' });
	});

	it('a long message is cut to one short line', () => {
		const long = 'کلمه '.repeat(60);
		const cut = excerpt(long);
		expect(cut.length).toBeLessThanOrEqual(81);
		expect(cut.endsWith('…')).toBe(true);
		expect(excerpt('کوتاه')).toBe('کوتاه');
	});

	it('an enum value without a label stays as it is', () => {
		expect(enumLabel(status, 'later')).toBe('later');
		expect(enumLabel(undefined, 'new')).toBe('new');
		expect(enumLabel(status, 3)).toBe('');
	});

	it('a category shows how many attributes it has and whether it is published', () => {
		const c = categoryRow(row('c1', { name: 'قاب گوشی', attributes: [{ key: 'color' }, { key: 'model' }], published: true })).cells;
		expect(c.name.state === 'value' && c.name.value).toBe('قاب گوشی');
		expect(c.attributes).toEqual({ state: 'value', value: '۲ ویژگی' });
		expect(c.status).toEqual({ state: 'value', value: 'منتشرشده' });
		const bare = categoryRow(row('c2', { name: 'شارژر' })).cells;
		expect(bare.attributes).toEqual({ state: 'value', value: SHOP.noAttributes });
		expect(bare.status).toEqual({ state: 'value', value: 'پیش‌نویس' });
	});
});

describe('reading the shop', () => {
	it('knows the shop only while its module is on', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		expect(Object.keys((await shopInfo()) ?? {})).toEqual(['shop_category', 'shop_product', 'shop_request']);
		vi.mocked(mods.modules).mockResolvedValue([shop(false)]);
		expect(await shopInfo()).toBeNull();
		vi.mocked(mods.modules).mockResolvedValue([]);
		expect(await shopInfo()).toBeNull();
	});

	it('follows the cursor to the last page, passing the search on, and gathers the names', async () => {
		vi.mocked(entities.listEntities)
			.mockResolvedValueOnce({ items: [product('a')], next: 'n1', ref_titles: { c1: 'قاب گوشی' } })
			.mockResolvedValueOnce({ items: [product('b')], next: null, ref_titles: { c2: 'شارژر' } });
		const out = await listUpTo('shop_product', 'قاب');
		expect(out.items.map((r) => r.id)).toEqual(['a', 'b']);
		expect(out.refTitles).toEqual({ c1: 'قاب گوشی', c2: 'شارژر' });
		expect(out.capped).toBe(false);
		expect(vi.mocked(entities.listEntities).mock.calls).toEqual([
			['shop_product', { q: 'قاب', after: undefined, limit: PAGE }],
			['shop_product', { q: 'قاب', after: 'n1', limit: PAGE }]
		]);
	});

	it('stops at the cap and says so', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [product('a')], next: 'more' });
		const out = await listUpTo('shop_product', '', 2);
		expect(out.items).toHaveLength(2);
		expect(out.capped).toBe(true);
		expect(vi.mocked(entities.listEntities)).toHaveBeenCalledTimes(2);
	});
});

describe('the products screen', () => {
	const answer = (products: EntityRow[], categories: EntityRow[]) =>
		vi.mocked(entities.listEntities).mockImplementation(async (type) =>
			type === 'shop_product' ? { items: products, next: null, ref_titles: {} } : { items: categories, next: null }
		);
	const cats = [row('c1', { name: 'قاب گوشی' }), row('c2', { name: 'شارژر' })];

	it('draws one linked card per product, with its count', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		answer([product('p1', { name: 'قاب مشکی' }), product('p2', { name: 'شارژر دیواری', category: 'c2', in_stock: false })], cats);
		render(Products);
		const list = await screen.findByRole('list', { name: SHOP.list });
		const items = within(list).getAllByRole('listitem');
		expect(items).toHaveLength(2);
		expect(within(items[0]).getByRole('link', { name: 'قاب مشکی' })).toHaveAttribute('href', '/admin/shop/products/p1');
		expect(within(items[0]).getByText('قاب گوشی')).toBeInTheDocument();
		expect(within(items[1]).getByText('ناموجود')).toBeInTheDocument();
		expect(screen.getByText('۲ کالا')).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SHOP.newProduct })).toBeInTheDocument();
	});

	it('teaches an empty shop: the first product, with no category to make first', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		answer([], []);
		render(Products);
		expect(await screen.findByText(SHOP.emptyTitle)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SHOP.firstProduct })).toBeInTheDocument();
		expect(screen.getByRole('button', { name: SHOP.newProduct })).toBeInTheDocument();
		expect(screen.queryByRole('search')).toBeNull();
	});

	it('says the shop is off instead of asking for its data', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop(false)]);
		render(Products);
		expect(await screen.findByText(SHOP.off)).toBeInTheDocument();
		await waitFor(() => expect(vi.mocked(entities.listEntities)).not.toHaveBeenCalled());
	});
});

// The product list's search reads the name only (the list query matches the title),
// so no wording of this screen may offer a search by code.
describe('the words about searching the products', () => {
	it.each([
		['fa', SHOP, /(^|\s)کد(ش|شان)?(\s|\.|$)/],
		['en', EN_SHOP, /\bcode\b/],
		['pt', PT_SHOP, /código/]
	])('%s offers the name only', (_, m, code) => {
		expect(m.searchHint).not.toMatch(code);
		expect(m.capped('۲')).not.toMatch(code);
	});
});
