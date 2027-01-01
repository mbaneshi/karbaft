import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { createRawSnippet, mount, unmount } from 'svelte';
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
import ViewHead from '$lib/view/ViewHead.svelte';
import { schema } from '$lib/api/settings';
import { siteInfo } from '$lib/api/site';
import { goto } from '$app/navigation';
import { me } from '$lib/api/auth';
import { modules } from '$lib/api/modules';
import { Problem } from '$lib/api';
import { FLEET } from '$lib/messages/fleet';
import { AGENT } from '$lib/messages/agent';
import { SHELL } from '$lib/messages/shell';
import { WALLET } from '$lib/wallet';
import { MODULES } from '$lib/messages/modules';

const children = createRawSnippet(() => ({ render: () => '<p>child</p>' }));

describe('dashboard shell', () => {
	it('renders the menu from the route registry and marks the current page', async () => {
		render(Layout, { children });
		const nav = within(await screen.findByRole('navigation', { name: SHELL.menu }));
		const agent = nav.getByRole('link', { name: AGENT.nav });
		expect(agent).toHaveAttribute('href', '/admin/agent');
		expect(agent).toHaveAttribute('aria-current', 'page');
		// Flat: every other section is one row to its first screen, and nothing folds.
		expect(nav.queryAllByRole('button')).toEqual([]);
		expect(nav.getByRole('list', { name: SHELL.sections.assistant })).toContainElement(agent);
		expect(nav.getByRole('link', { name: SHELL.sections.site })).toHaveAttribute('href', '/admin/settings/site');
		expect(nav.getByRole('link', { name: SHELL.sections.money })).toBeInTheDocument();
		expect(nav.queryByRole('link', { name: SHELL.sections.control })).toBeNull(); // no fleet off the control room
		expect(nav.queryByRole('link', { name: FLEET.nav })).toBeNull();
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

	it('never names the tab after a record: a title may be a person’s name', async () => {
		const record = { id: 'r1', version: 1, value: { name: 'خریدار نمونه' }, title_field: 'name', schema: { type: 'object', properties: { name: { type: 'string' } } } };
		const page = createRawSnippet(() => ({
			render: () => '<div></div>',
			setup: (target) => {
				const head = mount(ViewHead, { target, props: { title: 'درخواست‌ها', record } });
				return () => void unmount(head);
			}
		}));
		render(Layout, { children: page });
		expect(await screen.findByRole('heading', { level: 1, name: 'خریدار نمونه' })).toBeInTheDocument();
		await waitFor(() => expect(document.title).toBe(`${AGENT.nav} · کافه نمونه`));
	});

	it('adds the fleet page on the control room', async () => {
		vi.mocked(siteInfo).mockResolvedValueOnce({ site_name: 'اتاق فرمان', operator_name: 'x', bale_bot: false, control_room: true });
		render(Layout, { children });
		const nav = within(await screen.findByRole('navigation', { name: SHELL.menu }));
		await waitFor(() => expect(nav.getAllByRole('link').map((a) => a.getAttribute('href'))).toContain('/admin/fleet'));
	});

	it('asks for the groups and the modules while it still waits for who this is, and draws nothing yet', async () => {
		let answer = (_: Awaited<ReturnType<typeof me>>) => {};
		vi.mocked(me).mockReturnValueOnce(new Promise((done) => (answer = done)));
		vi.mocked(schema).mockClear();
		vi.mocked(modules).mockClear();
		render(Layout, { children });
		await waitFor(() => expect(modules).toHaveBeenCalled());
		expect(schema).toHaveBeenCalled();
		expect(screen.queryByRole('navigation')).toBeNull();
		expect(screen.queryByText('child')).toBeNull();
		answer({ sub: 'u', username: 'admin', perms: ['*:*'] });
		expect(await screen.findByText('child')).toBeInTheDocument();
	});

	it('goes to sign-in when no one is signed in, whichever of the three fails first', async () => {
		vi.mocked(goto).mockClear();
		vi.mocked(me).mockReturnValueOnce(new Promise((_, no) => setTimeout(() => no(new Problem({ status: 401, code: 'auth.unauthenticated', title: '', detail: '' })), 20)));
		vi.mocked(schema).mockRejectedValueOnce(new TypeError('offline'));
		render(Layout, { children });
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/admin/login'));
		expect(screen.queryByRole('alert')).toBeNull();
		expect(screen.queryByText('child')).toBeNull();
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
		await waitFor(() => expect(nav.queryByRole('link', { name: SHELL.sections.money })).toBeNull());
		expect(nav.queryByRole('link', { name: WALLET.nav })).toBeNull();
		expect(nav.getByRole('link', { name: SHELL.sections.system })).toBeInTheDocument();
	});

	// A page of an ended feature: the sentence for everyone, the way to renew only for who may pay for it.
	it.each([
		['may renew', ['*:*'], 'IRR', true],
		['may not renew', ['fleet:read'], 'IRR', false],
		['has no wallet to pay from', ['*:*'], 'EUR', false]
	])('says a feature has ended to someone who %s', async (_, perms, currency, button) => {
		vi.mocked(me).mockResolvedValueOnce({ sub: 'u', username: 'x', perms });
		vi.mocked(siteInfo).mockResolvedValueOnce({ site_name: 'x', operator_name: 'x', bale_bot: false, currency });
		vi.mocked(modules).mockResolvedValueOnce([
			{ id: 'agent', label: 'دستیار', enabled: false, entities: [], locked: { unit: 'agent_30d', feature: 'agent', readable: true, ended_at: '2026-12-30T00:00:00Z' } } as never
		]);
		render(Layout, { children });
		expect(await screen.findByText(MODULES.readOnlyEnded, { exact: false })).toBeInTheDocument();
		if (button) {
			await fireEvent.click(await screen.findByRole('button', { name: MODULES.renew }));
			expect(goto).toHaveBeenCalledWith('/admin/modules?unlock=agent');
		} else {
			await waitFor(() => expect(screen.queryByRole('button', { name: MODULES.renew })).toBeNull());
			expect(screen.queryByRole('link', { name: MODULES.renew })).toBeNull();
		}
	});
});
