import { render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

/**
 * The switch back (#804): with `OPERATOR_HOME_FIRST` off, the home address
 * is the site overview on every site, the control room included, at once
 * and without asking the gate. The other state is `home.test.ts`.
 */
vi.mock('./control/gate', () => ({ OPERATOR_HOME_FIRST: false, HOME_PERMISSION: 'fleet:read', operator: vi.fn() }));
vi.mock('$app/paths', () => ({ base: '/admin' }));
vi.mock('$lib/api/site', async (orig) => ({ ...(await orig<typeof import('$lib/api/site')>()), siteInfo: vi.fn() }));
vi.mock('$lib/api/auth', async (orig) => ({ ...(await orig<typeof import('$lib/api/auth')>()), me: vi.fn() }));
vi.mock('$lib/api/inbox', () => ({ inbox: vi.fn() }));
vi.mock('$lib/api/fleet', async (orig) => ({ ...(await orig<typeof import('$lib/api/fleet')>()), fleetStatus: vi.fn(), listSiteRequests: vi.fn() }));
vi.mock('$lib/api/wallet', async (orig) => ({ ...(await orig<typeof import('$lib/api/wallet')>()), wallet: vi.fn() }));
vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn() }));
vi.mock('$lib/api/onboarding', () => ({ onboarding: vi.fn() }));
vi.mock('$lib/api/bazdid', async (orig) => ({ ...(await orig<typeof import('$lib/api/bazdid')>()), overview: vi.fn() }));

import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as bazdid from '$lib/api/bazdid';
import * as fleet from '$lib/api/fleet';
import * as inboxApi from '$lib/api/inbox';
import * as onb from '$lib/api/onboarding';
import * as ov from '$lib/api/overview';
import * as site from '$lib/api/site';
import * as walletApi from '$lib/api/wallet';
import type { MenuContext } from '$lib/menu';
import { HOME } from '$lib/messages/home';
import { OVERVIEW } from '$lib/messages/overview';
import { settle } from '$lib/testing/drawing';
import Home from './+page.svelte';
import { operator } from './control/gate';
import { menu as controlMenu } from './control/menu';
import { menu as overviewMenu } from './overview/menu';

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

beforeEach(() => {
	vi.resetAllMocks();
	const forbidden = new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' });
	// The control room, and a person who holds every permission: still the site overview.
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true });
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
	vi.mocked(ov.siteOverview).mockRejectedValue(forbidden);
	vi.mocked(onb.onboarding).mockRejectedValue(forbidden);
	vi.mocked(bazdid.overview).mockRejectedValue(forbidden);
	vi.mocked(walletApi.wallet).mockRejectedValue(forbidden);
});

describe('with the operator home not first', () => {
	it('the home address draws the site overview at once and never asks the gate', async () => {
		render(Home);
		// in the first frame: no wait for who the site is
		expect(screen.getByText(OVERVIEW.intro)).toBeInTheDocument();
		await settle();
		expect(screen.queryByText(HOME.title)).not.toBeInTheDocument();
		expect(operator).not.toHaveBeenCalled();
		expect(auth.me).not.toHaveBeenCalled();
		expect(inboxApi.inbox).not.toHaveBeenCalled();
		expect(fleet.fleetStatus).not.toHaveBeenCalled();
		expect(fleet.listSiteRequests).not.toHaveBeenCalled();
	});

	it('the menu leads to the control address, and has no second entry for the site overview', () => {
		const ctx: MenuContext = { groups: [], entities: [], perms: ['*:*'], controlRoom: true };
		expect(controlMenu(ctx).map((e) => e.href)).toEqual(['/control']);
		expect(overviewMenu(ctx)).toEqual([]);
		// off the control room neither is there, in this state too
		expect(controlMenu({ ...ctx, controlRoom: false })).toEqual([]);
		expect(overviewMenu({ ...ctx, controlRoom: false })).toEqual([]);
	});
});
