/** A document names a list's columns; how each is written comes from the record type's schema. */
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ViewNode } from '$lib/api/views';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<object>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<object>()), listEntities: vi.fn(), revisions: vi.fn() }));

import { goto } from '$app/navigation';
import { Problem } from '$lib/api';
import { KIT } from '$lib/messages/kit';
import * as auth from '$lib/api/auth';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { session } from '$lib/session.svelte';
import { apiReads } from './apiReads';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const toy = {
	type: 'toy',
	label: 'اسباب‌بازی',
	label_plural: 'اسباب‌بازی‌ها',
	title_field: 'name',
	schema: {
		type: 'object',
		'x-order': ['name', 'price', 'sold', 'phone'],
		properties: {
			name: { type: 'string', 'x-label': 'نام' },
			price: { type: 'integer', 'x-label': 'قیمت', 'x-money': true },
			sold: { type: 'boolean', 'x-label': 'فروش', 'x-labels': ['رفت', 'ماند'] },
			phone: { type: 'string', 'x-label': 'تلفن', 'x-type': 'phone' }
		}
	}
};
const rows = [{ id: 'a', version: 1, data: { name: 'توپ', price: 12000, sold: false, phone: '09120000000' }, updated_at: '2026-12-01T00:00:00Z' }];

const root = (props: Record<string, unknown> = {}): ViewNode => ({
	id: '',
	type: 'view',
	children: [
		{ id: 'head', type: 'view-head', props: { title: 'اسباب‌بازی‌ها' }, children: [{ id: 'new', type: 'view-action', props: { label: 'تازه', href: '/toys/new', may: 'toy:write' } }] },
		{
			id: 'rows',
			type: 'data-table',
			props: { label: 'اسباب‌بازی‌ها', tools: false, ...props },
			bind: { from: 'entities.list', where: { type: 'toy' } },
			children: [{ id: 'first', type: 'view-action', props: { label: 'اولی', href: '/toys/new' } }]
		}
	]
});
const draw = (props?: Record<string, unknown>) => render(ViewTree, { props: { root: root(props), reads: apiReads() } });
const heads = () => screen.getAllByRole('columnheader').map((h) => h.textContent?.trim());

beforeAll(() => {
	globalThis.ResizeObserver ??= class {
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
});
beforeEach(() => {
	vi.clearAllMocks();
	session.currency = 'IRR';
	vi.mocked(auth.me).mockResolvedValue({ perms: ['toy:read', 'toy:write'] } as never);
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'toys', enabled: true, entities: [toy] }] as never);
	vi.mocked(entities.listEntities).mockResolvedValue({ items: rows, next: null });
});
afterEach(() => {
	session.currency = '';
});

describe('a document’s columns', () => {
	it('shows the named ones in that order, a phone among them open', async () => {
		draw({ columns: ['sold', 'phone', 'name'] });
		await screen.findByText('توپ');
		expect(heads()).toEqual(['فروش', 'تلفن', 'نام']);
	});

	it('heads a column with the words the document gives, and with the field’s own without', async () => {
		draw({ columns: ['name', { field: 'sold', label: 'وضعیت' }] });
		await screen.findByText('توپ');
		expect(heads()).toEqual(['نام', 'وضعیت']);
	});

	it('says a column that is no field, by name', async () => {
		draw({ columns: ['name', 'colour'] });
		expect(await screen.findByText(new RegExp(KIT.unknownColumns('colour')))).toBeTruthy();
		expect(screen.queryByText('توپ')).toBeNull();
	});

	it('without them keeps every field, a phone closed', async () => {
		draw();
		await screen.findByText('توپ');
		expect(heads()).toContain('قیمت');
		expect(heads()).not.toContain('تلفن');
	});

	it('writes money in the site’s currency and a yes/no in the schema’s own words, yes first', async () => {
		draw();
		const row = (await screen.findByText('توپ')).closest('tr')!;
		expect(row.textContent).toContain('۱۲٬۰۰۰ ریال');
		expect(within(row).getByText('ماند')).toBeTruthy();
		expect(row.textContent).not.toContain('رفت');
	});

	it('with nothing says the document’s words and offers its button', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		draw({ emptyTitle: 'چیزی نیست', emptyText: 'بسازید' });
		expect(await screen.findByText('بسازید')).toBeTruthy();
		await fireEvent.click(screen.getByRole('button', { name: 'اولی' }));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/toys\/new$/));
	});

	it('a read that fails can be tried again', async () => {
		vi.mocked(mods.modules).mockRejectedValueOnce(new Error('قطع شد'));
		draw();
		await fireEvent.click(await screen.findByRole('button', { name: KIT.retry }));
		expect(await screen.findByText('توپ')).toBeTruthy();
	});

	it('of a module that is off says the document’s words and draws no button that writes it', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		vi.mocked(entities.listEntities).mockRejectedValue(new Problem({ status: 404, code: 'module.disabled', title: 't', detail: 'd' }));
		draw({ offText: 'این بخش خاموش است' });
		expect(await screen.findByText('این بخش خاموش است')).toBeTruthy();
		expect(screen.queryByRole('button', { name: 'تازه' })).toBeNull();
	});
});

describe('a record’s history', () => {
	it('says a list in full, so a changed label shows', async () => {
		const attribute = { type: 'object', properties: { label: { type: 'string', 'x-label': 'برچسب' } } };
		const bag = { ...toy, type: 'bag', schema: { type: 'object', properties: { parts: { type: 'array', items: { $ref: '#/$defs/Part' } } }, $defs: { Part: attribute } } };
		vi.mocked(mods.modules).mockResolvedValue([{ id: 'toys', enabled: true, entities: [bag] }] as never);
		vi.mocked(auth.me).mockResolvedValue({ perms: ['bag:read'] } as never);
		const at = (version: number, label: string) => ({ version, at: '2026-12-01T00:00:00Z', actor: 'u', event: 'updated', data: { parts: [{ label }] } });
		vi.mocked(entities.revisions).mockResolvedValue([at(2, 'رنگ'), at(1, 'رنک')] as never);
		const source = await apiReads().records({ from: 'entities.list', where: { type: 'bag' } });
		const history = await source.loadHistory!('a');
		expect(history.map((h) => h.cells.parts)).toEqual([
			{ state: 'value', value: 'برچسب: رنگ' },
			{ state: 'value', value: 'برچسب: رنک' }
		]);
	});
});
