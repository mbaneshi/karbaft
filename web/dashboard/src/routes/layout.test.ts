import { render, screen, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/admin/agent'), params: {} } }));
vi.mock('$lib/api/auth', () => ({
	me: vi.fn().mockResolvedValue({ sub: 'u', username: 'admin', perms: ['*:*'] }),
	logout: vi.fn()
}));
vi.mock('$lib/api/settings', () => ({ schema: vi.fn().mockResolvedValue({ groups: [{ group: 'site', label: 'تنظیمات سایت' }] }) }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn().mockResolvedValue([]) }));

import Layout from './+layout.svelte';
import { AGENT } from '$lib/messages/agent';

describe('dashboard shell', () => {
	it('renders the menu from the route registry and marks the current page', async () => {
		const children = createRawSnippet(() => ({ render: () => '<p>child</p>' }));
		render(Layout, { children });
		const agent = await screen.findByRole('link', { name: AGENT.nav });
		expect(agent).toHaveAttribute('href', '/admin/agent');
		expect(agent).toHaveAttribute('aria-current', 'page');
		await waitFor(() => expect(screen.getByRole('link', { name: 'تنظیمات سایت' })).toHaveAttribute('href', '/admin/settings/site'));
		expect(screen.getAllByRole('link')).toHaveLength(7); // one settings group, no entity types, six screens
	});
});
