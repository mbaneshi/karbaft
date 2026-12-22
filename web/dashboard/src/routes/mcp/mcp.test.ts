import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/mcp', async (orig) => {
	const real = await orig<typeof import('$lib/api/mcp')>();
	return { ...real, mcpKeys: vi.fn(), mcpTypes: vi.fn(), createMcpKey: vi.fn(), revokeMcpKey: vi.fn() };
});

import * as api from '$lib/api/mcp';
import { Problem } from '$lib/api';
import { buildMenu, routeMenus } from '$lib/menu';
import { MCP } from '$lib/messages/mcp';
import Page from './+page.svelte';

const TYPES: api.McpType[] = [
	{ type: 'faq_item', label: 'پرسش‌های متداول', read: false, propose: true },
	{ type: 'shop_product', label: 'کالاها', read: true, propose: true }
];

function key(id: string, extra: Partial<api.McpKey> = {}): api.McpKey {
	return {
		id,
		label: `کلید ${id}`,
		created_at: '2026-12-07T10:00:00.000Z',
		expires_at: '2027-03-07T10:00:00.000Z',
		last_used_at: null,
		...extra
	};
}

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.mcpTypes).mockResolvedValue({ items: TYPES });
});

describe('outside assistants page', () => {
	it('lists the active keys with Jalali dates, their reach, and never a key', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValue({ keys: [key('a'), key('b', { types: ['shop_product'] })] });
		render(Page);
		await waitFor(() => expect(screen.getByText('کلید a')).toBeInTheDocument());
		expect(screen.getByText(MCP.all)).toBeInTheDocument();
		// The limited key shows the record type's label, not its code name.
		expect(screen.getByText('کالاها')).toBeInTheDocument();
		expect(screen.getAllByText(MCP.never)).toHaveLength(2);
		expect(document.body.textContent).toContain('۱۴۰۵');
		expect(document.body.textContent).not.toContain('karb_mcp_');
	});

	it('makes a key for everything and shows it once', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValueOnce({ keys: [] }).mockResolvedValueOnce({ keys: [key('n')] });
		vi.mocked(api.createMcpKey).mockResolvedValue({ id: 'n', key: 'karb_mcp_secret', expires_at: '2027-03-07T10:00:00.000Z' });
		render(Page);
		expect(await screen.findByTestId('empty')).toHaveTextContent(MCP.empty);
		await fireEvent.input(screen.getByLabelText(MCP.label, { exact: false }), { target: { value: ' دستیار رایانه ' } });
		await fireEvent.click(screen.getByRole('button', { name: MCP.create }));
		await waitFor(() => expect(screen.getByTestId('fresh-key')).toHaveTextContent('karb_mcp_secret'));
		expect(api.createMcpKey).toHaveBeenCalledWith('دستیار رایانه', undefined, false);
		expect(screen.getByTestId('fresh')).toHaveTextContent('/v1/mcp');
		// Dismissed: the key is gone from the page for good.
		await fireEvent.click(screen.getByRole('button', { name: MCP.done }));
		expect(screen.queryByTestId('fresh')).not.toBeInTheDocument();
		expect(document.body.textContent).not.toContain('karb_mcp_secret');
	});

	it('limits a key to the chosen record types, and asks for at least one', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValue({ keys: [] });
		vi.mocked(api.createMcpKey).mockResolvedValue({ id: 'n', key: 'karb_mcp_x', expires_at: '2027-03-07T10:00:00.000Z' });
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.input(screen.getByLabelText(MCP.label, { exact: false }), { target: { value: 'فروشگاه' } });
		await fireEvent.click(screen.getByLabelText(MCP.scopeSome, { exact: false }));
		await fireEvent.click(screen.getByRole('button', { name: MCP.create }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent(MCP.scopeNone));
		expect(api.createMcpKey).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByLabelText('کالاها', { exact: false }));
		await fireEvent.click(screen.getByRole('button', { name: MCP.create }));
		await waitFor(() => expect(api.createMcpKey).toHaveBeenCalledWith('فروشگاه', ['shop_product'], false));
	});

	it('revokes a key only after a second, explicit yes', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValue({ keys: [key('a')] });
		vi.mocked(api.revokeMcpKey).mockResolvedValue({ revoked: true });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: MCP.revoke }));
		expect(api.revokeMcpKey).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: MCP.revokeYes }));
		expect(api.revokeMcpKey).toHaveBeenCalledWith('a');
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(MCP.revoked));
		expect(screen.getByTestId('empty')).toBeInTheDocument();
	});

	it('explains a refused key in Persian', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValue({ keys: [] });
		vi.mocked(api.createMcpKey).mockRejectedValue(
			new Problem({
				status: 422,
				title: 'Invalid',
				detail: 'x',
				code: 'validation.failed',
				error_codes: { '': 'mcp.too_many_keys' }
			})
		);
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.input(screen.getByLabelText(MCP.label, { exact: false }), { target: { value: 'x' } });
		await fireEvent.click(screen.getByRole('button', { name: MCP.create }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('اول یکی را لغو کنید'));
	});

	it('is in the menu only while the site has the module on', () => {
		const ctx = { groups: [], entities: [], perms: ['*:*'] };
		const hrefs = (modules?: string[]) => buildMenu(routeMenus, { ...ctx, modules }).map((e) => e.href);
		expect(hrefs()).not.toContain('/mcp');
		expect(hrefs(['faq'])).not.toContain('/mcp');
		expect(hrefs(['faq', 'mcp'])).toContain('/mcp');
		expect(buildMenu(routeMenus, { ...ctx, perms: ['lead:read'], modules: ['mcp'] }).map((e) => e.href)).not.toContain('/mcp');
	});

	it('keeps unpublished records from a new key unless its maker ticks them in', async () => {
		vi.mocked(api.mcpKeys).mockResolvedValue({ keys: [key('a', { unpublished: true })] });
		vi.mocked(api.createMcpKey).mockResolvedValue({ id: 'n', key: 'karb_mcp_x', expires_at: '2027-03-07T10:00:00.000Z' });
		const first = render(Page);
		const box = await screen.findByLabelText(MCP.unpublished, { exact: false });
		expect(box).not.toBeChecked();
		// A key that has it says so in the list.
		expect(screen.getByText(MCP.seesUnpublished)).toBeInTheDocument();
		await fireEvent.input(screen.getByLabelText(MCP.label, { exact: false }), { target: { value: 'x' } });
		await fireEvent.click(box);
		await fireEvent.click(screen.getByRole('button', { name: MCP.create }));
		await waitFor(() => expect(api.createMcpKey).toHaveBeenCalledWith('x', undefined, true));
		first.unmount();
		// Nothing can be read: there is nothing to choose.
		vi.mocked(api.mcpTypes).mockResolvedValue({ items: [TYPES[0]] });
		render(Page);
		await screen.findByLabelText(MCP.scopeSome, { exact: false });
		expect(screen.queryByLabelText(MCP.unpublished, { exact: false })).not.toBeInTheDocument();
	});
});
