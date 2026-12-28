import { render, screen as dom } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/shop/tree'), params: {} } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/daftar', async (orig) => {
	const real = await orig<typeof import('$lib/api/daftar')>();
	return { ...real, catalogue: vi.fn(), browse: vi.fn(), getRow: vi.fn(), rowHistory: vi.fn() };
});
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), getEntity: vi.fn() };
});

import * as auth from '$lib/api/auth';
import * as daftar from '$lib/api/daftar';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { PATTERNS } from '$lib/messages/patterns';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import { readOnlyContext } from '$lib/readOnly';
import type { ModuleInfo } from '$lib/types';
import { VIEWS } from '$lib/view/registry';
import served from '../../../../e2e/fixtures/views.json';
import providers from '../../appointments/tree/screen.json';
import { SHOP } from '../messages';
import { pages } from '../pages';
import Page from './+page.svelte';
import doc from './screen.json';

const NAMES = ['id', 'data.name', 'data.category', 'data.price_rial', 'data.in_stock', 'data.published', 'data.photos'];
const col = (name: string) => ({
	name,
	label: name,
	sql_type: 'TEXT',
	kind: (name === 'data.price_rial' ? 'integer' : name === 'data.in_stock' || name === 'data.published' ? 'boolean' : name === 'data.photos' ? 'json' : 'text') as never,
	nullable: true,
	primary_key: name === 'id',
	mask: 'visible' as const,
	sortable: true,
	foreign_key: null
});
const TABLE = { name: 'shop_shop_product', label: null, class: 'entity' as const, entity_type: 'shop_product', editable: true, owner_screen: null, rows: 1, columns: NAMES.map(col) };
const value = (v: unknown) => ({ state: 'value' as const, value: v });
const ROW = {
	key: 'p1',
	version: 1,
	cells: {
		'data.name': value('قاب'),
		'data.category': value('c1'),
		'data.price_rial': value(0),
		'data.in_stock': value(false),
		'data.published': value(true),
		'data.photos': value([{ image: 'm1', alt: 'از روبه‌رو' }])
	}
};
const schema = {
	type: 'object',
	properties: {
		name: { type: 'string' },
		category: { type: 'string', 'x-ref': 'shop_category' },
		price_rial: { type: 'integer', 'x-money': true },
		in_stock: { type: 'boolean', 'x-labels': ['موجود', 'ناموجود'] },
		published: { type: 'boolean' },
		photos: { type: 'array', items: { $ref: '#/$defs/Photo' } }
	},
	$defs: { Photo: { type: 'object', properties: { image: { type: 'string', 'x-widget': 'image_file' }, alt: { type: 'string' } } } }
};
const ent = (type: string, s: object) => ({ type, label: 'کالا', label_plural: 'کالاها', title_field: 'name', schema: s });

beforeEach(() => {
	vi.resetAllMocks();
	session.currency = 'IRR';
	vi.mocked(mods.modules).mockResolvedValue([
		{ id: 'shop', enabled: true, entities: [ent('shop_product', schema), ent('shop_category', { type: 'object', properties: {} })] } as unknown as ModuleInfo
	]);
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
	vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [TABLE] });
	vi.mocked(daftar.browse).mockResolvedValue({ columns: NAMES, rows: [ROW], next: null });
	vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
		items: type === 'shop_category' ? [{ id: 'c1', version: 1, data: { name: 'قاب‌ها' } }] : [{ id: 'p1', version: 1, data: { name: 'قاب' } }],
		next: null
	}));
});

describe('the product list drawn from data', () => {
	it('its documents name a registered view, a declared read, described properties and pages of the shop', () => {
		for (const d of [doc, providers]) {
			const [node] = d.root.children;
			expect(VIEWS[node.type]).toBeTruthy();
			const read = served.reads.find((r) => r.name === node.bind.from)!;
			for (const filter of Object.keys(node.bind.where)) expect(read.filters).toContain(filter);
			const described = served.views.find((v) => v.type === node.type)!.schema.properties;
			for (const name of Object.keys(node.props)) expect(Object.keys(described)).toContain(name);
		}
		const { rowPage, newPage } = doc.root.children[0].props;
		expect(Object.keys(pages)).toEqual(expect.arrayContaining([rowPage, newPage]));
	});

	it('draws a card from the column kinds: picture, category title, words for zero, named yes and no', async () => {
		render(Page);
		expect(await dom.findByRole('link', { name: 'قاب' })).toHaveAttribute('href', '/shop/products/p1');
		expect(await dom.findAllByText('قاب‌ها')).not.toHaveLength(0);
		expect(dom.getByRole('img', { name: 'از روبه‌رو' })).toHaveAttribute('src', '/media/m1?w=480');
		expect(dom.getByText(showAmount(0, 'IRR', 'rial'))).toBeInTheDocument();
		// Words from the field's own `x-labels`; a field without them keeps its label with yes or no.
		expect(dom.getByText('ناموجود')).toBeInTheDocument();
		expect(dom.getByText('data.published: بله')).toBeInTheDocument();
		// "New" stands in the page's header, once.
		expect(dom.getAllByRole('button', { name: PATTERNS.create('کالا') })).toHaveLength(1);
		expect(dom.getByRole('button', { name: PATTERNS.create('کالا') }).closest('header')).not.toBeNull();
	});

	it('offers nothing to write on a shop that may only be read', async () => {
		render(Page, { context: readOnlyContext() });
		await dom.findByRole('link', { name: 'قاب' });
		expect(dom.queryByRole('button', { name: PATTERNS.create('کالا') })).toBeNull();
	});

	it('says there is no product yet', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Page);
		expect(await dom.findByText(SHOP.emptyTitle)).toBeInTheDocument();
		expect(daftar.browse).not.toHaveBeenCalled();
	});
});
