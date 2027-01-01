import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn(), replaceState: vi.fn() }));
import { jalaliDay } from '$lib/jalali';
import { forgetModules } from '$lib/api/modules';
import { toasts } from '$lib/components';
import { ENTITIES } from '$lib/messages/entities';
import { PATTERNS } from '$lib/messages/patterns';
import { page } from '$lib/testing/page.svelte';
import { session } from '$lib/session.svelte';
import Channels from './channels/+page.svelte';
import { CHANNELS } from '$lib/messages/channels';
import Rent from './charges/+page.svelte';
import Expenses from './charges/Expenses.svelte';
import { money, monthOptions } from './charges/logic';
import Unit from './charges/unit/[id]/+page.svelte';
import { CHARGES } from './charges/messages';
import Week from './content/week/+page.svelte';
import { WEEK } from './content/messages';
import Table from './daftar/t/[table]/+page.svelte';
import OwnPage from '$lib/components/frame/OwnPage.svelte';
import Within from '$lib/testing/Within.svelte';
import { goto } from '$app/navigation';
import StudioList from './studio/+page.svelte';
import ShopEditor from './shop/Editor.svelte';
import { STUDIO } from './studio/messages';
import Settings from './settings/[group]/+page.svelte';
import Studio from './studio/[id]/+page.svelte';

/**
 * Asked again before the first answer is there: another record, another week,
 * another word typed. The first answer comes last. It must not stand on the
 * screen, for the address, the choice and every button are the newer one's.
 * The network answers when the test says so; nothing of the pages is replaced.
 */
/** As the root layout draws every page: anew for each address. */
const inLayout = (page: unknown) => ({ layout: OwnPage, page }) as never;
type Held = { url: string; answer: (body: unknown, status?: number) => Promise<void> };
let held: Held[];
let hold: (url: string) => boolean;
let answers: (url: string, body: Record<string, unknown>) => unknown;
let wrote: { url: string; body: unknown }[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const settled = async () => {
	for (let i = 0; i < 4; i++) await new Promise((done) => setTimeout(done, 5));
	await tick();
};

beforeEach(() => {
	forgetModules();
	[held, hold, wrote] = [[], () => false, []];
	answers = () => undefined;
	session.currency = 'IRR';
	vi.mocked(goto).mockClear();
	vi.stubGlobal(
		'fetch',
		vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
			const u = new URL(String(input), 'http://site.test');
			const url = u.pathname.replace(/^\/v1\//, '') + u.search;
			const body = init?.body ? (JSON.parse(String(init.body)) as Record<string, unknown>) : {};
			const key = init?.body ? `${url} ${JSON.stringify(body)}` : url;
			const write = ['PUT', 'PATCH', 'DELETE'].includes(init?.method ?? '') || (init?.method === 'POST' && url.startsWith('entities/'));
			if (write) wrote.push({ url, body });
			if (write || hold(key))
				return new Promise<Response>((done, no) => {
					// As the real one: who no longer waits gets no answer.
					init?.signal?.addEventListener('abort', () => no(init.signal!.reason));
					held.push({
						url: write ? `${init!.method} ${url}` : key,
						answer: async (b, status) => {
							done(json(b, status));
							await settled();
						}
					});
				});
			if (url === 'auth/me') return Promise.resolve(json({ sub: 'u1', username: 'boss', perms: ['*:*'] }));
			return Promise.resolve(json(answers(url, body) ?? { items: [], next: null }));
		})
	);
});
afterEach(() => {
	cleanup();
	session.currency = '';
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
async function choose(label: string, option: string) {
	const trigger = screen.getByLabelText(label);
	trigger.focus();
	await fireEvent.keyDown(trigger, { key: 'ArrowDown' });
	const item = await screen.findByRole('option', { name: option });
	await fireEvent.pointerMove(item);
	await fireEvent.pointerUp(item);
	await fireEvent.click(item);
}
const row = (id: string) => ({ id, version: 1, data: { title: `متن ${id}` }, updated_at: '' });
const titleField = () => (screen.getAllByLabelText('عنوان', { exact: false })[0] as HTMLInputElement).value;

describe('the first answer comes last', () => {
	it('a group of settings', async () => {
		answers = (url) => (url === 'settings/schema' || url === 'schema' || url === 'settings' ? { groups: ['one', 'two'].map((group) => ({ group, label: group, schema })) } : url === 'modules' ? [] : undefined);
		hold = (url) => /^settings\/(one|two)$/.test(url);
		await go({ group: 'one' });
		render(Within, inLayout(Settings));
		const one = await waiting('settings/one');
		await go({ group: 'two' });
		await (await waiting('settings/two')).answer({ value: { title: 'دو' }, version: 1 });
		await waitFor(() => expect(titleField()).toBe('دو'));
		await one.answer({ value: { title: 'یک' }, version: 1 });
		expect(titleField()).toBe('دو');
	});

	it('a week of the content plan', async () => {
		const week = (first: string) => ({ today: '2999-01-05', days: [0, 1].map((n) => ({ day: `2999-01-${String(Number(first) + n).padStart(2, '0')}`, label: `روز ${Number(first) + n}`, items: [] })), missed: [], posts: [], channel: true, handle: '@sample' });
		hold = (url) => url.startsWith('commands/content.plan.week') && url.includes('day');
		answers = (url) => (url === 'commands/content.plan.week' ? week('05') : url === 'site/info' ? { site_name: '', bale_bot: false } : undefined);
		render(Week);
		await screen.findByText(jalaliDay('2999-01-05'), { exact: false });
		await fireEvent.click(screen.getByRole('button', { name: WEEK.next }));
		const next = await waiting('2999-01-12');
		await fireEvent.click(screen.getByRole('button', { name: WEEK.previous }));
		await (await waiting('2998-12-29')).answer(week('01'));
		await screen.findByText(jalaliDay('2999-01-01'), { exact: false });
		await next.answer(week('12'));
		expect(screen.queryByText(jalaliDay('2999-01-12'), { exact: false })).toBeNull();
	});

	it("a building's expenses", async () => {
		hold = (url) => url.startsWith('commands/charges.expense.list');
		const { rerender } = render(Expenses, { building: 'a' } as never);
		const a = await waiting('"a"');
		await rerender({ building: 'b' } as never);
		await (await waiting('"b"')).answer({ total_rial: 20_000, expenses: [] });
		await screen.findByText(money(20_000));
		await a.answer({ total_rial: 10_000, expenses: [] });
		expect(screen.queryByText(money(10_000))).toBeNull();
	});

	it("a unit's account", async () => {
		answers = (url) => (url.startsWith('entities/charges_unit/') ? { id: 'x', version: 1, data: { label: url.endsWith('a') ? '1' : '2' } } : undefined);
		hold = (url) => url.startsWith('commands/charges.unit.account');
		await go({ id: 'a' });
		render(Unit);
		const a = await waiting('"a"');
		await go({ id: 'b' });
		await (await waiting('"b"')).answer({ balance_rial: 20_000, lines: [] });
		await screen.findByText(money(20_000));
		await a.answer({ balance_rial: 10_000, lines: [] });
		expect(screen.queryByText(money(10_000))).toBeNull();
		expect(screen.getByRole('heading', { level: 1 }).textContent).toContain(CHARGES.unit('۲'));
	});

	it('the people a search finds', async () => {
		answers = (url) => (url.startsWith('overview') ? { services: { sms: { configured: true, providers: [] }, bale: { own_bot: true } } } : url === 'modules' ? modules('channels', 'x') : undefined);
		hold = (url) => /^entities\/crm_contact\?.*q=/.test(url);
		render(Channels);
		await fireEvent.click(await screen.findByRole('button', { name: CHANNELS.newConversation }));
		const field = await screen.findByLabelText(CHANNELS.searchContact);
		await fireEvent.input(field, { target: { value: 'sa' } });
		const first = await waiting('q=sa');
		await fireEvent.input(field, { target: { value: 'reza' } });
		const person = (name: string) => ({ items: [{ id: name, version: 1, data: { name, phone: '09120000000' } }], next: null });
		await (await waiting('q=reza')).answer(person('رضا'));
		await screen.findByText(/رضا/);
		await first.answer(person('سارا'));
		expect(screen.queryByText(/سارا/)).toBeNull();
	});

	it('a carousel of the studio', async () => {
		const carousel = (title: string) => ({ id: title, version: 1, data: { title, document: { format: 1, kind: 'paged', tracks: [{ id: 'title', kind: 'visual', items: [] }, { id: 'body', kind: 'visual', items: [] }] } } });
		hold = (url) => /^entities\/\w+\/[ab]$/.test(url);
		await go({ id: 'a' });
		render(Within, inLayout(Studio));
		const a = await waiting('/a');
		await go({ id: 'b' });
		await (await waiting('/b')).answer(carousel('دومی'));
		await a.answer(carousel('اولی'));
		expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('دومی');
	});

	it('a table of Daftar', async () => {
		const table = (name: string) => ({ name, class: 'business', label: `جدول ${name}`, columns: [{ name: 'id', label: 'id', kind: 'text', mask: 'visible', primary_key: true }], entity_type: name === 'a' ? 'note' : null, editable: false, rows: 1 });
		answers = (url) => (url === 'daftar/tables' ? { tables: [table('a'), table('b')] } : /rows|query/.test(url) ? { rows: [], next: null } : undefined);
		hold = (url) => url === 'modules';
		await go({ table: 'a' });
		render(Table);
		const slow = await waiting('modules');
		await go({ table: 'b' });
		await waitFor(() => expect(document.body.textContent).toContain('جدول b'));
		await slow.answer(modules('notes', 'note'));
		expect(document.body.textContent).toContain('جدول b');
		expect(document.body.textContent).not.toContain('جدول a');
	});
});

describe('until the new choice has answered', () => {
	it('a month that could not be read is read when asked again', async () => {
		answers = (url) => (url.startsWith('entities/charges_building') ? { items: [{ id: 'a', version: 1, data: { title: 'نمونه' }, updated_at: '' }], next: null } : url === 'commands/charges.leases.ending' ? { leases: [] } : url === 'commands/charges.expense.list' ? { total_rial: 0, expenses: [] } : undefined);
		hold = (url) => url.startsWith('commands/charges.month.view');
		render(Rent);
		await (await waiting('"a"')).answer({ title: 'no', status: 500, code: 'internal', detail: 'no' }, 500);
		const alert = await screen.findByRole('alert');
		await fireEvent.click(alert.querySelector('button')!);
		await waitFor(() => expect(held).toHaveLength(2));
		await held[1].answer({ posted: true, expected_rial: 30_000, received_rial: 0, owed_rial: 30_000, owing: [] });
		await waitFor(() => expect(screen.getAllByText(money(30_000)).length).toBeGreaterThan(0));
	});

	it("no amount of another building's expenses stands under it, and nothing says there are none", async () => {
		hold = (url) => url.startsWith('commands/charges.expense.list');
		const { rerender } = render(Expenses, { building: 'a' } as never);
		const a = await waiting('"a"');
		expect(screen.queryByText(CHARGES.noExpenses)).toBeNull();
		await a.answer({ total_rial: 10_000, expenses: [] });
		await screen.findByText(money(10_000));
		await rerender({ building: 'b' } as never);
		await tick();
		expect(screen.queryByText(money(10_000))).toBeNull();
		expect(screen.queryByText(CHARGES.noExpenses)).toBeNull();
		await (await waiting('"b"')).answer({ total_rial: 20_000, expenses: [] });
		await screen.findByText(money(20_000));
	});

	it('no amount of another month stands under it', async () => {
		const month = (owed: number) => ({ posted: true, expected_rial: owed, received_rial: 0, owed_rial: owed, owing: [] });
		answers = (url) => (url.startsWith('entities/charges_building') ? { items: [{ id: 'a', version: 1, data: { title: 'نمونه' }, updated_at: '' }], next: null } : url === 'commands/charges.leases.ending' ? { leases: [] } : url === 'commands/charges.expense.list' ? { total_rial: 0, expenses: [] } : undefined);
		hold = (url) => url.startsWith('commands/charges.month.view');
		render(Rent);
		await (await waiting('"a"')).answer(month(10_000));
		await waitFor(() => expect(screen.getAllByText(money(10_000)).length).toBeGreaterThan(0));
		await choose(CHARGES.month, monthOptions()[0].label);
		await waitFor(() => expect(held).toHaveLength(2));
		expect(screen.queryAllByText(money(10_000))).toEqual([]);
		await held[1].answer(month(20_000));
		await waitFor(() => expect(screen.getAllByText(money(20_000)).length).toBeGreaterThan(0));
	});
});

describe('the answer to a write comes when the person is elsewhere', () => {
	const press = (name: string) => fireEvent.click(screen.getAllByRole('button', { name })[0]);

	it("one group of settings is saved: the next one keeps its own version, and a refusal is not laid over it", async () => {
		const versions: Record<string, number> = { one: 1, two: 5 };
		answers = (url) => {
			const group = /^settings\/(one|two)$/.exec(url)?.[1];
			return url === 'schema' ? { groups: ['one', 'two'].map((g) => ({ group: g, label: g, schema })) } : group ? { value: { title: group }, version: versions[group] } : url === 'modules' ? [] : undefined;
		};
		await go({ group: 'one' });
		render(Within, inLayout(Settings));
		await waitFor(() => expect(titleField()).toBe('one'));
		await fireEvent.input(screen.getAllByLabelText('عنوان', { exact: false })[0], { target: { value: 'one b' } });
		await press('ذخیره');
		const one = await waiting('PUT settings/one');
		await go({ group: 'two' });
		await waitFor(() => expect(titleField()).toBe('two'));
		await one.answer({ version: 2 });
		await fireEvent.input(screen.getAllByLabelText('عنوان', { exact: false })[0], { target: { value: 'two b' } });
		await press('ذخیره');
		await waiting('PUT settings/two');
		expect(wrote[1]).toMatchObject({ url: 'settings/two', body: { version: 5 } });
	});

	it('a group of settings is refused: it is said by its name that it was not saved, and nothing stands on the next', async () => {
		vi.spyOn(toasts, 'show');
		answers = (url) => (url === 'schema' ? { groups: ['one', 'two'].map((g) => ({ group: g, label: `گروه ${g}`, schema })) } : /^settings\/(one|two)$/.test(url) ? { value: { title: url.slice(9) }, version: 1 } : url === 'modules' ? [] : undefined);
		await go({ group: 'one' });
		render(Within, inLayout(Settings));
		await waitFor(() => expect(titleField()).toBe('one'));
		await fireEvent.input(screen.getAllByLabelText('عنوان', { exact: false })[0], { target: { value: 'one b' } });
		await press('ذخیره');
		const one = await waiting('PUT settings/one');
		await go({ group: 'two' });
		await waitFor(() => expect(titleField()).toBe('two'));
		await one.answer({ title: 'no', status: 409, code: 'settings.conflict', detail: 'no' }, 409);
		expect(vi.mocked(toasts.show).mock.calls.some(([s]) => s.startsWith(`گروه one: ${ENTITIES.notSaved} `))).toBe(true);
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('a carousel is being typed in: what is typed goes to it, never by itself into the next', async () => {
		const item = (id: string, text: string) => ({ id, at: { page: 0 }, content: { type: 'text', text }, props: {} });
		const carousel = (id: string) => ({ id, version: 1, data: { title: `کاروسل ${id}`, document: { format: 1, kind: 'paged', tracks: [{ id: 'title', kind: 'visual', items: [item('t', 'یک')] }, { id: 'body', kind: 'visual', items: [item('b', 'بدنه')] }] } } });
		answers = (url) => (url === 'entities/studio_composition/a' ? carousel('a') : undefined);
		// The page also asks for its picture, a PNG: it is not looked at here, so it is not answered (a made-up one cannot be shown: jsdom has no picture bytes on every Node).
		hold = (url) => url === 'entities/studio_composition/b' || url.startsWith('commands/studio_composition.change') || url.endsWith('/preview');
		await go({ id: 'a' });
		render(Within, inLayout(Studio));
		const field = await screen.findByLabelText(STUDIO.pageTitle, { exact: false });
		await go({ id: 'b' });
		// Still on the screen while B is read? Then it can be typed in, and is saved after a moment.
		if (field.isConnected) await fireEvent.input(field, { target: { value: 'تازه' } });
		await new Promise((done) => setTimeout(done, 750));
		expect(held.filter((h) => h.url.includes('change') && h.url.includes('"id":"b"'))).toEqual([]);
	});

	it('a carousel is made: nobody is pulled to it who has left', async () => {
		answers = (url) => (url === 'modules' ? modules('studio', 'studio_composition') : undefined);
		render(StudioList);
		await waitFor(() => expect(screen.getAllByRole('button', { name: STUDIO.newCarousel })[0]).toBeEnabled());
		await press(STUDIO.newCarousel);
		await fireEvent.input(await screen.findByLabelText(STUDIO.name, { exact: false }), { target: { value: 'تازه' } });
		await fireEvent.submit(document.getElementById('studio-new')!);
		const made = await waiting('POST entities/studio_composition');
		cleanup();
		await made.answer({ id: 'c1', version: 1 });
		expect(goto).not.toHaveBeenCalled();
	});

	it("a record of the shop is deleted: nobody is pulled to its list who has left, and who stayed goes there", async () => {
		answers = (url) => (url === 'modules' ? modules('shop', 'shop_product', 'shop_category') : url === 'entities/shop_category/a' ? row('a') : undefined);
		for (const stays of [false, true]) {
			held = [];
			render(ShopEditor, { type: 'shop_category', id: 'a', list: '/shop/categories' } as never);
			await waitFor(() => expect(titleField()).toBe('متن a'));
			await press(PATTERNS.delete);
			await fireEvent.click(await screen.findByRole('button', { name: PATTERNS.confirmYes }));
			const gone = await waiting('DELETE entities/shop_category/a');
			if (!stays) cleanup();
			await gone.answer({});
			expect(vi.mocked(goto).mock.calls).toHaveLength(stays ? 1 : 0);
		}
	});
});
