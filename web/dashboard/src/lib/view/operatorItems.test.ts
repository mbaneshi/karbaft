import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NETWORK_ERROR, Problem } from '$lib/api';
import type { FleetStatus, HostRow, SiteRequest, SiteStatus } from '$lib/api/fleet';
import type { InboxItem, InboxView } from '$lib/api/inbox';
import { jalali } from '$lib/jalali';
import { problemMessage } from '$lib/messages';
import { FLEET, REQUESTS, ageText, stateTone } from '$lib/messages/fleet';
import { HOME } from '$lib/messages/home';
import { USAGE } from '$lib/messages/usage';
import type { WalletStatus } from '$lib/types';
import served from '../../../e2e/fixtures/views.json';
import { INBOX } from '../../routes/inbox/messages';
import { apiReads } from './apiReads';
import { hostsItem, inboxItem, requestsItem, walletItem, type Figure, type StatusRow } from './operatorItems';

/**
 * From each route's answer to its read's item (#804, step 1): the rows and
 * figures the operator home draws, made with the words of the message files.
 */
const NOW = new Date('2026-12-08T09:00:00Z');
const now = NOW.getTime();
const ago = (secs: number) => new Date(now - secs * 1000).toISOString();

beforeEach(() => {
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(NOW);
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
});

const latinDigit = (text: string) => [...text].some((ch) => ch >= '0' && ch <= '9');
const rowsOf = (item: Record<string, unknown>) => item.entries as StatusRow[];
const fieldsOf = (read: string) => [...served.reads.find((r) => r.name === read)!.fields].sort();

const inboxItemOf = (source: string, id: string, extra: Partial<InboxItem> = {}): InboxItem => ({
	source,
	id,
	summary: `خلاصهٔ ${id}`,
	created_at: '2026-12-08T05:30:00Z',
	expires_at: null,
	href: '/inbox',
	approve: null,
	reject: null,
	detail: {},
	...extra
});

const INBOX_VIEW: InboxView = {
	items: [
		inboxItemOf('proposal', 'p1', { created_at: '2026-12-06T10:00:00Z' }),
		inboxItemOf('changeset', 'c1', { created_at: '2026-12-07T08:30:00Z' }),
		inboxItemOf('crm_outreach_draft', 'd1', { detail: { provenance: 'untrusted', reason: 'پیگیری' } })
	],
	failed: []
};

const site = (name: string, ready = true): SiteStatus => ({ site: name, domain: `${name}.example.ir`, unit: 'active', version: '0.18.0', ready, newest_backup_at: null });

function host(id: string, over: Partial<HostRow> = {}, sites: SiteStatus[] = []): HostRow {
	const at = ago(120);
	return {
		host_id: id,
		received_at: at,
		ok: true,
		error: null,
		last_ok_at: at,
		report: { protocol: 'v1', agent_version: '0.1.0', host_id: id, generated_at: at, disk_free_bytes: 1, sites, offsite: null },
		...over
	};
}

const HEALTHY = host('mizban-1', {}, [site('lab'), site('noor', false), site('sina')]);
const FAILING = host('mizban-2', { ok: false, error: 'unreachable: connection refused', received_at: ago(300), last_ok_at: ago(3600) }, [site('rose', false)]);
const SILENT = host('mizban-3', { received_at: ago(7200), last_ok_at: ago(7200) }, [site('park')]);
const NOT_YET: HostRow = { host_id: 'mizban-4', received_at: null, ok: false, error: null, report: null, last_ok_at: null };

const FLEET_STATUS: FleetStatus = { stale_after_secs: 900, hosts: [HEALTHY, FAILING, SILENT, NOT_YET], zone: null };

const PHONE = '09121234567';
const CITY = 'شیراز-یگانه';
const request = (id: string, state: string, updated_at = '2026-12-08T05:30:00Z'): { id: string; data: SiteRequest; updated_at?: string } => ({
	id,
	updated_at,
	data: { site: `demo-${id}`, pack: 'professional', business_name: `کلینیک ${id}`, city: CITY, phone: PHONE, consent: true, host_id: 'mizban-1', state }
});

const STATES = ['provisioning', 'ready', 'requested', 'accepted', 'suspended', 'link_failed', 'suspending', 'resuming', 'failed'];
const REQUEST_LIST = { items: STATES.map((s) => request(s.replace('_', '-'), s)) };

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
	prices: { ai_hold_rial: 0, min_charge_rial: 0, ai_markup_percent: 0, ai_models: [], units: [] },
	prices_source: 'default'
};

describe('the items of the operator home', () => {
	it('each item holds exactly the fields its read declares', () => {
		const items: [string, Record<string, unknown>][] = [
			['inbox.waiting', inboxItem(INBOX_VIEW)],
			['fleet.status', hostsItem(FLEET_STATUS, now)],
			['fleet.requests', requestsItem(REQUEST_LIST, now)],
			['wallet.status', walletItem(WALLET)]
		];
		for (const [read, item] of items) expect(Object.keys(item).sort(), read).toEqual(fieldsOf(read));
		// and with nothing to show
		expect(Object.keys(inboxItem({ items: [], failed: [] })).sort()).toEqual(fieldsOf('inbox.waiting'));
		expect(Object.keys(hostsItem({ stale_after_secs: 900, hosts: [], zone: null }, now)).sort()).toEqual(fieldsOf('fleet.status'));
		expect(Object.keys(requestsItem({ items: [] }, now)).sort()).toEqual(fieldsOf('fleet.requests'));
	});

	it("the inbox rows are the route's, in its order", () => {
		const item = inboxItem(INBOX_VIEW);
		const rows = rowsOf(item);
		expect(rows.map((r) => r.key)).toEqual(['proposal:p1', 'changeset:c1', 'crm_outreach_draft:d1']);
		expect(rows.map((r) => r.title)).toEqual(INBOX_VIEW.items.map((i) => i.summary));
		expect(rows.map((r) => r.sub)).toEqual([INBOX.sources.proposal, INBOX.sources.changeset, INBOX.sources.crm_outreach_draft]);
		expect(rows.map((r) => r.when)).toEqual(INBOX_VIEW.items.map((i) => jalali(i.created_at)));
		expect(rows[0].state).toBeUndefined();
		expect(rows[2].state).toBe(INBOX.untrusted);
		expect(rows[2].tone).toBe('warning');
		expect(item.count).toBe(3);
		expect(item.note).toBeNull();

		// a source this screen does not know keeps its own name
		expect(rowsOf(inboxItem({ items: [inboxItemOf('shop_refund', 'x')], failed: [] }))[0].sub).toBe('shop_refund');
		// a source that did not answer: the list says it is not whole
		const partial = inboxItem({ items: [], failed: ['changeset'] });
		expect(partial).toEqual({ entries: [], count: 0, note: INBOX.partial });
		// nothing of an item's detail but the mark reaches a row
		expect(JSON.stringify(item)).not.toContain('پیگیری');
	});

	it('a host says how it is and when it last reported', () => {
		const rows = rowsOf(hostsItem(FLEET_STATUS, now));
		const hosts = rows.filter((r) => r.key.startsWith('host:'));
		expect(hosts.map((r) => r.title)).toEqual(['mizban-1', 'mizban-2', 'mizban-3', 'mizban-4']);
		expect(hosts.every((r) => r.ltr === true)).toBe(true);
		const [healthy, failing, silent, notYet] = hosts;

		expect([healthy.state, healthy.tone]).toEqual([HOME.hostOk, 'success']);
		expect(healthy.when).toBe(ageText(120));
		expect(healthy.sub).toBe(HOME.sitesDown(3, 1));

		expect([failing.state, failing.tone]).toEqual([FLEET.errorLabel('unreachable'), 'danger']);
		expect(failing.when).toBe(ageText(300));
		// what a failing or silent host last said of its sites is a memory: only how many
		expect(failing.sub).toBe(HOME.sites(1));

		expect([silent.state, silent.tone]).toEqual([FLEET.silent, 'warning']);
		expect(silent.when).toBe(ageText(7200));
		expect(silent.sub).toBe(HOME.sites(1));

		expect([notYet.state, notYet.tone]).toEqual([HOME.hostNoReport, 'neutral']);
		expect(notYet.when).toBeUndefined();
		expect(notYet.sub).toBeUndefined();

		// an error this screen has no words for is shown as it is, and a healthy host with every site ready counts only sites
		const odd = rowsOf(hostsItem({ ...FLEET_STATUS, hosts: [host('h', { ok: false, error: 'teapot' }), host('g', {}, [site('a')])] }, now));
		expect([odd[0].state, odd[0].tone]).toEqual(['teapot', 'danger']);
		expect(odd[1].sub).toBe(HOME.sites(1));
		// just inside the window is healthy, just outside is silent
		const edge = (secs: number) => rowsOf(hostsItem({ ...FLEET_STATUS, hosts: [host('h', { received_at: ago(secs), last_ok_at: ago(secs) })] }, now))[0].state;
		expect(edge(900)).toBe(HOME.hostOk);
		expect(edge(901)).toBe(FLEET.silent);
	});

	it('sites follow the hosts, the ones not ready first', () => {
		const item = hostsItem(FLEET_STATUS, now);
		const rows = rowsOf(item);
		expect(rows.map((r) => r.key)).toEqual([
			'host:mizban-1',
			'host:mizban-2',
			'host:mizban-3',
			'host:mizban-4',
			'site:mizban-1:noor',
			'site:mizban-2:rose',
			'site:mizban-3:park',
			'site:mizban-1:lab',
			'site:mizban-1:sina'
		]);
		expect(item.count).toBe(9);
		const sites = rows.filter((r) => r.key.startsWith('site:'));
		expect(sites.every((r) => r.ltr === true && r.subLtr === true)).toBe(true);
		const byKey = (k: string) => rows.find((r) => r.key === k)!;
		expect(byKey('site:mizban-1:noor')).toEqual({
			key: 'site:mizban-1:noor',
			title: 'noor.example.ir',
			ltr: true,
			sub: 'mizban-1',
			subLtr: true,
			state: FLEET.statusDown,
			tone: 'danger',
			when: ageText(120)
		});
		expect([byKey('site:mizban-1:lab').state, byKey('site:mizban-1:lab').tone]).toEqual([FLEET.statusUp, 'success']);
		// a site of a failing or a silent host: nobody knows how it is now
		for (const k of ['site:mizban-2:rose', 'site:mizban-3:park']) expect([byKey(k).state, byKey(k).tone], k).toEqual([HOME.siteUnknown, 'neutral']);
		expect(byKey('site:mizban-2:rose').when).toBe(ageText(300));
	});

	it('only requests in progress, a waiting one first', () => {
		const item = requestsItem(REQUEST_LIST, now);
		const rows = rowsOf(item);
		// the route's order, but for the one that waits for the operator's accept
		expect(rows.map((r) => r.key)).toEqual(['requested', 'provisioning', 'accepted', 'link-failed', 'suspending', 'resuming', 'failed']);
		expect(item.count).toBe(7);
		const states = STATES.filter((s) => s !== 'ready' && s !== 'suspended');
		for (const s of states) {
			const row = rows.find((r) => r.key === s.replace('_', '-'))!;
			expect([row.state, row.tone], s).toEqual([REQUESTS.states[s], stateTone(s)]);
		}
		expect(rows[0]).toEqual({
			key: 'requested',
			title: 'demo-requested',
			ltr: true,
			sub: 'کلینیک requested',
			state: REQUESTS.states.requested,
			tone: 'neutral',
			when: jalali('2026-12-08T05:30:00Z')
		});

		// a failure is news for seven days
		const day = 86_400;
		const old = requestsItem({ items: [request('two', 'failed', ago(2 * day)), request('eight', 'failed', ago(8 * day)), request('week', 'failed', ago(7 * day))] }, now);
		expect(rowsOf(old).map((r) => r.key)).toEqual(['two', 'week']);
		// two waiting ones keep the route's order between them
		const two = requestsItem({ items: [request('a', 'accepted'), request('b', 'requested'), request('c', 'requested')] }, now);
		expect(rowsOf(two).map((r) => r.key)).toEqual(['b', 'c', 'a']);
		// a state this screen has no words for is still in progress, under its own name
		const later = rowsOf(requestsItem({ items: [request('x', 'relinking')] }, now))[0];
		expect([later.state, later.tone]).toEqual(['relinking', stateTone('relinking')]);
	});

	it('a request row holds no phone and no city', () => {
		const text = JSON.stringify(requestsItem(REQUEST_LIST, now));
		expect(text).toContain('demo-requested');
		expect(text).not.toContain(PHONE);
		expect(text).not.toContain(CITY);
		for (const row of rowsOf(requestsItem(REQUEST_LIST, now))) {
			expect(Object.keys(row).sort()).toEqual(['key', 'ltr', 'state', 'sub', 'title', 'tone', 'when']);
		}
	});

	it("the wallet's three figures", () => {
		const item = walletItem(WALLET);
		const figures = item.figures as Figure[];
		expect(figures).toEqual([
			{ key: 'available', label: USAGE.available, value: 1_850_000, format: 'rial' },
			{ key: 'held', label: USAGE.held, value: 150_000, format: 'rial' },
			{ key: 'spent', label: HOME.spent, value: 642_000, format: 'rial', hint: HOME.uses(38) }
		]);
		expect(item.note).toBeNull();
		const free = walletItem({ ...WALLET, mode: 'free', balance_rial: 0, held_rial: 0, available_rial: 0, totals: [] });
		expect(free.note).toBe(USAGE.freeMode);
		expect((free.figures as Figure[]).map((f) => f.value)).toEqual([0, 0, 0]);
		expect((free.figures as Figure[])[2].hint).toBe(HOME.uses(0));
	});

	it('times are Jalali in Persian digits', () => {
		const when = rowsOf(inboxItem({ items: [inboxItemOf('proposal', 'p', { created_at: '2026-12-08T05:30:00Z' })], failed: [] }))[0].when!;
		expect(when).toContain('۱۴۰۵');
		expect(latinDigit(when)).toBe(false);
		const changed = rowsOf(requestsItem({ items: [request('a', 'requested', '2026-12-08T05:30:00Z')] }, now))[0].when!;
		expect(changed).toContain('۱۴۰۵');
		expect(latinDigit(changed)).toBe(false);
		// ages and counts are in Persian digits too
		for (const row of rowsOf(hostsItem(FLEET_STATUS, now))) {
			expect(latinDigit(`${row.when ?? ''}${row.key.startsWith('host:') ? (row.sub ?? '') : ''}`), row.key).toBe(false);
		}
		expect(latinDigit(HOME.uses(38))).toBe(false);
	});
});

describe('apiReads and the operator home', () => {
	const ANSWERS: Record<string, unknown> = {
		'/v1/inbox': INBOX_VIEW,
		'/v1/fleet/status': FLEET_STATUS,
		'/v1/entities/fleet_site_request?sort=updated_at&desc=true&limit=100': { ...REQUEST_LIST, next: null },
		'/v1/reads/kernel.wallet': {
			wallet: { mode: WALLET.mode, balance_rial: WALLET.balance_rial, held_rial: WALLET.held_rial, available_rial: WALLET.available_rial },
			holds: WALLET.holds,
			totals: WALLET.totals,
			ai_models: [],
			units: []
		},
		'/v1/reads/kernel.wallet_features': { features: [] }
	};
	const READS = ['inbox.waiting', 'fleet.status', 'fleet.requests', 'wallet.status'];

	function stub(answer: (url: string) => Response | Promise<Response>): string[] {
		const urls: string[] = [];
		vi.stubGlobal(
			'fetch',
			vi.fn(async (url: string) => {
				urls.push(url);
				return answer(url);
			})
		);
		return urls;
	}
	const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

	it('apiReads answers the four reads from their routes', async () => {
		const urls = stub((url) => {
			if (!Object.hasOwn(ANSWERS, url)) throw new Error(url);
			return json(ANSWERS[url]);
		});
		const reads = apiReads();
		const items = [];
		for (const from of READS) items.push(await reads.item({ from }));
		expect([...urls].sort()).toEqual(Object.keys(ANSWERS).sort());
		expect(items[0]).toEqual(inboxItem(INBOX_VIEW, REQUEST_LIST.items));
		expect(items[1]).toEqual(hostsItem(FLEET_STATUS, now));
		expect(items[2]).toEqual(requestsItem(REQUEST_LIST, now));
		expect(items[3]).toEqual(walletItem(WALLET));
	});

	it("a refusal is the route's Persian message", async () => {
		const forbidden = { status: 403, title: 'forbidden', detail: 'you do not have permission', code: 'auth.forbidden' };
		stub(() => json(forbidden, 403));
		const said = problemMessage(new Problem(forbidden));
		expect(latinDigit(said)).toBe(false);
		expect(said).not.toBe(forbidden.detail);
		const reads = apiReads();
		for (const from of READS) await expect(Promise.resolve(reads.item({ from })), from).rejects.toThrow(said);

		stub(() => {
			throw new TypeError('offline');
		});
		for (const from of READS) await expect(Promise.resolve(apiReads().item({ from })), from).rejects.toThrow(NETWORK_ERROR);
	});

	it('a read nobody declared is refused', async () => {
		const urls = stub(() => json({}));
		const reads = apiReads();
		for (const from of ['fleet.customers', 'wallet.ledger', 'constructor', '__proto__', 'toString']) {
			await expect(Promise.resolve(reads.item({ from })), from).rejects.toThrow(`no read ${from}`);
		}
		// Only the list of declared reads is asked for, never a read.
		expect(urls).toEqual(['/v1/views']);
	});
});
