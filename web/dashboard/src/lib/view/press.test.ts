import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/admin/mcp'), params: {} } }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('./press', async (orig) => ({ ...(await orig<typeof import('./press')>()), served: vi.fn() }));

import { goto } from '$app/navigation';
import { Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { KIT } from '$lib/messages/kit';
import { readOnlyContext } from '$lib/readOnly';
import { toasts } from '$lib/components/toast.svelte';
import { MCP } from '../../routes/mcp/messages';
import { gather, PRESS, served } from './press';
import ViewTable from './ViewTable.svelte';

const press = { command: 'mcp.key.revoke', input: { id: '{{item.id}}' as const } };
const actions = [{ label: 'دیدن', icon: 'trash', press }];
const name = 'کلیدی با نامِ بسیار بلند'.repeat(5);
type Read = { rows: { key: string; version: number | null; cells: { label: { state: 'value'; value: string } } }[]; next: null };
const load = vi.fn(async (): Promise<Read> => ({ rows: [{ key: 'k1', version: null, cells: { label: { state: 'value' as const, value: name } } }], next: null }));
const table = (context?: Map<unknown, unknown>) => render(ViewTable, { props: { label: 'کلیدها', columns: [{ key: 'label', label: 'نام', kind: 'text' }], load, actions, tools: false }, context });

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

async function ask() {
	table();
	await fireEvent.click(await screen.findByRole('button', { name: 'دیدن' }));
	return within(await screen.findByRole('dialog'));
}

beforeEach(() => {
	vi.clearAllMocks();
	vi.mocked(served).mockResolvedValue(new Set(['mcp.key.revoke']));
	vi.mocked(runCommand).mockResolvedValue({});
});

describe('a button that runs a command', () => {
	it('asks in the work’s own words, not the button’s label, with the row’s title cut short', async () => {
		const dialog = await ask();
		expect(dialog.getByRole('heading')).toHaveTextContent(`${MCP.revokeName}: «${name.slice(0, 60)}…»`);
		expect(dialog.getByText(MCP.revokeSure)).toBeInTheDocument();
		expect(runCommand).not.toHaveBeenCalled();
	});

	it('runs once however often it is pressed, sends the row alone, and reads the list again', async () => {
		let done!: (v: object) => void;
		vi.mocked(runCommand).mockReturnValue(new Promise((r) => (done = r)));
		const dialog = await ask();
		const yes = dialog.getByRole('button', { name: MCP.revokeYes });
		await fireEvent.click(yes);
		await fireEvent.click(yes);
		expect(vi.mocked(runCommand).mock.calls).toEqual([['mcp.key.revoke', { id: 'k1' }]]);
		done({});
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		await waitFor(() => expect(load).toHaveBeenCalledTimes(2));
		expect(goto).not.toHaveBeenCalled();
	});

	it('stays while the command runs: neither Escape nor the cross closes it, so no second one leaves', async () => {
		let done!: (v: object) => void;
		vi.mocked(runCommand).mockReturnValue(new Promise((r) => (done = r)));
		const dialog = await press1();
		await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
		await fireEvent.keyDown(document, { key: 'Escape' });
		for (const close of dialog.getAllByRole('button', { name: KIT.close })) await fireEvent.click(close);
		await new Promise((r) => setTimeout(r, 30));
		expect(screen.getByRole('dialog')).toBeInTheDocument();
		expect(runCommand).toHaveBeenCalledTimes(1);
		done({});
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
	});

	it.each([
		['a refusal', () => Promise.reject(new Problem({ status: 422, title: 'x', detail: 'x' }))],
		['a «no» inside a good answer', () => Promise.resolve({ refused: 'نمی‌شود' })]
	])('keeps the window on %s', async (_w, answer) => {
		vi.mocked(runCommand).mockImplementation(answer as never);
		const dialog = await ask();
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		expect(await dialog.findByRole('alert')).toBeInTheDocument();
		expect(load).toHaveBeenCalledTimes(1);
	});

	const problem = (status: number) => new Problem({ status, title: 'x', detail: 'x' });
	const page = (rows: { key: string; version: number | null }[]): Read => ({ rows: rows.map((r) => ({ ...r, cells: { label: { state: 'value' as const, value: name } } })), next: null });
	async function press1() {
		const dialog = await ask();
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		return dialog;
	}

	it.each([
		['no answer', new TypeError('offline')],
		['a 500', problem(500)],
		['a 504', problem(504)],
		['a 408', problem(408)]
	])('says it does not know after %s and reads the list again', async (_w, error) => {
		vi.mocked(runCommand).mockRejectedValue(error);
		const dialog = await press1();
		expect(await dialog.findByRole('alert')).toHaveTextContent(KIT.pressUnknown);
		await waitFor(() => expect(load).toHaveBeenCalledTimes(2));
	});

	it('offers «again» only when the reading is done, and sends the version it read', async () => {
		vi.mocked(runCommand).mockRejectedValueOnce(new TypeError('offline')).mockResolvedValue({});
		let read!: (v: Read) => void;
		load.mockResolvedValueOnce(page([{ key: 'k1', version: 1 }])).mockReturnValueOnce(new Promise((r) => (read = r)));
		render(ViewTable, { label: 'کلیدها', columns: [{ key: 'label', label: 'نام', kind: 'text' }], load, actions: [{ label: 'دیدن', icon: 'trash', press: { ...press, input: { ...press.input, version: '{{item.version}}' as const } } }], tools: false });
		await fireEvent.click(await screen.findByRole('button', { name: 'دیدن' }));
		const dialog = within(await screen.findByRole('dialog'));
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		const again = await dialog.findByRole('button', { name: new RegExp(KIT.pressAgain) });
		expect(again).toBeDisabled();
		await fireEvent.click(again);
		expect(runCommand).toHaveBeenCalledTimes(1);
		read(page([{ key: 'k1', version: 2 }]));
		await waitFor(() => expect(again).toBeEnabled());
		await fireEvent.click(again);
		expect(vi.mocked(runCommand).mock.calls[1]).toEqual(['mcp.key.revoke', { id: 'k1', version: 2 }]);
	});

	it('closes and says done when the row is gone', async () => {
		vi.mocked(runCommand).mockRejectedValue(problem(504));
		load.mockResolvedValueOnce(page([{ key: 'k1', version: null }])).mockResolvedValueOnce(page([]));
		await press1();
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(toasts.items.map((t) => t.text)).toContain(KIT.pressDone);
	});

	it('leaves only «close» when the reading fails too', async () => {
		vi.mocked(runCommand).mockRejectedValue(problem(504));
		load.mockResolvedValueOnce(page([{ key: 'k1', version: null }])).mockRejectedValueOnce(problem(500));
		const dialog = await press1();
		await waitFor(() => expect(dialog.queryByRole('button', { name: new RegExp(KIT.pressAgain) })).toBeNull());
		expect(dialog.queryByRole('button', { name: MCP.revokeYes })).toBeNull();
		for (const close of dialog.getAllByRole('button', { name: KIT.pressClose })) expect(close).toBeEnabled();
	});

	it.each([
		['the command is not served', () => vi.mocked(served).mockResolvedValue(new Set())],
		['the screen is only read', () => readOnlyContext()]
	])('is not drawn when %s', async (_w, arrange) => {
		const context = arrange();
		table(context instanceof Map ? context : undefined);
		await screen.findByRole('grid');
		await new Promise((r) => setTimeout(r, 20));
		expect(screen.queryByRole('button', { name: 'دیدن' })).toBeNull();
	});

	it('is drawn for no command that has no line, and no command has two', () => {
		expect(Object.keys(PRESS).sort()).toEqual(['availability_override.delete', 'mcp.key.revoke']);
		const line = PRESS['mcp.key.revoke'];
		expect(() => gather({ a: { x: line }, b: { x: line } })).toThrow('has a line already');
		const facts = Object.values(import.meta.glob<Record<string, unknown>>('/src/routes/**/press.json', { eager: true, import: 'default' }));
		expect(facts.flatMap((f) => Object.keys(f)).sort()).toEqual(Object.keys(PRESS).sort());
	});
});
