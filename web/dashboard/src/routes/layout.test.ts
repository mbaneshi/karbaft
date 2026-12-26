import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://x/admin/agent'), params: {} } }));
vi.mock('$lib/api/auth', () => ({
	me: vi.fn().mockResolvedValue({ sub: 'u', username: 'admin', perms: ['*:*'] }),
	logout: vi.fn()
}));
vi.mock('$lib/api/settings', () => ({ schema: vi.fn().mockResolvedValue({ groups: [{ group: 'site', label: 'نام و شعار سایت' }] }) }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn().mockResolvedValue([]) }));
vi.mock('$lib/api/site', () => ({
	siteInfo: vi.fn().mockResolvedValue({ site_name: 'کافه نمونه', operator_name: 'x', currency: 'IRR' }),
	version: vi.fn().mockResolvedValue({ version: '0.9.0', build: 'abc' })
}));

import Layout from './+layout.svelte';
import { schema } from '$lib/api/settings';
import { siteInfo } from '$lib/api/site';
import { FLEET } from '$lib/messages/fleet';
import { AGENT } from '$lib/messages/agent';
import { SHELL } from '$lib/messages/shell';
import { WALLET } from '$lib/wallet';

const children = createRawSnippet(() => ({ render: () => '<p>child</p>' }));

describe('dashboard shell', () => {
	it('renders the menu from the route registry and marks the current page', async () => {
		render(Layout, { children });
		const nav = within(await screen.findByRole('navigation', { name: SHELL.menu }));
		const agent = nav.getByRole('link', { name: AGENT.nav });
		expect(agent).toHaveAttribute('href', '/admin/agent');
		expect(agent).toHaveAttribute('aria-current', 'page');
		// Other sections start closed: their links are in the DOM but hidden.
		expect(nav.getByRole('link', { name: 'نام و شعار سایت', hidden: true })).toHaveAttribute('href', '/admin/settings/site');
		expect(nav.getAllByRole('link', { hidden: true })).toHaveLength(18); // home, the guide, one settings group, no entity types, fifteen screens (no fleet off the control room)
		expect(nav.queryByRole('link', { name: FLEET.nav, hidden: true })).toBeNull();
		expect(nav.getByRole('button', { name: SHELL.sections.assistant })).toHaveAttribute('aria-expanded', 'true');
		expect(nav.getByRole('button', { name: SHELL.sections.site })).toHaveAttribute('aria-expanded', 'false');
	});

	it('shows breadcrumbs, the site name, the version and the account menu', async () => {
		render(Layout, { children });
		const crumbs = within(await screen.findByRole('navigation', { name: 'مسیر صفحه' }));
		await waitFor(() => expect(crumbs.getByRole('link', { name: 'کافه نمونه' })).toHaveAttribute('href', '/admin/'));
		expect(crumbs.getByText(AGENT.nav)).toHaveAttribute('aria-current', 'page');
		expect(await screen.findByText('۰.۹.۰')).toBeInTheDocument();
		expect(screen.getByRole('button', { name: /حساب کاربری/ })).toHaveTextContent('admin');
		expect(screen.getByText('child')).toBeInTheDocument();
	});

	it('adds the fleet page on the control room', async () => {
		vi.mocked(siteInfo).mockResolvedValueOnce({ site_name: 'اتاق فرمان', operator_name: 'x', bale_bot: false, control_room: true });
		render(Layout, { children });
		const nav = within(await screen.findByRole('navigation', { name: SHELL.menu }));
		await waitFor(() => expect(nav.getByRole('link', { name: FLEET.nav, hidden: true })).toHaveAttribute('href', '/admin/fleet'));
	});

	it('shows a retryable error panel when the dashboard cannot load', async () => {
		vi.mocked(schema).mockRejectedValueOnce(new TypeError('offline'));
		render(Layout, { children });
		const alert = await screen.findByRole('alert');
		expect(alert).toHaveTextContent('تلاش دوباره');
		await fireEvent.click(within(alert).getByRole('button', { name: 'تلاش دوباره' }));
		expect(await screen.findByRole('navigation', { name: SHELL.menu })).toBeInTheDocument();
	});
	it('leaves the rial-only screens out of the menu on a site that is not rial', async () => {
		vi.mocked(siteInfo).mockResolvedValueOnce({ site_name: 'x', operator_name: 'x', bale_bot: false, currency: 'EUR' });
		render(Layout, { children });
		const nav = within(await screen.findByRole('navigation', { name: SHELL.menu }));
		// Wallet, usage and plans (three entries) wait for a site known to be rial.
		await waitFor(() => expect(nav.getAllByRole('link', { hidden: true })).toHaveLength(15));
		expect(nav.queryByRole('link', { name: WALLET.nav, hidden: true })).toBeNull();
	});
});
