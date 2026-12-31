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
import { MCP } from '../../routes/mcp/messages';
import { gather, PRESS, served } from './press';
import ViewTable from './ViewTable.svelte';

const press = { command: 'mcp.key.revoke', input: { id: '{{item.id}}' as const } };
const actions = [{ label: 'دیدن', icon: 'trash', press }];
const name = 'کلیدی با نامِ بسیار بلند'.repeat(5);
const load = vi.fn(async () => ({ rows: [{ key: 'k1', version: null, cells: { label: { state: 'value' as const, value: name } } }], next: null }));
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

	it.each([
		['a refusal', () => Promise.reject(new Problem({ type: 'x', title: 'x', status: 422, detail: 'x' } as never))],
		['a «no» inside a good answer', () => Promise.resolve({ refused: 'نمی‌شود' })]
	])('keeps the window on %s', async (_w, answer) => {
		vi.mocked(runCommand).mockImplementation(answer as never);
		const dialog = await ask();
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		expect(await dialog.findByRole('alert')).toBeInTheDocument();
		expect(load).toHaveBeenCalledTimes(1);
	});

	it('says it does not know when no answer came, reads again, and only then offers «again»', async () => {
		vi.mocked(runCommand).mockRejectedValue(new TypeError('offline'));
		const dialog = await ask();
		await fireEvent.click(dialog.getByRole('button', { name: MCP.revokeYes }));
		expect(await dialog.findByRole('alert')).toHaveTextContent(KIT.pressUnknown);
		await waitFor(() => expect(load).toHaveBeenCalledTimes(2));
		expect(dialog.getByRole('button', { name: KIT.pressAgain })).toBeInTheDocument();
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
		expect(Object.keys(PRESS)).toEqual(['mcp.key.revoke']);
		const line = PRESS['mcp.key.revoke'];
		expect(() => gather({ a: { x: line }, b: { x: line } })).toThrow('has a line already');
		const facts = Object.values(import.meta.glob<Record<string, unknown>>('/src/routes/**/press.json', { eager: true, import: 'default' }));
		expect(facts.flatMap((f) => Object.keys(f))).toEqual(Object.keys(PRESS));
	});
});
