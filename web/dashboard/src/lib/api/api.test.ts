import { afterEach, describe, expect, it, vi } from 'vitest';
import { chat, turnProgress } from './agent';
import {
	changePassword,
	login,
	logout,
	me,
	requestCode,
	requestPhoneCode,
	revokeSessions,
	setupPassword,
	verifyCode,
	verifyPhone
} from './auth';
import { Problem } from './core';
import { createEntity, deleteEntity, getEntity, listEntities, revisions, updateEntity } from './entities';
import { modules } from './modules';
import { getSettings, putSettings, schema } from './settings';
import { siteInfo, version } from './site';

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
		['siteInfo', () => siteInfo(), 'GET', '/v1/site/info'],
		['version', () => version(), 'GET', '/v1/version'],
		[
			'chat with a turn ref',
			() => chat('salam', null, null, { turnRef: 'turn-1' }),
			'POST',
			'/v1/agent/chat',
			{ text: 'salam', turn_ref: 'turn-1' }
		],
		['turnProgress', () => turnProgress('turn:1'), 'GET', '/v1/agent/turns/turn%3A1'],
		[
			'changePassword',
			() => changePassword('old-pass', 'new-pass-1'),
			'POST',
			'/v1/auth/password',
			{ current: 'old-pass', new: 'new-pass-1' }
		],
		['revokeSessions', () => revokeSessions(), 'POST', '/v1/auth/sessions/revoke'],
		[
			'setupPassword',
			() => setupPassword('tok', 'first-pass-1'),
			'POST',
			'/v1/auth/setup',
			{ token: 'tok', password: 'first-pass-1' }
		],
		['requestCode', () => requestCode('09121234567'), 'POST', '/v1/auth/code', { phone: '09121234567' }],
		[
			'verifyCode',
			() => verifyCode('09121234567', '123456'),
			'POST',
			'/v1/auth/code/verify',
			{ phone: '09121234567', code: '123456' }
		],
		[
			'verifyCode operator',
			() => verifyCode('09121234567', '123456', 'pw'),
			'POST',
			'/v1/auth/code/verify',
			{ phone: '09121234567', code: '123456', password: 'pw' }
		],
		['requestPhoneCode', () => requestPhoneCode('09121234567', { password: 'p' }), 'POST', '/v1/auth/phone', { phone: '09121234567', password: 'p' }],
		[
			'verifyPhone',
			() => verifyPhone('09121234567', '123456'),
			'POST',
			'/v1/auth/phone/verify',
			{ phone: '09121234567', code: '123456' }
		],
		['schema', () => schema(), 'GET', '/v1/schema'],
		['getSettings', () => getSettings('site'), 'GET', '/v1/settings/site'],
		[
			'putSettings',
			() => putSettings('site', { name: 'x' }, 3),
			'PUT',
			'/v1/settings/site',
			{ value: { name: 'x' }, version: 3 }
		],
		['modules', () => modules(), 'GET', '/v1/modules'],
		['getEntity', () => getEntity('note', 'a b'), 'GET', '/v1/entities/note/a%20b'],
		[
			'createEntity',
			() => createEntity('note', { t: 1 }),
			'POST',
			'/v1/entities/note',
			{ data: { t: 1 } }
		],
		[
			'updateEntity',
			() => updateEntity('note', 'x', { t: 1 }, 2),
			'PUT',
			'/v1/entities/note/x',
			{ data: { t: 1 }, version: 2 }
		],
		['deleteEntity', () => deleteEntity('note', 'x', 2), 'DELETE', '/v1/entities/note/x?version=2'],
		['listEntities plain', () => listEntities('note'), 'GET', '/v1/entities/note']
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

describe('listEntities', () => {
	it('builds query', async () => {
		const f = stub(json({ items: [], next: null }));
		await listEntities('note', { q: 'کتاب', after: 'x' });
		expect(f.mock.calls[0][0]).toBe('/v1/entities/note?q=%DA%A9%D8%AA%D8%A7%D8%A8&after=x');
	});
});

describe('revisions', () => {
	it('unwraps the server\'s {items} envelope', async () => {
		const rev = { at: '2026-12-06T10:00:00Z', actor: 'a', event: 'updated', version: 3, data: { t: 1 } };
		const f = stub(json({ items: [rev] }));
		const out = await revisions('note', 'a b');
		expect(f.mock.calls[0][0]).toBe('/v1/entities/note/a%20b/revisions');
		expect(f.mock.calls[0][1].method).toBe('GET');
		expect(out).toEqual([rev]);
	});
});

describe('document commands', () => {
	it('each wrapper posts its command with the kind and id', async () => {
		const { documentHistory, documentGet, documentRevert, documentPin, documentUnpin } = await import('./documents');
		const f = vi.fn().mockImplementation(async () => json({}));
		vi.stubGlobal('fetch', f);
		const sent = () => [f.mock.calls.at(-1)![0], JSON.parse(f.mock.calls.at(-1)![1].body)];
		await documentHistory('page', 'p1', { before: 5, limit: 10 });
		expect(sent()).toEqual(['/v1/commands/document.history', { kind: 'page', id: 'p1', before: 5, limit: 10 }]);
		await documentGet('settings:theme', 'theme', 2);
		expect(sent()).toEqual(['/v1/commands/document.get', { kind: 'settings:theme', id: 'theme', version: 2 }]);
		await documentRevert('page', 'p1', 2, 7);
		expect(sent()).toEqual(['/v1/commands/document.revert', { kind: 'page', id: 'p1', version: 2, base: 7 }]);
		await documentPin('page', 'p1', 2, 'x');
		expect(sent()).toEqual(['/v1/commands/document.pin', { kind: 'page', id: 'p1', version: 2, label: 'x' }]);
		await documentUnpin('page', 'p1', 2);
		expect(sent()).toEqual(['/v1/commands/document.unpin', { kind: 'page', id: 'p1', version: 2 }]);
	});
});
