import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NETWORK_ERROR, Problem } from '$lib/api';
import { problemMessage } from '$lib/messages';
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
