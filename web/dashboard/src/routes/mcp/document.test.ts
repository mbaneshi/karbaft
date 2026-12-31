import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { forgetModules } from '$lib/api/modules';
import { TREE_KEY } from '$lib/screens';
import { MCP } from './messages';
import Page from './+page.svelte';

/** The access keys drawn from their document: the list, the form and the question before a revoke. */
const text = (label: string, more: object = {}) => ({ type: 'string', 'x-label': label, ...more });
const when = (label: string) => text(label, { 'x-widget': 'datetime' });
const read = {
	name: 'mcp.keys',
	label: 'کلیدهای من',
	shape: 'listed',
	filters: [],
	fields: ['keys'],
	route: 'GET /v1/reads/{name}',
	permission: 'mcp:manage',
	parts: {
		keys: {
			list: true,
			schema: {
				type: 'object',
				properties: {
					id: text('شناسه'),
					label: text('نام'),
					created_at: when('ساخته‌شده'),
					expires_at: when('پایان'),
					last_used_at: when('آخرین استفاده'),
					reach: text('دسترسی', { enum: ['all', 'some', 'nothing'], 'x-labels': ['هر چه باز است', 'بخشی از آن', 'هیچ'] }),
					types: text('نوع‌ها'),
					unpublished: { type: 'boolean', 'x-label': 'منتشرنشده‌ها را می‌بیند' },
					api: text('کارهای مجاز برنامه')
				}
			}
		}
	}
};
const key = (id: string, label: string, more: object = {}) => ({
	id,
	label,
	created_at: '2026-12-07T10:00:00Z',
	expires_at: '2027-03-07T10:00:00Z',
	last_used_at: null,
	reach: 'all',
	types: null,
	unpublished: false,
	api: null,
	...more
});

let keys: object[];
let commands: [string, unknown][];
const json = (body: unknown) => new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	localStorage.setItem(TREE_KEY, '1');
	keys = [key('k1', 'دستیار رایانه'), key('k2', 'کلید بی‌دسترسی', { reach: 'nothing', types: '' })];
	commands = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = String(input);
			if (url === '/v1/modules') return json([{ id: 'mcp', enabled: true, entities: [] }]);
			if (url === '/v1/views') return json({ views: [], reads: [read] });
			if (url.startsWith('/v1/reads/mcp.keys')) return json({ keys });
			if (url === '/v1/commands') return json([{ name: 'mcp.key.revoke' }]);
			if (url.startsWith('/v1/commands/')) {
				commands.push([url.split('/').pop()!, JSON.parse(String(init?.body))]);
				return json({ revoked: true });
			}
			return json({ items: [] });
		})
	);
});
afterEach(() => {
	cleanup();
	localStorage.removeItem(TREE_KEY);
	vi.unstubAllGlobals();
});

describe('the access keys from their document', () => {
	it('says of each key how far it reaches: no limit and nothing are not mistaken', async () => {
		render(Page);
		await screen.findByText('دستیار رایانه');
		const rows = within(screen.getByRole('grid', { name: MCP.listTitle })).getAllByRole('row').slice(1);
		expect(rows[0].textContent).toContain('هر چه باز است');
		expect(rows[1].textContent).toContain('هیچ');
		expect(rows[1].textContent).not.toContain('هر چه باز است');
		expect(screen.getByRole('button', { name: MCP.create })).toBeTruthy();
	});

	it('asks by the key’s name and revokes that one', async () => {
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: MCP.revokeNamed.replace('{name}', 'دستیار رایانه') }));
		const dialog = within(await screen.findByRole('dialog'));
		expect(dialog.getByRole('heading').textContent).toContain(`${MCP.revokeName}: «دستیار رایانه»`);
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		await waitFor(() => expect(commands).toEqual([['mcp.key.revoke', { id: 'k1' }]]));
	});
});
