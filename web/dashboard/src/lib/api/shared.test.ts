import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { forgetKept, keepUntilWrite, request } from './core';

/** A fetch whose answers the test lets go one by one: `answers[i]` is the i-th call's answer. */
function slowFetch() {
	const calls: { method: string; path: string; send: (body: unknown) => void }[] = [];
	vi.stubGlobal(
		'fetch',
		vi.fn((path: string, init?: { method?: string }) => {
			return new Promise<Response>((resolve) => {
				calls.push({
					method: init?.method ?? 'GET',
					path,
					send: (body) => resolve(new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } }))
				});
			});
		})
	);
	return calls;
}
const flush = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
	forgetKept('x');
	vi.useRealTimers();
});
afterEach(() => vi.unstubAllGlobals());

describe('one question asked twice at once is asked once', () => {
	it('shares a GET that is under way, and gives each asker a copy of its own', async () => {
		const calls = slowFetch();
		const a = request<{ n: number[] }>('GET', '/v1/x');
		const b = request<{ n: number[] }>('GET', '/v1/x');
		await flush();
		expect(calls).toHaveLength(1);
		calls[0].send({ n: [1] });
		const [one, two] = await Promise.all([a, b]);
		one.n.push(2); // the first asker changes its object
		expect(two.n).toEqual([1]);
	});

	it('does not let an ask made AFTER a write ride on a read that began before it', async () => {
		const calls = slowFetch();
		const old = request<{ v: string }>('GET', '/v1/x'); // slow, begun before the write
		const write = request('POST', '/v1/switch', {});
		await flush();
		calls.find((c) => c.method === 'POST')!.send({});
		await write;
		const fresh = request<{ v: string }>('GET', '/v1/x'); // asked after the write
		await flush();
		const gets = calls.filter((c) => c.method === 'GET');
		expect(gets, 'two reads, not one').toHaveLength(2);
		gets[0].send({ v: 'old' });
		gets[1].send({ v: 'new' });
		expect((await old).v).toBe('old');
		expect((await fresh).v).toBe('new');
	});

	it('does not keep the old answer as fresh when a write came in between', async () => {
		const calls = slowFetch();
		const loadX = () => request<{ v: string }>('GET', '/v1/x');
		const first = keepUntilWrite('x', loadX); // begun before the write, slow
		const write = request('POST', '/v1/switch', {});
		await flush();
		calls.find((c) => c.method === 'POST')!.send({});
		await write;
		const second = keepUntilWrite('x', loadX); // after the write: must ask again
		await flush();
		const gets = calls.filter((c) => c.method === 'GET');
		expect(gets).toHaveLength(2);
		gets[0].send({ v: 'old' });
		gets[1].send({ v: 'new' });
		expect((await first).v).toBe('old');
		expect((await second).v).toBe('new');
		// and the next ask, with no write since, takes the kept NEW answer without asking
		expect((await keepUntilWrite('x', loadX)).v).toBe('new');
		expect(calls.filter((c) => c.method === 'GET')).toHaveLength(2);
	});
});

describe('a kept answer is for a while, and for this tab', () => {
	it('gives every asker a copy, the first too', async () => {
		const calls = slowFetch();
		const load = () => request<{ n: number[] }>('GET', '/v1/x');
		const a = keepUntilWrite('x', load);
		await flush();
		calls[0].send({ n: [1] });
		const first = await a;
		first.n.push(99);
		expect((await keepUntilWrite('x', load)).n).toEqual([1]);
	});

	it('is dropped when the tab becomes visible again (others may have changed the site)', async () => {
		const calls = slowFetch();
		const load = () => request<{ v: number }>('GET', '/v1/x');
		const a = keepUntilWrite('x', load);
		await flush();
		calls[0].send({ v: 1 });
		await a;
		document.dispatchEvent(new Event('visibilitychange')); // jsdom: visibilityState is 'visible'
		const b = keepUntilWrite('x', load);
		await flush();
		expect(calls.filter((c) => c.method === 'GET'), 'asked again').toHaveLength(2);
		calls[1].send({ v: 2 });
		expect((await b).v).toBe(2);
	});

	it('is dropped after a minute at the latest', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		const calls = slowFetch();
		const load = () => request<{ v: number }>('GET', '/v1/x');
		const a = keepUntilWrite('x', load);
		await vi.waitFor(() => expect(calls).toHaveLength(1));
		calls[0].send({ v: 1 });
		await a;
		vi.setSystemTime(Date.now() + 59_000);
		await keepUntilWrite('x', load);
		expect(calls).toHaveLength(1); // still kept
		vi.setSystemTime(Date.now() + 2_000);
		const b = keepUntilWrite('x', load);
		await vi.waitFor(() => expect(calls).toHaveLength(2));
		calls[1].send({ v: 2 });
		expect((await b).v).toBe(2);
	});
});
