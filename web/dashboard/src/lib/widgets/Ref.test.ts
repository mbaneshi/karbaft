import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Ref from './Ref.svelte';
import { UI } from '$lib/messages/ui';
import { NETWORK_ERROR } from '$lib/api';

const json = (body: unknown) => new Response(JSON.stringify(body), { headers: { 'content-type': 'application/json' } });
const MODULES = [
	{
		id: 'crm',
		version: '0.1.0',
		label: 'CRM',
		enabled: true,
		reason: null,
		settings: [],
		entities: [{ type: 'contact', label: 'مخاطب', label_plural: 'مخاطبان', title_field: 'name', schema: {} }]
	}
];
const row = (id: string, name: string) => ({ id, version: 1, data: { name }, updated_at: '2026-12-01T00:00:00Z' });

/** Answers the module list, a contact list (filtered by `q`) and single contacts. */
function server() {
	const rows = [row('c1', 'علی رضایی'), row('c2', 'سارا محمدی')];
	return vi.fn(async (input: RequestInfo | URL) => {
		const url = new URL(String(input), 'http://x');
		if (url.pathname === '/v1/modules') return json(MODULES);
		const one = url.pathname.match(/^\/v1\/entities\/contact\/(.+)$/);
		if (one) {
			const r = rows.find((x) => x.id === one[1]);
			return r ? json(r) : new Response(JSON.stringify({ code: 'entity.not_found' }), { status: 404 });
		}
		const q = url.searchParams.get('q') ?? '';
		return json({ items: rows.filter((r) => r.data.name.includes(q)), next: null });
	});
}

afterEach(() => vi.unstubAllGlobals());

describe('Ref', () => {
	const field = { type: ['string', 'null'], 'x-ref': 'contact' };

	it('shows the picked row by its title', async () => {
		vi.stubGlobal('fetch', server());
		render(Ref, { id: 'f-contact', label: 'مخاطب', field, value: 'c2' });
		await vi.waitFor(() => expect(screen.getByRole('combobox', { name: 'مخاطب' })).toHaveValue('سارا محمدی'));
	});

	it('searches on the server as you type', async () => {
		const fetch = server();
		vi.stubGlobal('fetch', fetch);
		render(Ref, { id: 'f-contact2', label: 'مخاطب', field, value: null });
		await vi.waitFor(() => expect(fetch).toHaveBeenCalledWith(expect.stringContaining('/v1/entities/contact?limit=20'), expect.anything()));
		await fireEvent.input(screen.getByRole('combobox', { name: 'مخاطب' }), { target: { value: 'سارا' } });
		await vi.waitFor(() => expect(fetch).toHaveBeenCalledWith(expect.stringContaining('q=%D8%B3%D8%A7%D8%B1%D8%A7'), expect.anything()));
		expect(await screen.findByRole('option', { name: 'سارا محمدی' })).toBeInTheDocument();
		expect(screen.queryByRole('option', { name: 'علی رضایی' })).toBeNull();
	});

	it('a removed target says so, and an optional reference can be cleared', async () => {
		vi.stubGlobal('fetch', server());
		render(Ref, { id: 'f-contact3', label: 'مخاطب', field, value: 'gone' });
		await vi.waitFor(() => expect(screen.getByRole('combobox', { name: 'مخاطب' })).toHaveValue(UI.refRemoved));
		await fireEvent.click(screen.getByRole('button', { name: `${UI.refClear}: مخاطب` }));
		expect(screen.queryByRole('button', { name: `${UI.refClear}: مخاطب` })).toBeNull();
	});

	it('reports a server failure while searching', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async (input: RequestInfo | URL) => {
				const path = new URL(String(input), 'http://x').pathname;
				if (path === '/v1/modules') return json(MODULES);
				return new Response('', { status: 503 });
			})
		);
		render(Ref, { id: 'f-contact4', label: 'مخاطب', field, value: null });
		expect(await screen.findByRole('alert')).toHaveTextContent(NETWORK_ERROR);
	});
});

describe('Ref, a row that is switched off', () => {
	it('comes last and says so', async () => {
		const items = [
			{ id: 'c1', version: 1, data: { name: 'پزشک دوم', active: false }, updated_at: null },
			{ id: 'c2', version: 1, data: { name: 'پزشک اول', active: true }, updated_at: null }
		];
		vi.stubGlobal(
			'fetch',
			vi.fn(async (input: RequestInfo | URL) =>
				json(new URL(String(input), 'http://x').pathname === '/v1/modules' ? MODULES : { items, next: null })
			)
		);
		render(Ref, { id: 'f-off', label: 'مخاطب', field: { type: ['string', 'null'], 'x-ref': 'contact' }, value: null });
		await vi.waitFor(() => expect(fetch).toHaveBeenCalledWith(expect.stringContaining('/v1/entities/contact?limit=20'), expect.anything()));
		await fireEvent.input(screen.getByRole('combobox', { name: 'مخاطب' }), { target: { value: 'پزشک' } });
		await vi.waitFor(() =>
			expect(screen.getAllByRole('option', { hidden: true }).map((o) => o.textContent?.trim())).toEqual(['پزشک اول', `پزشک دوم (${UI.refOff})`])
		);
	});
});
