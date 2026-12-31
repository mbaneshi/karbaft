import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn(), replaceState: vi.fn() }));
import { forgetModules } from '$lib/api/modules';
import { ENTITIES } from '$lib/messages/entities';
import { PATTERNS } from '$lib/messages/patterns';
import { PUBLISH } from '$lib/messages/publish';
import { page } from '$lib/testing/page.svelte';
import Within from '$lib/testing/Within.svelte';
import { toasts } from '$lib/components';
import { goto } from '$app/navigation';
import Form from './[type]/[id]/+page.svelte';

/** The page's layout, which begins it anew for each record. */
const layouts = import.meta.glob('./[[]type]/[[]id]/+layout.svelte', { eager: true, import: 'default' });
const shown = { layout: Object.values(layouts)[0], page: Form } as never;

/**
 * From record A to record B before A has answered, and A's answer comes last. The form at B's address must stay
 * B's: a save goes to B, and where both have the same version the server cannot tell. The network answers when
 * the test says so; nothing of the page is replaced.
 */
type Held = { url: string; answer: (body: unknown, status?: number) => Promise<void> };
let held: Held[];
let hold: (url: string) => boolean;
let answers: (url: string, body: Record<string, unknown>) => unknown;
/** Writes wait for the test's word too. */
let slow: boolean;
let wrote: { url: string; body: unknown }[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const settled = async () => {
	for (let i = 0; i < 4; i++) await new Promise((done) => setTimeout(done, 5));
	await tick();
};

beforeEach(() => {
	forgetModules();
	[held, hold, wrote, slow] = [[], () => false, [], false];
	vi.mocked(goto).mockClear();
	vi.spyOn(toasts, 'show');
	answers = () => undefined;
	vi.stubGlobal(
		'fetch',
		vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
			const u = new URL(String(input), 'http://site.test');
			const url = u.pathname.replace(/^\/v1\//, '') + u.search;
			const body = init?.body ? (JSON.parse(String(init.body)) as Record<string, unknown>) : {};
			const key = init?.body ? `${url} ${JSON.stringify(body)}` : url;
			const write = ['PUT', 'PATCH', 'DELETE'].includes(init?.method ?? '') || (init?.method === 'POST' && url.startsWith('entities/'));
			if (write) wrote.push({ url, body });
			if (write && !slow) return Promise.resolve(json({ version: 9 }));
			if (write || hold(key))
				return new Promise<Response>((done) =>
					held.push({
						url: write ? `${init!.method} ${url}` : key,
						answer: async (b, status) => {
							done(json(b, status));
							await settled();
						}
					})
				);
			if (url === 'auth/me') return Promise.resolve(json({ sub: 'u1', username: 'boss', perms: ['*:*'] }));
			return Promise.resolve(json(answers(url, body) ?? { items: [], next: null }));
		})
	);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
});
const waiting = (part: string) => waitFor(() => {
	const h = held.find((x) => x.url.includes(part));
	expect(h, `asked for ${part}`).toBeTruthy();
	return h!;
});
const go = async (params: Record<string, string>, at = '/admin/') => {
	page.params = params;
	page.url = new URL(`http://x${at}`);
	await tick();
};

const schema = { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } };
const record = (type: string) => ({ type, label: 'یادداشت', label_plural: 'یادداشت‌ها', title_field: 'title', schema });
const modules = (id: string, ...types: string[]) => [{ id, version: '1', label: id, enabled: true, reason: null, settings: [], entities: types.map(record) }];
const row = (id: string) => ({ id, version: 1, data: { title: `متن ${id}` }, updated_at: '' });
const titleField = () => screen.getAllByLabelText('عنوان', { exact: false })[0] as HTMLInputElement;

describe("one record's slow answer", () => {
	beforeEach(async () => {
		answers = (url) => (url === 'modules' ? modules('notes', 'note') : undefined);
		hold = (url) => /^entities\/note\/[ab]$/.test(url);
		await go({ type: 'note', id: 'a' });
		render(Within, shown);
	});

	it('does not fill the form of the next: what is saved to B is what B held', async () => {
		const a = await waiting('note/a');
		await go({ type: 'note', id: 'b' });
		await (await waiting('note/b')).answer(row('b'));
		await waitFor(() => expect(titleField().value).toBe('متن b'));
		await a.answer(row('a'));
		expect(titleField().value).toBe('متن b');
		await fireEvent.input(titleField(), { target: { value: `${titleField().value} ۲` } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(wrote).toHaveLength(1));
		expect(wrote[0]).toMatchObject({ url: 'entities/note/b', body: { data: { title: 'متن b ۲' }, version: 1 } });
	});

	it('does not open the form while the next is still being read', async () => {
		const a = await waiting('note/a');
		await go({ type: 'note', id: 'b' });
		const b = await waiting('note/b');
		await a.answer(row('a'));
		expect(screen.queryAllByLabelText('عنوان', { exact: false })).toEqual([]);
		await b.answer(row('b'));
		await waitFor(() => expect(titleField().value).toBe('متن b'));
	});

	it('nor lays its refusal over it', async () => {
		const a = await waiting('note/a');
		await go({ type: 'note', id: 'b' });
		await (await waiting('note/b')).answer(row('b'));
		await waitFor(() => expect(titleField().value).toBe('متن b'));
		await a.answer({ title: 'no', status: 404, code: 'entity.not_found', detail: 'no' }, 404);
		expect(titleField().value).toBe('متن b');
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('back and forward: each address has its own record, in whatever order the answers come', async () => {
		const first = await waiting('note/a');
		await go({ type: 'note', id: 'b' });
		const onB = await waiting('note/b');
		// Back at A: its first question is still on the way, and one is enough.
		await go({ type: 'note', id: 'a' });
		await onB.answer(row('b'));
		expect(screen.queryAllByLabelText('عنوان', { exact: false })).toEqual([]);
		await first.answer(row('a'));
		await waitFor(() => expect(titleField().value).toBe('متن a'));
		// Forward to B, and back once more before it has answered.
		await go({ type: 'note', id: 'b' });
		await waitFor(() => expect(held).toHaveLength(3));
		await go({ type: 'note', id: 'a' });
		await waitFor(() => expect(held).toHaveLength(4));
		await held[3].answer(row('a'));
		await waitFor(() => expect(titleField().value).toBe('متن a'));
		await held[2].answer(row('b'));
		expect(titleField().value).toBe('متن a');
	});
});

it("a new record from the service's form (\"who does it\") stays empty and of its own kind when the service answers late", async () => {
	answers = (url) => (url === 'modules' ? modules('appointments', 'service', 'provider_service') : undefined);
	hold = (url) => url === 'entities/service/s1';
	await go({ type: 'service', id: 's1' });
	render(Within, shown);
	const service = await waiting('service/s1');
	await go({ type: 'provider_service', id: 'new' });
	await waitFor(() => expect(titleField().value).toBe(''));
	await service.answer(row('s1'));
	expect(titleField().value).toBe('');
	expect(wrote).toEqual([]);
});

/** A is saved, published or deleted on a slow line; the person is at B, which is open, when the answer comes. */
describe('the answer to a write comes when another record is open', () => {
	const published = { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' }, published: { type: 'boolean', 'x-label': 'منتشر' } } };
	const post = (id: string) => ({ ...row(id), data: { title: `متن ${id}`, published: false } });
	const button = (name: string) => screen.getAllByRole('button', { name })[0];
	const said = () => vi.mocked(toasts.show).mock.calls.map(([text]) => text);
	const type = (v: string) => fireEvent.input(titleField(), { target: { value: v } });
	async function open(id: string) {
		await go({ type: 'note', id });
		if (id === 'new') return waitFor(() => expect(titleField().value).toBe(''));
		await waitFor(() => expect(titleField().value).toBe(`متن ${id}`));
	}
	beforeEach(async () => {
		answers = (url) => (url === 'modules' ? modules('notes', 'note').map((m) => ({ ...m, entities: m.entities.map((e) => ({ ...e, schema: published })) })) : /^entities\/note\/[ab]$/.test(url) ? post(url.slice(-1)) : undefined);
		slow = true;
		page.params = { type: 'note', id: 'a' };
		render(Within, shown);
		await waitFor(() => expect(titleField().value).toBe('متن a'));
	});

	it('saved: publishing B sends what B holds', async () => {
		await type('متن a ۲');
		await fireEvent.click(button('ذخیره'));
		const save = await waiting('PUT entities/note/a');
		await open('b');
		await save.answer({ version: 1 });
		expect(screen.getByRole('heading', { level: 1 }).textContent).toContain('متن b');
		await fireEvent.click(button(PUBLISH.publish));
		await waiting('PUT entities/note/b');
		expect(wrote[1]).toMatchObject({ url: 'entities/note/b', body: { data: { title: 'متن b', published: true } } });
		// What became of A is said, by its name.
		expect(said()).toContain(`متن a: ${ENTITIES.saved}`);
	});

	it('saved: a new record being typed is not left', async () => {
		await type('متن a ۲');
		await fireEvent.click(button('ذخیره'));
		const save = await waiting('PUT entities/note/a');
		await open('new');
		await type('تازه، نیمه‌کاره');
		await save.answer({ version: 2 });
		expect(goto).not.toHaveBeenCalled();
		expect(titleField().value).toBe('تازه، نیمه‌کاره');
	});

	it('created: another record being typed is not left', async () => {
		await open('new');
		await type('اولی');
		await fireEvent.click(button('ذخیره'));
		const create = await waiting('POST entities/note');
		await open('b');
		await type('متن b، نیمه‌کاره');
		await create.answer({ id: 'n1', version: 1 });
		expect(goto).not.toHaveBeenCalled();
		expect(titleField().value).toBe('متن b، نیمه‌کاره');
	});

	it('deleted: B stays open', async () => {
		await fireEvent.click(button(PATTERNS.delete));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.confirmYes }));
		const gone = await waiting('DELETE entities/note/a');
		await open('b');
		await gone.answer({});
		expect(goto).not.toHaveBeenCalled();
		expect(titleField().value).toBe('متن b');
		expect(said()).toContain(`متن a: ${ENTITIES.deleted}`);
	});

	it('published: the words typed in B stay', async () => {
		await fireEvent.click(button(PUBLISH.publish));
		const publish = await waiting('PUT entities/note/a');
		await open('b');
		await type('متن b، نیمه‌کاره');
		await publish.answer({ version: 2 });
		expect(titleField().value).toBe('متن b، نیمه‌کاره');
		expect(screen.queryByText(PUBLISH.see)).toBeNull();
	});

	it('nobody is moved who left for a page of another kind', async () => {
		await open('new');
		await type('اولی');
		await fireEvent.click(button('ذخیره'));
		const create = await waiting('POST entities/note');
		cleanup();
		await create.answer({ id: 'n1', version: 1 });
		expect(goto).not.toHaveBeenCalled();
		expect(said().some((s) => s.endsWith(`: ${ENTITIES.created}`))).toBe(true);
	});

	it('refused: it is said, by name, and B is not marked', async () => {
		await type('متن a ۲');
		await fireEvent.click(button('ذخیره'));
		const save = await waiting('PUT entities/note/a');
		await open('b');
		await save.answer({ title: 'no', status: 409, code: 'entity.conflict', detail: 'no' }, 409);
		expect(said().some((s) => s.startsWith(`متن a: ${ENTITIES.notSaved} `))).toBe(true);
		expect(screen.queryByRole('alert')).toBeNull();
		expect(titleField().value).toBe('متن b');
	});
});
