import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '/admin' }));
vi.mock('$lib/api/site', async (orig) => ({ ...(await orig<typeof import('$lib/api/site')>()), siteInfo: vi.fn() }));
vi.mock('$lib/api/auth', async (orig) => ({ ...(await orig<typeof import('$lib/api/auth')>()), me: vi.fn() }));
vi.mock('$lib/api/inbox', () => ({ inbox: vi.fn() }));
vi.mock('$lib/api/fleet', async (orig) => ({ ...(await orig<typeof import('$lib/api/fleet')>()), fleetStatus: vi.fn(), listSiteRequests: vi.fn(), siteAction: vi.fn() }));
vi.mock('$lib/api/wallet', async (orig) => ({ ...(await orig<typeof import('$lib/api/wallet')>()), wallet: vi.fn() }));
// What the site overview asks, so that it draws quietly when the home address chooses it.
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
import { problemMessage } from '$lib/messages';
import { KIT } from '$lib/messages/kit';
import { HOME } from '$lib/messages/home';
import { OVERVIEW } from '$lib/messages/overview';
import { SCREENS } from '$lib/screens';
import { settle } from '$lib/testing/drawing';
import type { WalletStatus } from '$lib/types';
import type { ViewNode } from '$lib/api/views';
import Home from './+page.svelte';
import Control from './control/+page.svelte';
import { HOME_PERMISSION, OPERATOR_HOME_FIRST } from './control/gate';
import { menu as controlMenu } from './control/menu';
import Overview from './overview/+page.svelte';
import { menu as overviewMenu } from './overview/menu';

/**
 * Who gets the operator home, and where (#804, step 1): only on the control
 * room, only a person who holds `fleet:read`; nothing of it is asked for
 * anyone else, and a customer's site keeps its home.
 */

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const WALLET: WalletStatus = {
	mode: 'prepaid',
	balance_rial: 2_000_000,
	held_rial: 150_000,
	available_rial: 1_850_000,
	holds: [],
	totals: [{ capability: 'ai', spent_rial: 642_000, quantity: 120, uses: 38 }],
	prices: { ai_hold_rial: 0, min_charge_rial: 0, ai_markup_percent: 0, ai_models: [], units: [] },
	prices_source: 'default'
};

const REPORTED = new Date(Date.now() - 120_000).toISOString();

/** The four reads' own clients, in the screen's order. */
const reads = () => [vi.mocked(inboxApi.inbox), vi.mocked(fleet.fleetStatus), vi.mocked(fleet.listSiteRequests), vi.mocked(walletApi.wallet)];

/** The section titles and their addresses, read from the document the screen draws. */
function sections(): { title: string; href: string }[] {
	const out: { title: string; href: string }[] = [];
	const walk = (n: ViewNode) => {
		if (n.type === 'view-section') out.push({ title: String(n.props?.title), href: String(n.props?.href) });
		for (const c of n.children ?? []) walk(c);
	};
	walk(SCREENS['operator-home'].root);
	return out;
}

const as = (control_room: boolean | undefined, perms: string[]) => {
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room });
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms });
};

beforeEach(() => {
	vi.resetAllMocks();
	localStorage.clear();
	sessionStorage.clear();
	vi.mocked(inboxApi.inbox).mockResolvedValue({
		items: [{ source: 'proposal', id: 'p1', summary: 'یک پرسش تازه', created_at: '2026-12-08T05:30:00Z', expires_at: null, href: '/inbox', approve: null, reject: null, detail: {} }],
		failed: []
	});
	vi.mocked(fleet.fleetStatus).mockResolvedValue({
		stale_after_secs: 900,
		zone: null,
		hosts: [
			{
				host_id: 'mizban-1',
				received_at: REPORTED,
				ok: true,
				error: null,
				last_ok_at: REPORTED,
				report: {
					protocol: 'v1',
					agent_version: '0.1.0',
					host_id: 'mizban-1',
					generated_at: REPORTED,
					disk_free_bytes: 1,
					sites: [{ site: 'lab', domain: 'lab.example.ir', unit: 'active', version: '0.18.0', ready: true, newest_backup_at: null }],
					offsite: null
				}
			}
		]
	});
	vi.mocked(fleet.listSiteRequests).mockResolvedValue({
		items: [
			{
				id: 'r1',
				version: 1,
				updated_at: '2026-12-08T05:30:00Z',
				data: { site: 'demo-lab', pack: 'professional', business_name: 'کلینیک لبخند', city: 'شیراز', phone: '09121234567', consent: true, host_id: 'mizban-1', state: 'requested' }
			}
		],
		next: null
	});
	vi.mocked(walletApi.wallet).mockResolvedValue(WALLET);
	// The site overview's own reads: refused or empty, it still draws its header.
	const forbidden = new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' });
	vi.mocked(ov.siteOverview).mockRejectedValue(forbidden);
	vi.mocked(onb.onboarding).mockRejectedValue(forbidden);
	vi.mocked(bazdid.overview).mockRejectedValue(forbidden);
});

afterEach(() => {
	document.body.innerHTML = '';
});

/** The operator home, drawn and settled: its four regions in document order. */
async function operatorHome(): Promise<HTMLElement[]> {
	expect(await screen.findByRole('heading', { level: 1, name: HOME.title })).toBeInTheDocument();
	await settle();
	return sections().map((s) => screen.getByRole('region', { name: s.title }));
}

async function siteOverview() {
	expect(await screen.findByText(OVERVIEW.intro)).toBeInTheDocument();
	await settle();
	expect(screen.queryByText(HOME.title)).not.toBeInTheDocument();
	expect(screen.queryByText(HOME.intro)).not.toBeInTheDocument();
}

describe('the home address', () => {
	it('on the control room a person with fleet:read gets the operator home at the home address', async () => {
		as(true, [HOME_PERMISSION]);
		render(Home);
		const regions = await operatorHome();
		expect(regions).toHaveLength(4);
		// in the document's order: what waits, hosts and sites, requests, money
		for (let i = 1; i < regions.length; i++) {
			expect(regions[i - 1].compareDocumentPosition(regions[i]) & Node.DOCUMENT_POSITION_FOLLOWING, sections()[i].title).toBeTruthy();
		}
		expect(sections().map((s) => s.href)).toEqual(['/inbox', '/fleet', '/fleet/requests', '/usage']);
		sections().forEach((s, i) => expect(within(regions[i]).getAllByRole('link')[0]).toHaveAttribute('href', `/admin${s.href}`));
		expect(screen.getByRole('link', { name: HOME.siteStatus })).toHaveAttribute('href', '/admin/overview');
		// each block holds what its route answered
		expect(regions[0]).toHaveTextContent('یک پرسش تازه');
		// a site request that waits for the yes is a decision too, one press away
		expect(within(regions[0]).getByRole('link', { name: 'کلینیک لبخند' })).toHaveAttribute('href', '/admin/fleet/requests?request=r1');
		expect(regions[1]).toHaveTextContent('lab.example.ir');
		expect(regions[2]).toHaveTextContent('demo-lab');
		expect(within(regions[3]).getAllByRole('article')).toHaveLength(3);
		// and the site overview was not drawn beside it
		expect(screen.queryByText(OVERVIEW.intro)).not.toBeInTheDocument();
		expect(ov.siteOverview).not.toHaveBeenCalled();
	});

	it('a site request shows no phone and no city on the home', async () => {
		as(true, ['*:*']);
		const { container } = render(Home);
		const regions = await operatorHome();
		expect(regions[2]).toHaveTextContent('کلینیک لبخند');
		expect(container).not.toHaveTextContent('09121234567');
		expect(container).not.toHaveTextContent('۰۹۱۲۱۲۳۴۵۶۷');
		expect(container).not.toHaveTextContent('شیراز');
	});

	it("without fleet:read the home address draws the site overview and asks none of the home's reads", async () => {
		as(true, ['page:*', 'wallet:read']);
		render(Home);
		await siteOverview();
		expect(inboxApi.inbox).not.toHaveBeenCalled();
		expect(fleet.fleetStatus).not.toHaveBeenCalled();
		expect(fleet.listSiteRequests).not.toHaveBeenCalled();
		expect(screen.queryByRole('link', { name: HOME.siteStatus })).not.toBeInTheDocument();
	});

	it("on a customer's site the owner gets the site overview, and the gate asks only who the site is", async () => {
		for (const flag of [false, undefined]) {
			as(flag, ['*:*']);
			const view = render(Home);
			await siteOverview();
			// every permission, and still not asked who the person is: the site said it is not the control room
			expect(auth.me).not.toHaveBeenCalled();
			expect(inboxApi.inbox).not.toHaveBeenCalled();
			expect(fleet.fleetStatus).not.toHaveBeenCalled();
			expect(fleet.listSiteRequests).not.toHaveBeenCalled();
			view.unmount();
			vi.mocked(auth.me).mockClear();
		}
	});

	it('when the site does not say who it is, the home address draws the site overview', async () => {
		as(true, ['*:*']);
		vi.mocked(site.siteInfo).mockRejectedValue(new TypeError('offline'));
		const first = render(Home);
		await siteOverview();
		expect(auth.me).not.toHaveBeenCalled();
		for (const read of reads().slice(0, 3)) expect(read).not.toHaveBeenCalled();
		first.unmount();

		// and when the site answers but the person cannot be read
		as(true, ['*:*']);
		vi.mocked(auth.me).mockRejectedValue(new Problem({ status: 401, title: 'unauthenticated', detail: '', code: 'auth.unauthenticated' }));
		render(Home);
		await siteOverview();
		for (const read of reads().slice(0, 3)) expect(read).not.toHaveBeenCalled();
	});

	it('nothing is drawn or asked before the site has said who it is', async () => {
		let answer: (v: site.SiteInfo) => void = () => {};
		vi.mocked(site.siteInfo).mockReturnValue(new Promise((r) => (answer = r)));
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'u', perms: ['*:*'] });
		const { container } = render(Home);
		await settle();
		expect(container.querySelector('h1')).toBeNull();
		for (const read of reads()) expect(read).not.toHaveBeenCalled();
		expect(ov.siteOverview).not.toHaveBeenCalled();
		answer({ site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true });
		expect(await operatorHome()).toHaveLength(4);
	});
});

describe('the operator home reads for itself', () => {
	it('each read is asked once per drawing', async () => {
		as(true, ['*:*']);
		render(Home);
		await operatorHome();
		for (const read of reads()) expect(read).toHaveBeenCalledTimes(1);
	});

	it('refresh reads the four again', async () => {
		as(true, ['*:*']);
		render(Home);
		await operatorHome();
		vi.mocked(inboxApi.inbox).mockResolvedValue({ items: [], failed: [] });
		await fireEvent.click(screen.getByRole('button', { name: HOME.refresh }));
		await settle();
		for (const read of reads()) expect(read).toHaveBeenCalledTimes(2);
		// the second answer is what shows
		const waiting = screen.getByRole('region', { name: sections()[0].title });
		expect(waiting).not.toHaveTextContent('یک پرسش تازه');
		// only the site request still waits
		expect(within(waiting).getAllByRole('listitem')).toHaveLength(1);
	});

	it('a read that fails leaves the other three drawn', async () => {
		as(true, [HOME_PERMISSION, 'fleet_site_request:read']);
		const refused = new Problem({ status: 500, title: 'broken', detail: 'something inside broke', code: 'internal' });
		vi.mocked(walletApi.wallet).mockRejectedValue(refused);
		render(Home);
		const regions = await operatorHome();
		const alerts = screen.getAllByRole('alert');
		expect(alerts).toHaveLength(1);
		expect(regions[3]).toContainElement(alerts[0]);
		expect(alerts[0]).toHaveTextContent(problemMessage(refused));
		expect(alerts[0]).not.toHaveTextContent(refused.detail);
		expect(within(regions[3]).queryByRole('article')).toBeNull();
		// its heading and its link stay, so the full screen is still one step away
		expect(within(regions[3]).getByRole('link')).toHaveAttribute('href', '/admin/usage');
		for (const region of regions.slice(0, 3)) expect(within(region).getAllByRole('listitem').length).toBeGreaterThan(0);
	});

	it('a read that is refused takes its block, title and all, and the screen says so once', async () => {
		as(true, [HOME_PERMISSION, 'fleet_site_request:read']);
		vi.mocked(walletApi.wallet).mockRejectedValue(new Problem({ status: 403, title: 'forbidden', detail: '', code: 'auth.forbidden' }));
		render(Home);
		expect(await screen.findByText(KIT.partsHidden)).toBeInTheDocument();
		await settle();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(screen.queryByRole('region', { name: sections()[3].title })).toBeNull();
		for (const s of sections().slice(0, 3)) expect(screen.getByRole('region', { name: s.title })).toBeInTheDocument();
	});

	it('a block that waits says so in its own place', async () => {
		as(true, ['*:*']);
		vi.mocked(fleet.fleetStatus).mockReturnValue(new Promise(() => {}));
		render(Home);
		const regions = await operatorHome();
		expect(regions[1].querySelector('[aria-busy="true"]')).not.toBeNull();
		for (const i of [0, 2, 3]) expect(regions[i].querySelector('[aria-busy="true"]'), sections()[i].title).toBeNull();
	});
});

describe('the control address and the overview address', () => {
	it('the control address draws the same screen, and says so to anyone else', async () => {
		as(true, [HOME_PERMISSION]);
		const first = render(Control);
		expect(await operatorHome()).toHaveLength(4);
		for (const read of reads()) expect(read).toHaveBeenCalledTimes(1);
		first.unmount();
		vi.clearAllMocks();

		const others: [boolean | undefined, string[]][] = [
			[false, ['*:*']],
			[undefined, ['*:*']],
			[true, ['page:*']]
		];
		for (const [flag, perms] of others) {
			as(flag, perms);
			const view = render(Control);
			expect(await screen.findByText(HOME.notHere)).toBeInTheDocument();
			await settle();
			expect(screen.queryByRole('heading', { name: HOME.title })).not.toBeInTheDocument();
			expect(screen.queryByRole('region')).not.toBeInTheDocument();
			for (const read of reads()) expect(read).not.toHaveBeenCalled();
			view.unmount();
		}
	});

	it('the overview address draws the site overview, whoever asks', async () => {
		as(true, ['*:*']);
		render(Overview);
		await siteOverview();
		for (const read of reads().slice(0, 3)) expect(read).not.toHaveBeenCalled();
	});
});

describe('the menu entries', () => {
	const ctx = (controlRoom: boolean | undefined, perms: string[]): MenuContext => ({ groups: [], entities: [], perms, controlRoom });

	it('the default on merge is the operator home first', () => {
		expect(OPERATOR_HOME_FIRST).toBe(true);
		expect(HOME_PERMISSION).toBe('fleet:read');
	});

	it('while the operator home is first, the site overview has an entry and the control address has none', () => {
		expect(overviewMenu(ctx(true, [HOME_PERMISSION]))).toEqual([
			{ label: HOME.siteStatus, href: '/overview', icon: 'globe', order: 48, permission: HOME_PERMISSION, section: 'system' }
		]);
		expect(overviewMenu(ctx(true, ['*:*']), true)).toHaveLength(1);
		expect(controlMenu(ctx(true, ['*:*']))).toEqual([]);
		expect(controlMenu(ctx(true, ['*:*']), true)).toEqual([]);
	});

	it('with the default off, the control address has an entry and the site overview has none', () => {
		expect(controlMenu(ctx(true, [HOME_PERMISSION]), false)).toEqual([
			{ label: HOME.nav, href: '/control', icon: 'bell', order: 58, permission: HOME_PERMISSION, section: 'control' }
		]);
		expect(overviewMenu(ctx(true, ['*:*']), false)).toEqual([]);
	});

	it('off the control room, and without the permission, neither has an entry', () => {
		for (const first of [true, false]) {
			for (const c of [ctx(false, ['*:*']), ctx(undefined, ['*:*']), ctx(true, ['page:*', 'wallet:read']), ctx(true, [])]) {
				expect(overviewMenu(c, first)).toEqual([]);
				expect(controlMenu(c, first)).toEqual([]);
			}
		}
	});
});

describe('accepting a request from its row (#852)', () => {
	const acceptButton = () => screen.queryByRole('button', { name: HOME.acceptNamed('demo-lab') });

	it('asks first, then accepts and reads again', async () => {
		as(true, [HOME_PERMISSION, 'fleet:accept']);
		vi.mocked(fleet.siteAction).mockResolvedValue({ id: 'r1', job_id: 'j1' });
		render(Home);
		await operatorHome();
		await fireEvent.click(acceptButton()!);
		const dialog = await screen.findByRole('dialog', { name: HOME.acceptTitle });
		expect(dialog).toHaveTextContent('demo-lab');
		expect(fleet.siteAction).not.toHaveBeenCalled();
		await fireEvent.click(within(dialog).getByRole('button', { name: HOME.acceptConfirm }));
		await waitFor(() => expect(fleet.siteAction).toHaveBeenCalledWith('accept', 'r1'));
		await waitFor(() => expect(fleet.listSiteRequests).toHaveBeenCalledTimes(2));
	});

	it('cancelling accepts nothing', async () => {
		as(true, ['*:*']);
		render(Home);
		await operatorHome();
		await fireEvent.click(acceptButton()!);
		const dialog = await screen.findByRole('dialog', { name: HOME.acceptTitle });
		await fireEvent.click(within(dialog).getByRole('button', { name: HOME.cancel }));
		await settle();
		expect(fleet.siteAction).not.toHaveBeenCalled();
	});

	it('a person without fleet:accept sees no action', async () => {
		as(true, [HOME_PERMISSION, 'fleet_site_request:read']);
		render(Home);
		const regions = await operatorHome();
		expect(regions[2]).toHaveTextContent('demo-lab');
		expect(acceptButton()).toBeNull();
	});
});
