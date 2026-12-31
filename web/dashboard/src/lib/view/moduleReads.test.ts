import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NETWORK_ERROR, Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
import { forgetModules } from '$lib/api/modules';
import { apiReads } from './apiReads';

/** An invented module read: one value and one list of rows. */
const DECLARED = {
	reads: [{ name: 'toys.month', label: 't', shape: 'scalar', filters: ['shop', 'month'], fields: ['sold', 'owed', 'owing'], route: 'GET /v1/reads/{name}', permission: 'toy:read' }],
	views: []
};

let urls: string[];
let answer: { status: number; body: unknown };

beforeEach(() => {
	urls = [];
	answer = { status: 200, body: { month: { sold: 3, owed: 0 }, owing: [{ unit: 'a' }] } };
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string) => {
			urls.push(url);
			const a = url === '/v1/views' ? { status: 200, body: DECLARED } : answer;
			return new Response(JSON.stringify(a.body), { status: a.status, headers: { 'content-type': 'application/json' } });
		})
	);
});
afterEach(() => vi.unstubAllGlobals());

const item = (from = 'toys.month', where?: Record<string, unknown>) => apiReads().item({ from, where }) as Promise<Record<string, unknown>>;
const problem = (status: number, code: string) => ({ status, body: { status, code, title: code, detail: code } });

describe("a module's declared read in a screen document", () => {
	it('is one item: the fields of its value, and its rows by name', async () => {
		expect(await item()).toEqual({ sold: 3, owed: 0, owing: [{ unit: 'a' }] });
	});

	it('is narrowed by what the document says, an empty filter not sent', async () => {
		await item('toys.month', { shop: 'a b', month: 7, days: '' });
		expect(urls).toEqual(['/v1/views', '/v1/reads/toys.month?shop=a+b&month=7']);
	});

	it('with no value and no rows gives no field and an empty list', async () => {
		answer.body = { month: null, owing: [] };
		expect(await item()).toEqual({ owing: [] });
	});

	it('asks the list of declared reads once for one drawing', async () => {
		const reads = apiReads();
		await Promise.all([reads.item({ from: 'toys.month' }), reads.item({ from: 'toys.month' })]);
		expect(urls.filter((u) => u === '/v1/views')).toHaveLength(1);
	});

	it.each([
		[403, 'auth.forbidden'],
		[403, 'module.disabled'],
		[500, 'server.error']
	])('says the refusal of the route (%i %s)', async (status, code) => {
		answer = problem(status, code);
		await expect(item()).rejects.toThrow(problemMessage(new Problem({ status, code, title: code, detail: code })));
	});

	it('says the connection when there is no answer', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('offline'))));
		await expect(item()).rejects.toThrow(NETWORK_ERROR);
	});

	it('refuses a name no module declared, and asks no read of it', async () => {
		await expect(item('toys.none')).rejects.toThrow('no read toys.none');
		expect(urls).toEqual(['/v1/views']);
	});
});

/** The same module's list, for a table. */
describe("a module's declared read as a list", () => {
	const LISTED = {
		month: { list: false, schema: { type: 'object', properties: { sold: { type: 'integer' } } } },
		owing: {
			list: true,
			schema: {
				type: 'object',
				'x-order': ['id', 'name', 'unit', 'code', 'day', 'at', 'state', 'phone'],
				properties: {
					id: { type: 'string', 'x-label': 'شناسه' },
					name: { type: 'string', 'x-label': 'نام' },
					unit: { type: 'string', 'x-widget': 'number', 'x-label': 'واحد' },
					code: { type: 'string', 'x-label': 'کد' },
					day: { type: 'string', 'x-widget': 'date', 'x-label': 'روز' },
					at: { type: 'string', 'x-label': 'ساعت' },
					state: { type: 'string', enum: ['due', 'paid'], 'x-labels': ['مانده', 'پرداخت‌شده'], 'x-label': 'وضعیت' },
					phone: { type: 'string', 'x-type': 'phone', 'x-label': 'تلفن' }
				}
			}
		}
	};
	let on: Record<string, unknown>;
	let parts: Record<string, unknown>;

	beforeEach(() => {
		forgetModules();
		on = { id: 'toys', enabled: true, entities: [] };
		parts = LISTED;
		answer.body = { month: { sold: 3 }, owing: [{ id: 'r1', name: 'سارا', unit: '12', code: '4071', day: '2027-01-09', at: '۰۹:۰۰', state: 'due', phone: '0912' }] };
		vi.stubGlobal(
			'fetch',
			vi.fn(async (url: string) => {
				urls.push(url);
				const views = { ...DECLARED, reads: [{ ...DECLARED.reads[0], shape: 'listed', parts }] };
				const a = url === '/v1/views' ? { status: 200, body: views } : url === '/v1/modules' ? { status: 200, body: [on] } : answer;
				return new Response(JSON.stringify(a.body), { status: a.status, headers: { 'content-type': 'application/json' } });
			})
		);
	});

	const query = { limit: 200, filters: [], columns: [] };
	const records = async (where?: Record<string, unknown>) => apiReads().records({ from: 'toys.month', where });

	it('has the fields in their order, by their labels; the id and a phone start closed', async () => {
		const { entity, named } = await records();
		expect(entity.columns.map((c) => [c.key, c.label, !!c.folded])).toEqual([
			['id', 'شناسه', true],
			['name', 'نام', false],
			['unit', 'واحد', false],
			['code', 'کد', false],
			['day', 'روز', false],
			['at', 'ساعت', false],
			['state', 'وضعیت', false],
			['phone', 'تلفن', true]
		]);
		expect(entity.columns.some((c) => c.sortable || c.filterable)).toBe(false);
		expect(named).toBe('name');
		expect(entity.commands).toEqual({});
	});

	it('writes a day in words and a choice by its label, all rows at once, narrowed by the document', async () => {
		const page = await (await records({ past: true, limit: 200 })).load(query, '');
		expect(urls.at(-1)).toBe('/v1/reads/toys.month?past=true&limit=200');
		expect(page.next).toBeNull();
		expect(page.rows.map((r) => r.key)).toEqual(['r1']);
		const shown = Object.fromEntries(Object.entries(page.rows[0].cells).map(([k, c]) => [k, (c as { value?: unknown }).value]));
		expect(shown).toMatchObject({ name: 'سارا', unit: '۱۲', code: '4071', day: 'شنبه ۱۹ دی', at: '۰۹:۰۰', state: 'مانده' });
	});

	it('is off with its module, and asks nothing of it', async () => {
		on.enabled = false;
		await expect(records()).rejects.toMatchObject({ code: 'module.disabled' });
		expect(urls).toEqual(['/v1/modules']);
		// Ended, and still the owner's to read.
		on.locked = { readable: true };
		forgetModules();
		expect((await records()).locked).toBe(true);
	});

	it('says the refusal of the route when the rows are asked', async () => {
		const source = await records();
		answer = problem(403, 'auth.forbidden');
		await expect(source.load(query, '')).rejects.toMatchObject({ code: 'auth.forbidden' });
	});

	it('is no list where there is none, or more than one', async () => {
		parts = { month: LISTED.month };
		await expect(records()).rejects.toThrow('toys.month is no list');
		parts = { owing: LISTED.owing, paid: LISTED.owing };
		await expect(records()).rejects.toThrow('toys.month is no list');
	});
});
