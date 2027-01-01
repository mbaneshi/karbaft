import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { forgetModules } from '$lib/api/modules';
import { toasts } from '$lib/components/toast.svelte';
import { dayInWords } from '$lib/jalali';
import { KIT } from '$lib/messages/kit';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import { TREE_KEY } from '$lib/screens';
import { CLOSED } from '../messages';
import Page from './+page.svelte';

/** The closed days drawn from their document: the question before one is removed, and the button. */
const text = (label: string, more: object = {}) => ({ type: 'string', 'x-label': label, ...more });
const PROPERTIES = {
	id: text('شناسه'),
	version: { type: 'integer', 'x-label': 'نسخه' },
	from: text('از', { 'x-widget': 'date' }),
	until: text('تا', { 'x-widget': 'date' }),
	scope: text('برای', { enum: ['everybody', 'provider', 'unit'], 'x-labels': ['همه', 'یک نفر', 'یک منبع'] }),
	calendar: text('نام'),
	kind: text('این روز', { enum: ['closed', 'open'], 'x-labels': ['تعطیل', 'باز'] }),
	note: text('یادداشت')
};
const READ = {
	name: 'appointments.closures',
	label: 'روزهای بسته و بازِ پیشِ رو',
	shape: 'listed',
	filters: [],
	fields: ['closures'],
	route: 'GET /v1/reads/{name}',
	permission: 'availability_override:read',
	parts: { closures: { list: true, schema: { type: 'object', properties: PROPERTIES } } }
};
const entry = (id: string, more: object) => ({ id, version: 3, from: '2027-03-21', until: '2027-03-21', scope: 'everybody', calendar: '', kind: 'closed', note: '', ...more });

let rows: object[];
let served: string[];
let commands: unknown[];
let answer: () => Response;
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	toasts.items.length = 0;
	localStorage.setItem(TREE_KEY, '1');
	rows = [entry('c1', { until: '2027-03-25' }), entry('c2', { kind: 'open', scope: 'provider', calendar: 'دکتر الف' })];
	served = ['availability_override.delete'];
	commands = [];
	answer = () => json({});
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = String(input);
			if (url === '/v1/modules') return json([{ id: 'appointments', enabled: true, entities: [] }]);
			if (url === '/v1/views') return json({ views: [], reads: [READ] });
			if (url.startsWith('/v1/reads/appointments.closures')) return json({ closures: rows });
			if (url === '/v1/commands') return json(served.map((name) => ({ name })));
			if (url === '/v1/commands/availability_override.delete') {
				commands.push(JSON.parse(String(init?.body)));
				return answer();
			}
			// The form over the list reads its own.
			return json({ items: [], next: null });
		})
	);
});
afterEach(() => {
	cleanup();
	localStorage.removeItem(TREE_KEY);
	vi.unstubAllGlobals();
});

const buttons = () => screen.findAllByRole('button', { name: /^برداشتن / });
async function ask(i: number) {
	render(Page);
	await fireEvent.click((await buttons())[i]);
	return within(await screen.findByRole('dialog'));
}
const reads = () => vi.mocked(fetch).mock.calls.filter(([u]) => String(u).startsWith('/v1/reads/')).length;

describe('the closed days from their document', () => {
	it.each([
		['several days, for all', 0, () => `${CLOSED.range(dayInWords('2027-03-21'), dayInWords('2027-03-25'))} · تعطیل · همه`],
		['one day opened for one', 1, () => `${dayInWords('2027-03-21')} · باز · دکتر الف`]
	])('asks by days, kind and whom: %s', async (_w, i, said) => {
		const dialog = await ask(i);
		expect(dialog.getByRole('heading').textContent).toContain(`${CLOSED.removeName}: «${said()}»`);
		expect(dialog.getByText(CLOSED.removeSure)).toBeTruthy();
		expect(commands).toEqual([]);
	});

	it('sends one command, with the row’s version, and says it is done', async () => {
		const dialog = await ask(0);
		const yes = dialog.getByRole('button', { name: CLOSED.removeYes });
		await fireEvent.click(yes);
		await fireEvent.click(yes);
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(commands).toEqual([{ id: 'c1', version: 3 }]);
		expect(toasts.items.map((t) => t.text)).toContain(KIT.pressDone);
	});

	it.each([404, 409])('reads the list again after a %s, and offers no second press', async (status) => {
		answer = () => json({ title: 'x', status, code: 'entity.not_found', detail: 'x' }, status);
		const dialog = await ask(0);
		const before = reads();
		await fireEvent.click(dialog.getByRole('button', { name: CLOSED.removeYes }));
		await dialog.findByRole('alert');
		await waitFor(() => expect(reads()).toBe(before + 1));
		await waitFor(() => expect(dialog.queryByRole('button', { name: CLOSED.removeYes })).toBeNull());
		expect(commands).toHaveLength(1);
	});

	it('lists them to a person who may only read, with no form and no remove', async () => {
		render(Page, { context: readOnlyContext() });
		await screen.findByText('دکتر الف');
		await waitFor(() => expect(screen.getAllByRole('row')).toHaveLength(1 + rows.length));
		expect(reachable()).toEqual([]);
	});

	it('has no button for a person without the right', async () => {
		served = [];
		render(Page);
		await screen.findByRole('grid');
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.queryByRole('button', { name: /^برداشتن / })).toBeNull();
	});
});
