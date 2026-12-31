import type { Page } from '@playwright/test';
import type { WalletStatus } from '../src/lib/types';
import { walletReads } from './walletMock';
import { NOW } from './fixtures';

/**
 * The mocked API behind the operator home (#804), on top of `fixtures.ts`
 * (its clock is 17 Azar 1405, 2026-12-08). `loaded`: something in every
 * block. `empty`: what a new control room shows on its first day.
 */
export type View = 'loaded' | 'empty';

/** An instant so many minutes before the fixed clock. */
const ago = (minutes: number) => new Date(NOW.getTime() - minutes * 60_000).toISOString();

export const CONTROL_ROOM = { site_name: 'کاربافت', operator_name: 'کاربافت', bale_bot: true, control_room: true };

const item = (source: string, id: string, summary: string, minutes: number, detail: Record<string, unknown> = {}) => ({
	source,
	id,
	summary,
	created_at: ago(minutes),
	expires_at: null,
	href: '/inbox',
	approve: null,
	reject: null,
	detail
});

const INBOX = {
	items: [
		item('proposal', 'p1', 'افزودن یک پرسش تازه به پرسش‌های پرتکرار', 2 * 24 * 60),
		item('changeset', 'c1', 'تیتر تازه برای صفحهٔ اصلی', 21 * 60, { pages: ['home'] }),
		item('crm_outreach_draft', 'd1', 'پیام پیگیری برای کلینیک لبخند', 30, { provenance: 'untrusted', channel: 'sms' })
	],
	failed: []
};

const site = (name: string, ready: boolean) => ({ site: name, domain: `${name}.example.ir`, unit: 'active', version: '0.18.21', ready, newest_backup_at: ago(8 * 60) });

const report = (host: string, minutes: number, sites: ReturnType<typeof site>[]) => ({
	protocol: 'v1',
	agent_version: '0.18.21',
	host_id: host,
	generated_at: ago(minutes),
	disk_free_bytes: 42 * 1024 ** 3,
	sites,
	offsite: null
});

const FLEET = {
	stale_after_secs: 900,
	zone: 'example.ir',
	provision_blockers: [],
	hosts: [
		// healthy, reported two minutes ago: three sites, one of them not ready
		{ host_id: 'mizban-1', received_at: ago(2), ok: true, error: null, last_ok_at: ago(2), report: report('mizban-1', 2, [site('lab', true), site('noor', false), site('sina', true)]) },
		// unreachable since an hour: its one site is only a memory
		{ host_id: 'mizban-2', received_at: ago(2), ok: false, error: 'unreachable', last_ok_at: ago(60), report: report('mizban-2', 60, [site('rose', true)]) }
	]
};

const request = (id: string, name: string, business: string, state: string, minutes: number) => ({
	id,
	version: 2,
	updated_at: ago(minutes),
	data: { site: name, pack: 'professional', business_name: business, city: 'شیراز', phone: '09121234567', consent: true, host_id: 'mizban-1', state }
});

const REQUESTS = {
	items: [
		request('r2', 'demo-noor', 'سالن زیبایی نور', 'provisioning', 20),
		request('r1', 'demo-lab', 'کلینیک لبخند', 'requested', 90),
		request('r3', 'demo-rose', 'دفتر وکالت رز', 'link_failed', 5 * 60),
		request('r4', 'demo-sina', 'داروخانهٔ سینا', 'ready', 26 * 60),
		request('r5', 'demo-park', 'فروشگاه پارک', 'failed', 2 * 24 * 60)
	],
	next: null
};

const PRICES: WalletStatus['prices'] = { ai_hold_rial: 0, min_charge_rial: 0, ai_markup_percent: 0, ai_models: [], units: [] };

const WALLET: WalletStatus = {
	mode: 'prepaid',
	balance_rial: 2_000_000,
	held_rial: 150_000,
	available_rial: 1_850_000,
	holds: [],
	totals: [
		{ capability: 'ai', spent_rial: 600_000, quantity: 120, uses: 30 },
		{ capability: 'sms', spent_rial: 42_000, quantity: 8, uses: 8 }
	],
	prices: PRICES,
	prices_source: 'default'
};

const FREE_WALLET: WalletStatus = { mode: 'free', balance_rial: 0, held_rial: 0, available_rial: 0, holds: [], totals: [], prices: PRICES, prices_source: 'default' };

const ANSWERS: Record<View, { inbox: unknown; fleet: unknown; requests: unknown; wallet: WalletStatus }> = {
	loaded: { inbox: INBOX, fleet: FLEET, requests: REQUESTS, wallet: WALLET },
	empty: {
		inbox: { items: [], failed: [] },
		fleet: { stale_after_secs: 900, zone: null, provision_blockers: [], hosts: [] },
		requests: { items: [], next: null },
		wallet: FREE_WALLET
	}
};

/** The routes the operator home reads, as request paths. */
export const READ_PATHS = ['/v1/inbox', '/v1/fleet/status', '/v1/entities/fleet_site_request', '/v1/reads/kernel.wallet', '/v1/reads/kernel.wallet_features'];

/** Mock the control room and the four routes behind the operator home. */
export async function mock(page: Page, view: View) {
	const a = ANSWERS[view];
	await page.route('**/v1/site/info', (route) => route.fulfill({ json: CONTROL_ROOM }));
	await page.route('**/v1/inbox', (route) => route.fulfill({ json: a.inbox }));
	await page.route('**/v1/fleet/status', (route) => route.fulfill({ json: a.fleet }));
	await page.route('**/v1/entities/fleet_site_request**', (route) => route.fulfill({ json: a.requests }));
	const money = walletReads(a.wallet);
	await page.route('**/v1/reads/kernel.wallet', (route) => route.fulfill({ json: money.wallet }));
	await page.route('**/v1/reads/kernel.wallet_features', (route) => route.fulfill({ json: money.features }));
}

/** Every `/v1` path the page asks from now on, without its query. */
export function asked(page: Page): string[] {
	const paths: string[] = [];
	page.on('request', (r) => {
		const path = new URL(r.url()).pathname;
		if (path.startsWith('/v1/')) paths.push(path);
	});
	return paths;
}

const LEAD = {
	id: 'L1',
	version: 1,
	updated_at: ago(3),
	data: { name: 'مریم رضایی', phone: '09120000000', message: 'برای سالن زیبایی‌ام در شیراز سایت می‌خواهم.', status: 'new', page: 'home' }
};

/** A visitor's message waiting on the control room: the leads module is on and holds one. */
export async function mockMessage(page: Page) {
	await page.route('**/v1/modules', (route) =>
		route.fulfill({ json: [{ id: 'leads', enabled: true, entities: [] }, { id: 'fleet', enabled: true, entities: [] }] })
	);
	await page.route('**/v1/entities/lead?**', (route) => route.fulfill({ json: { items: [LEAD], next: null } }));
	await page.route('**/v1/entities/lead/L1', (route) => route.fulfill({ json: LEAD }));
}
