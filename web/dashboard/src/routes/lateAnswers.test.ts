import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn(), afterNavigate: vi.fn(), replaceState: vi.fn() }));
import { jalaliDay } from '$lib/jalali';
import { forgetModules } from '$lib/api/modules';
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
import Within from '$lib/testing/Within.svelte';
import Settings from './settings/[group]/+page.svelte';
import Studio from './studio/[id]/+page.svelte';

/**
 * Asked again before the first answer is there: another record, another week,
 * another word typed. The first answer comes last. It must not stand on the
 * screen, for the address, the choice and every button are the newer one's.
 * The network answers when the test says so; nothing of the pages is replaced.
 */
/** The layouts that begin a page anew for each group and each carousel. */
const layouts = import.meta.glob(['./settings/[[]group]/+layout.svelte', './studio/[[]id]/+layout.svelte'], { eager: true, import: 'default' });
const inLayout = (route: string, page: unknown) => ({ layout: Object.entries(layouts).find(([path]) => path.includes(route))?.[1], page }) as never;
type Held = { url: string; answer: (body: unknown) => Promise<void> };
let held: Held[];
let hold: (url: string) => boolean;
let answers: (url: string, body: Record<string, unknown>) => unknown;
let wrote: { url: string; body: unknown }[];
const json = (body: unknown) => new Response(JSON.stringify(body), { headers: { 'content-type': 'application/json' } });
const settled = async () => {
	for (let i = 0; i < 4; i++) await new Promise((done) => setTimeout(done, 5));
	await tick();
};

beforeEach(() => {
	forgetModules();
	[held, hold, wrote] = [[], () => false, []];
	answers = () => undefined;
	session.currency = 'IRR';
	vi.stubGlobal(
		'fetch',
		vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
			const u = new URL(String(input), 'http://site.test');
			const url = u.pathname.replace(/^\/v1\//, '') + u.search;
			const body = init?.body ? (JSON.parse(String(init.body)) as Record<string, unknown>) : {};
			const key = init?.body ? `${url} ${JSON.stringify(body)}` : url;
			if (['PUT', 'PATCH'].includes(init?.method ?? '')) {
				wrote.push({ url, body });
				return Promise.resolve(json({ version: 9 }));
			}
			if (hold(key))
				return new Promise<Response>((done) =>
					held.push({
						url: key,
						answer: async (b) => {
							done(json(b));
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
const titleField = () => (screen.getAllByLabelText('عنوان', { exact: false })[0] as HTMLInputElement).value;

describe('the first answer comes last', () => {
	it('a group of settings', async () => {
		answers = (url) => (url === 'settings/schema' || url === 'schema' || url === 'settings' ? { groups: ['one', 'two'].map((group) => ({ group, label: group, schema })) } : url === 'modules' ? [] : undefined);
		hold = (url) => /^settings\/(one|two)$/.test(url);
		await go({ group: 'one' });
		render(Within, inLayout('settings', Settings));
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
		render(Studio);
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
