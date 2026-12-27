import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { toasts } from '$lib/components';
import { ASSETS } from '$lib/messages/assets';
import { FILES } from '$lib/messages/files';
import { session } from '$lib/session.svelte';
import Page from './+page.svelte';

const json = (body: unknown, status = 200) =>
	new Response(JSON.stringify(body), { status, headers: { 'content-type': status < 400 ? 'application/json' : 'application/problem+json' } });

const stored = (id: string) => ({
	id,
	subject_id: 'site',
	kind: 'file',
	filename: `${id}.jpg`,
	content_type: 'image/jpeg',
	size_bytes: 10,
	state: 'ready',
	created_at: '2026-12-01T00:00:00Z',
	expires_at: null
});

const data = (object_id: string) => ({ object_id, filename: `${object_id}.jpg`, content_type: 'image/jpeg', title: '', alt: '', tags: '', licence_kind: 'unknown', archived: false });
const row = (object_id: string) => ({ object_id, id: `row-${object_id}`, version: 1, consent_status: 'not_needed', data: data(object_id) });

let calls: { url: string; body: Record<string, unknown> }[] = [];

/** A server that answers the commands the screen uses. */
function server(commands: boolean) {
	calls = [];
	vi.stubGlobal('fetch', vi.fn(async (url: string, init?: RequestInit) => {
		const u = String(url);
		const body = init?.body ? JSON.parse(init.body as string) : {};
		calls.push({ url: u, body });
		if (u.includes('/storage/quota')) return json({ max_bytes: 1000, used_bytes: 20, reserved_bytes: 0 });
		if (u.includes('/storage/files')) return json({ items: [stored('a'), stored('b')], next: null });
		if (!commands) return json({ code: 'auth.forbidden' }, 403);
		if (u.endsWith('assets.ensure')) return json({ items: [row('a'), row('b')] });
		if (u.endsWith('assets.search')) return json({ items: [] });
		if (u.endsWith('assets.get')) return json(row(body.object_id));
		if (u.endsWith('assets.get_consent')) return json({ status: 'not_needed', note: '', hosts: [] });
		if (u.endsWith('assets.bulk_update'))
			return json({ changed: 1, previous: body.restore ? [] : [{ object_id: 'a', tags: '', licence_kind: 'unknown', group: '', archived: false }] });
		return json({});
	}));
}

beforeEach(() => (session.perms = []));
afterEach(() => {
	vi.unstubAllGlobals();
	toasts.items.length = 0;
});

describe('the library on the files screen', () => {
	it('is the plain screen, with no error, where the library refuses', async () => {
		server(false);
		render(Page);
		expect(await screen.findByText('a.jpg')).toBeInTheDocument();
		await waitFor(() => expect(calls.some((c) => c.url.endsWith('assets.ensure'))).toBe(true));
		expect(screen.queryByLabelText(ASSETS.search)).toBeNull();
		expect(screen.queryByRole('checkbox')).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('marks what is missing, searches, and says when nothing matches', async () => {
		server(true);
		render(Page);
		expect(await screen.findAllByText(ASSETS.needsDescription)).not.toHaveLength(0);
		await fireEvent.input(screen.getByLabelText(ASSETS.search), { target: { value: 'کلینیک' } });
		expect(await screen.findByTestId('no-match')).toBeInTheDocument();
		expect(calls.find((c) => c.url.endsWith('assets.search'))!.body.query).toBe('کلینیک');
	});

	it('changes the ticked files by their storage ids and puts them back', async () => {
		server(true);
		render(Page);
		await fireEvent.click(await screen.findByRole('checkbox', { name: ASSETS.select('a.jpg') }));
		const bar = screen.getByTestId('bulk');
		await fireEvent.click(within(bar).getByRole('button', { name: ASSETS.archive }));
		await waitFor(() => expect(toasts.items.some((t) => t.action)).toBe(true));
		const sent = calls.find((c) => c.url.endsWith('assets.bulk_update'))!.body;
		expect(sent).toEqual({ object_ids: ['a'], patch: { archived: true } });
		toasts.items.find((t) => t.action)!.action!.run();
		await waitFor(() => expect(calls.filter((c) => c.url.endsWith('assets.bulk_update'))).toHaveLength(2));
		expect(calls.filter((c) => c.url.endsWith('assets.bulk_update'))[1].body.restore).toHaveLength(1);
	});

	it('asks for consent only of someone who may read it, and warns of a missing alt text', async () => {
		server(true);
		session.perms = ['storage:*', 'assets_asset:read', 'assets_asset:write'];
		render(Page);
		await screen.findAllByText(ASSETS.needsDescription);
		await fireEvent.click(screen.getByRole('button', { name: FILES.actions('a.jpg') }));
		await fireEvent.click(screen.getByRole('button', { name: ASSETS.describe }));
		expect(await screen.findByTestId('alt-missing')).toBeInTheDocument();
		expect(screen.queryByTestId('consent')).toBeNull();
		expect(calls.some((c) => c.url.endsWith('assets.get_consent'))).toBe(false);
	});
});
