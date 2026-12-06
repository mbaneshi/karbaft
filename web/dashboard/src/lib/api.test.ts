import { afterEach, describe, expect, it, vi } from 'vitest';
import { getSettings, login, logout, me, Problem, putSettings, schema } from './api';

function stub(res: Response) {
	const f = vi.fn().mockResolvedValue(res);
	vi.stubGlobal('fetch', f);
	return f;
}
const json = (body: unknown, status = 200, type = 'application/json') =>
	new Response(JSON.stringify(body), { status, headers: { 'content-type': type } });

afterEach(() => vi.unstubAllGlobals());

describe('api routes', () => {
	const cases: [string, () => Promise<unknown>, string, string, unknown?][] = [
		['login', () => login('a', 'b'), 'POST', '/v1/auth/login', { username: 'a', password: 'b' }],
		['logout', () => logout(), 'POST', '/v1/auth/logout'],
		['me', () => me(), 'GET', '/v1/auth/me'],
		['schema', () => schema(), 'GET', '/v1/schema'],
		['getSettings', () => getSettings('site'), 'GET', '/v1/settings/site'],
		[
			'putSettings',
			() => putSettings('site', { name: 'x' }, 3),
			'PUT',
			'/v1/settings/site',
			{ value: { name: 'x' }, version: 3 }
		]
	];
	for (const [name, call, method, url, body] of cases) {
		it(`${name} calls ${method} ${url}`, async () => {
			const f = stub(json({}));
			await call();
			const [u, init] = f.mock.calls[0];
			expect(u).toBe(url);
			expect(init.method).toBe(method);
			expect(init.credentials).toBe('same-origin');
			if (body) expect(JSON.parse(init.body)).toEqual(body);
		});
	}
});

describe('problem parsing', () => {
	it('parses problem+json 422 with errors', async () => {
		stub(
			json(
				{ type: 'about:blank', title: 'Unprocessable Entity', status: 422, detail: 'bad', errors: { '/name': 'x', '': 'root' } },
				422,
				'application/problem+json'
			)
		);
		const e = await putSettings('site', {}, 1).catch((x) => x);
		expect(e).toBeInstanceOf(Problem);
		expect(e.status).toBe(422);
		expect(e.errors).toEqual({ '/name': 'x', '': 'root' });
	});

	it('parses the stable error code', async () => {
		stub(
			json(
				{ type: '/errors/settings.conflict', code: 'settings.conflict', title: 'Conflict', status: 409, detail: 'd' },
				409,
				'application/problem+json'
			)
		);
		const e = await putSettings('site', {}, 1).catch((x) => x);
		expect(e.code).toBe('settings.conflict');
	});

	it('ignores a non-string code', async () => {
		stub(json({ title: 'x', status: 500, detail: 'd', code: 5 }, 500));
		const e = await me().catch((x) => x);
		expect(e.code).toBeUndefined();
	});

	it('keeps current_version on 409', async () => {
		stub(json({ title: 'Conflict', status: 409, detail: 'd', current_version: 7 }, 409));
		const e = await putSettings('site', {}, 1).catch((x) => x);
		expect(e.current_version).toBe(7);
	});

	it('502 with an HTML body gets a visible Persian detail with the status', async () => {
		stub(new Response('<html>Bad Gateway</html>', { status: 502, statusText: '' }));
		const e = await me().catch((x) => x);
		expect(e).toBeInstanceOf(Problem);
		expect(e.status).toBe(502);
		expect(e.detail).toBe('خطای سرور (502)');
		expect(e.title).not.toBe('');
	});

	it('a null JSON body does not throw a TypeError', async () => {
		stub(json(null, 500));
		const e = await me().catch((x) => x);
		expect(e).toBeInstanceOf(Problem);
		expect(e.detail).toBe('خطای سرور (500)');
	});
});
