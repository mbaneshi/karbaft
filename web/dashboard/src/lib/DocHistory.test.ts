import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import DocHistory from './DocHistory.svelte';
import { DOC_HISTORY } from '$lib/messages/docHistory';

const items = [
	{ version: 3, hash: 'c', author: 'mehdi', at: '2026-12-06T10:00:00Z', has_ops: true, pinned: null },
	{ version: 2, hash: 'b', author: 'sara', at: '2026-12-05T10:00:00Z', has_ops: false, pinned: { label: 'قبل از نوروز', pinned_by: 'mehdi', at: '2026-12-05T11:00:00Z' } },
	{ version: 1, hash: 'a', author: 'mehdi', at: '2026-12-04T10:00:00Z', has_ops: false, pinned: null }
];

const json = (body: unknown, status = 200) =>
	new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** Routes each command to a canned answer and records the calls. */
function server(answers: Record<string, () => Response>) {
	const calls: { name: string; body: Record<string, unknown> }[] = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string, init: RequestInit) => {
			const name = decodeURIComponent(String(url).split('/v1/commands/')[1]);
			calls.push({ name, body: JSON.parse(String(init.body)) });
			return (answers[name] ?? (() => json({})))();
		})
	);
	return calls;
}

afterEach(() => vi.unstubAllGlobals());

describe('DocHistory', () => {
	it('lists versions newest first with a Jalali date, the author and a keep mark', async () => {
		const calls = server({ 'document.history': () => json({ items }) });
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted: () => {} });
		const rows = await screen.findAllByRole('listitem');
		expect(rows).toHaveLength(3);
		expect(rows[0].textContent).toContain('mehdi');
		expect(rows[1].textContent).toContain('sara');
		expect(rows[1].textContent).toContain(DOC_HISTORY.kept);
		expect(rows[0].textContent).not.toContain(DOC_HISTORY.kept);
		expect(rows[0].querySelector('time')?.textContent).toMatch(/[۰-۹]/);
		expect(calls[0]).toEqual({ name: 'document.history', body: { kind: 'page', id: 'p1', limit: 20 } });
	});

	it('opens a version read-only', async () => {
		const calls = server({
			'document.history': () => json({ items }),
			'document.get': () => json({ meta: items[1], body: { title: 'عنوان قدیمی' } })
		});
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted: () => {} });
		await screen.findAllByRole('listitem');
		await fireEvent.click(screen.getAllByRole('button', { name: DOC_HISTORY.view })[1]);
		expect(await screen.findByText(/عنوان قدیمی/)).toBeInTheDocument();
		expect(calls.at(-1)).toEqual({ name: 'document.get', body: { kind: 'page', id: 'p1', version: 2 } });
		expect(screen.queryByRole('textbox')).toBeNull();
	});

	it('asks before reverting, then reverts with base = head and tells the page', async () => {
		const onreverted = vi.fn();
		const calls = server({ 'document.history': () => json({ items }), 'document.revert': () => json({ version: 4 }) });
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted });
		await screen.findAllByRole('listitem');
		await fireEvent.click(screen.getAllByRole('button', { name: DOC_HISTORY.revert })[0]);
		expect(calls.some((c) => c.name === 'document.revert')).toBe(false);
		await fireEvent.click(await screen.findByRole('button', { name: DOC_HISTORY.revertConfirm }));
		await waitFor(() => expect(onreverted).toHaveBeenCalledWith(4));
		expect(calls.find((c) => c.name === 'document.revert')?.body).toEqual({ kind: 'page', id: 'p1', version: 2, base: 3 });
	});

	it('does not offer revert on the current version', async () => {
		server({ 'document.history': () => json({ items }) });
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted: () => {} });
		await screen.findAllByRole('listitem');
		expect(screen.getAllByRole('button', { name: DOC_HISTORY.revert })).toHaveLength(2);
	});

	it('on a stale base shows the reopen message and calls nothing else', async () => {
		const onreverted = vi.fn();
		const calls = server({
			'document.history': () => json({ items }),
			'document.revert': () => json({ title: 'x', detail: 'x', code: 'entity.conflict' }, 409)
		});
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted });
		await screen.findAllByRole('listitem');
		await fireEvent.click(screen.getAllByRole('button', { name: DOC_HISTORY.revert })[0]);
		await fireEvent.click(await screen.findByRole('button', { name: DOC_HISTORY.revertConfirm }));
		expect(await screen.findByText(DOC_HISTORY.stale)).toBeInTheDocument();
		expect(onreverted).not.toHaveBeenCalled();
		expect(calls.map((c) => c.name)).toEqual(['document.history', 'document.revert']);
	});

	it('keeps a version with document.pin', async () => {
		const calls = server({ 'document.history': () => json({ items }), 'document.pin': () => json({}) });
		render(DocHistory, { kind: 'settings:theme', id: 'theme', head: 3, onreverted: () => {} });
		await screen.findAllByRole('listitem');
		await fireEvent.click(screen.getAllByRole('button', { name: DOC_HISTORY.keep })[0]);
		await waitFor(() => expect(calls.some((c) => c.name === 'document.pin')).toBe(true));
		expect(calls.find((c) => c.name === 'document.pin')?.body).toEqual({ kind: 'settings:theme', id: 'theme', version: 3 });
	});

	it('shows the old event-log list behind «تغییرات قدیمی‌تر»', async () => {
		server({ 'document.history': () => json({ items }) });
		const revisions = [{ at: '2026-12-01T10:00:00Z', actor: 'sara', event: 'created', version: 1, data: { title: 'یک' } }];
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted: () => {}, older: { revisions, onrestore: () => {} } });
		await screen.findAllByRole('listitem');
		expect(screen.queryByText('ساخته شد')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: DOC_HISTORY.older }));
		expect(await screen.findByText('ساخته شد')).toBeInTheDocument();
	});

	it('names the failure when the history cannot load', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => json({ title: 'x', detail: 'x' }, 500)));
		render(DocHistory, { kind: 'page', id: 'p1', head: 3, onreverted: () => {} });
		expect(await screen.findByRole('alert')).toBeInTheDocument();
	});
});
