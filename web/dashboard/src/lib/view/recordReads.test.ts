import '@testing-library/jest-dom/vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { forgetModules } from '$lib/api/modules';
import { NETWORK_ERROR } from '$lib/api';
import { KIT_DATA } from '$lib/messages/kit-data';
import { MONEY } from '$lib/messages/money';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import DataTable from '$lib/components/data/DataTable.svelte';
import { cellText } from '$lib/components/data/format';
import { startsWith, type TableQuery } from '$lib/components/data/table';
import ListDetail from '$lib/components/patterns/ListDetail.svelte';
import { apiReads } from './apiReads';
import { shownOf } from './recordReads';

/** An invented record type with one field of each kind a list must show. */
const TOY = {
	kind: 'record',
	type: 'toy',
	version: 1,
	label: 'اسباب‌بازی',
	label_plural: 'اسباب‌بازی‌ها',
	title_field: 'name',
	hint: '',
	description: '',
	schema: {
		type: 'object',
		'x-order': ['name', 'colour', 'maker', 'price', 'sold', 'made_on', 'parts', 'phone', 'note'],
		properties: {
			name: { type: 'string', 'x-label': 'نام' },
			colour: { type: 'string', enum: ['red', 'blue'], 'x-labels': ['قرمز', 'آبی'], default: 'red', 'x-label': 'رنگ' },
			maker: { type: 'string', 'x-ref': 'maker', 'x-label': 'سازنده' },
			price: { type: 'integer', 'x-label': 'قیمت' },
			sold: { type: 'boolean', 'x-label': 'فروخته' },
			made_on: { type: 'string', 'x-widget': 'date', 'x-label': 'روز' },
			parts: { type: 'array', 'x-label': 'تکه‌ها' },
			phone: { type: 'string', 'x-type': 'phone', 'x-widget': 'text', 'x-label': 'تلفن' },
			note: { type: 'string', 'x-widget': 'textarea', 'x-label': 'یادداشت' },
			secret: { type: 'string', 'x-hidden': true }
		}
	}
};
const ROW = { id: 'a', version: 3, updated_at: '2026-12-30T10:00:00.000Z', data: { name: 'توپ', maker: 'm1', price: 1200, sold: true, made_on: '2026-12-22', parts: ['x'], phone: '09120000001', note: 'یادداشتِ بلند', secret: 's' } };

let urls: string[];
let perms: string[];
let enabled: boolean;
let list: { status: number; body: unknown };

beforeEach(() => {
	forgetModules();
	urls = [];
	perms = ['*:*'];
	enabled = true;
	list = { status: 200, body: { items: [ROW], next: 'n1', ref_titles: { m1: 'کارگاه' } } };
	const answer = (url: string): { status: number; body: unknown } => {
		if (url === '/v1/modules') return { status: 200, body: [{ id: 'toys', version: '1', label: 't', enabled, reason: null, entities: [TOY] }] };
		if (url === '/v1/auth/me') return { status: 200, body: { sub: 'u', username: 'u', perms } };
		if (url === '/v1/entities/toy/a') return { status: 200, body: ROW };
		if (url === '/v1/entities/toy/a/revisions')
			return { status: 200, body: { items: [{ at: ROW.updated_at, actor: 'u1', actor_name: 'سارا', event: 'updated', version: 3, data: ROW.data }] } };
		if (url.startsWith('/v1/entities/')) return list;
		throw new Error(url);
	};
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string) => {
			urls.push(url);
			const a = answer(url);
			return new Response(JSON.stringify(a.body), { status: a.status, headers: { 'content-type': 'application/json' } });
		})
	);
});
afterEach(() => vi.unstubAllGlobals());

const read = (from: string, where: Record<string, string>) => apiReads().records({ from, where });
const page = { limit: 25, filters: [], columns: [] };

describe('a document that names a record type', () => {
	it('gets its fields in the order of its form, each as a person reads it', async () => {
		const src = await read('entities.list', { type: 'toy' });
		const got = await src.load(page, '');
		const cols = src.entity.columns;
		expect(cols.map((c) => c.key)).toEqual(['name', 'colour', 'maker', 'price', 'sold', 'made_on', 'parts', 'phone', 'note', 'updated_at']);
		const said = Object.fromEntries(cols.map((c) => [c.key, cellText(got.rows[0].cells[c.key], c.kind)]));
		expect(said).toMatchObject({ name: 'توپ', colour: 'قرمز', maker: 'کارگاه', price: '۱٬۲۰۰', sold: KIT_DATA.yes });
		expect(said.made_on).toBe('۱ دی');
		expect(got.rows[0]).toMatchObject({ key: 'a', version: 3 });
		expect(JSON.stringify(got.rows)).not.toContain('secret');
		expect(got.next).toBe('n1');
	});

	it('keeps an amount as it is stored, in the list and in the history: it is written where it is drawn', async () => {
		const price = TOY.schema.properties.price as Record<string, unknown>;
		price['x-money'] = true;
		try {
			// The site's currency is not known when the rows come.
			session.currency = '';
			const src = await read('entities.list', { type: 'toy' });
			const { kind } = src.entity.columns.find((c) => c.key === 'price')!;
			const cell = (await src.load(page, '')).rows[0].cells.price;
			const then = (await src.loadHistory!('a'))[0].cells.price;
			for (const c of [cell, then]) {
				session.currency = '';
				expect(cellText(c, kind)).toBe(MONEY.unknown);
				session.currency = 'IRR';
				expect(cellText(c, kind)).toBe(showAmount(1200, 'IRR', 'rial'));
			}
		} finally {
			delete price['x-money'];
			session.currency = '';
		}
	});

	it('asks the record route, its search, its pages and its one order, and nothing else', async () => {
		const src = await read('entities.list', { type: 'toy' });
		await src.load(page, '');
		await src.load({ ...page, after: 'n1', sort: 'updated_at', desc: true }, 'توپ');
		await src.load({ ...page, sort: 'price' }, '');
		const asked = urls.filter((u) => u.startsWith('/v1/entities/'));
		expect(asked).toEqual([
			'/v1/entities/toy?limit=25',
			`/v1/entities/toy?q=${encodeURIComponent('توپ')}&after=n1&limit=25&sort=updated_at&desc=true`,
			'/v1/entities/toy?limit=25'
		]);
		expect(new Set(urls)).toEqual(new Set(['/v1/modules', '/v1/auth/me', ...asked]));
	});

	it('with its module off says what the record route says', async () => {
		enabled = false;
		list = { status: 404, body: { code: 'module.disabled', status: 404 } };
		await expect(read('entities.list', { type: 'toy' })).rejects.toThrow('این بخش فعال نیست.');
	});

	it('without the right says so, and without a connection too', async () => {
		perms = [];
		list = { status: 403, body: { code: 'auth.forbidden', status: 403 } };
		const src = await read('entities.list', { type: 'toy' });
		const said = await src.load(page, '').then(
			() => '',
			(e: Error) => e.message
		);
		expect(said).not.toBe('');
		expect(said).not.toBe(NETWORK_ERROR);
		vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('down')));
		await expect(src.load(page, '')).rejects.toThrow(NETWORK_ERROR);
	});

	it('offers writing only to who may write', async () => {
		expect((await read('entities.list', { type: 'toy' })).entity.commands).toEqual({ create: 'toy.create', update: 'toy.update', delete: 'toy.delete' });
		perms = ['toy:read'];
		const reader = await read('entities.list', { type: 'toy' });
		expect(reader.entity.commands).toEqual({});
		expect(reader.run ?? reader.loadValue).toBeUndefined();
	});

	it('one row comes with its value, its title and its history', async () => {
		const src = await read('entities.row', { type: 'toy', key: 'a' });
		expect(src.row).toEqual({ id: 'a', version: 3, value: ROW.data, title: 'توپ' });
		const [h] = await src.loadHistory!('a');
		expect(h).toMatchObject({ version: 3, actor: 'سارا', event: 'updated' });
		// Its colour was never said: the default shows now, not in what was stored that day.
		expect(h.cells.colour).toEqual({ state: 'value', value: null });
		expect((await src.load(page, '')).rows[0].cells.colour).toEqual({ state: 'value', value: 'قرمز' });
		expect((await read('entities.row', { type: 'toy' })).row).toBeUndefined();
	});

	it('a phone and long text start closed, and open under «columns»', async () => {
		const src = await read('entities.list', { type: 'toy' });
		for (const [component, props] of [
			[DataTable, { label: 'x', columns: src.entity.columns, load: (q: TableQuery) => src.load(q, '') }],
			[ListDetail, { entity: src.entity, load: src.load }]
		] as const) {
			const { unmount } = render(component as typeof DataTable, props as never);
			expect(await screen.findByText('توپ')).toBeInTheDocument();
			for (const closed of ['09120000001', 'یادداشتِ بلند']) expect(screen.queryByText(closed)).toBeNull();
			for (const name of ['تلفن', 'یادداشت', 'تکه‌ها']) expect(screen.queryByRole('columnheader', { name })).toBeNull();
			await fireEvent.click(screen.getByRole('button', { name: KIT_DATA.columns }));
			await fireEvent.click(screen.getByRole('checkbox', { name: 'تلفن' }));
			expect(await screen.findByText('09120000001')).toBeInTheDocument();
			unmount();
		}
	});

	it('a table whose columns are all closed still starts with one', () => {
		const c = (key: string, more = {}) => ({ key, label: key, kind: 'text' as const, ...more });
		expect(startsWith([c('a', { folded: true }), c('b', { folded: true })])).toEqual(['a']);
		expect(startsWith([c('a', { mask: 'hidden' }), c('b', { folded: true }), c('c')])).toEqual(['c']);
		expect(startsWith([c('a', { mask: 'hidden' })])).toEqual([]);
	});

	it('the table offers no filter the route cannot do', async () => {
		const src = await read('entities.list', { type: 'toy' });
		const { unmount } = render(DataTable, { label: 'x', columns: src.entity.columns, load: (q) => src.load(q, '') });
		expect(await screen.findByText('توپ')).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: KIT_DATA.addFilter })).toBeNull();
		expect(screen.getByRole('button', { name: KIT_DATA.columns })).toBeInTheDocument();
		unmount();
		render(DataTable, { label: 'x', columns: [{ key: 'name', label: 'نام', kind: 'text' }], load: (q) => src.load(q, '') });
		expect(await screen.findByRole('button', { name: KIT_DATA.addFilter })).toBeInTheDocument();
	});
});

it('writes a Jalali month in words where the schema says it is one, and only there', () => {
	expect(shownOf({ type: 'string', 'x-month': true }, '1405-10')).toBe('دی ۱۴۰۵');
	expect(shownOf({ type: 'string', 'x-month': true }, 'بعداً')).toBe('بعداً');
	expect(shownOf({ type: 'string' }, '1405-10')).toBe('1405-10');
	expect(shownOf({ type: ['string', 'null'], 'x-month': true }, null)).toBeNull();
});
