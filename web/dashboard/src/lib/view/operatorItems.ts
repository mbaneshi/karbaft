/**
 * What the operator home's blocks draw (#804, step 1). The dashboard makes
 * every row from a route's answer, with the words of the message files; a
 * component only draws it, as text. One function per read turns the route's
 * answer into that read's item, with exactly the fields the read declares
 * (`crates/server/src/views.rs`). A row holds only what its block shows:
 * nothing else of the answer leaves these functions.
 */
import { base } from '$app/paths';
import type { FleetStatus, HostRow, SiteRequest } from '$lib/api/fleet';
import type { InboxView } from '$lib/api/inbox';
import { jalali } from '$lib/jalali';
import { FLEET, REQUESTS, ageText, errorKind, stateTone } from '$lib/messages/fleet';
import { HOME } from '$lib/messages/home';
import { USAGE } from '$lib/messages/usage';
import type { WalletStatus } from '$lib/types';
import { flags, sourceLabel } from '../../routes/inbox/logic';
import { INBOX } from '../../routes/inbox/messages';
import type { Item } from './reads';

export type Tone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

/** One row of a status list: made by the dashboard, drawn as text. */
export interface StatusRow {
	/** Unique in its list; names the record behind the row. */
	key: string;
	title: string;
	/** The title is a host name, a domain or a site name: drawn left to right. */
	ltr?: boolean;
	/** The second line. */
	sub?: string;
	/** The second line is a host name or a domain: drawn left to right. */
	subLtr?: boolean;
	/** The state in words; its tone is never the only sign. */
	state?: string;
	tone?: Tone;
	/** A date or an age, already in words. */
	when?: string;
	/** The screen that acts on this row; the title links to it. */
	href?: string;
}

/** One headline figure of the money block; a balance has no previous period. */
export interface Figure {
	key: string;
	label: string;
	value: number;
	format?: 'number' | 'rial' | 'compact';
	hint?: string;
}

/** Leaves out what a row does not have, so a row holds only its own keys. */
function row(r: StatusRow): StatusRow {
	return Object.fromEntries(Object.entries(r).filter(([, v]) => v !== undefined && v !== '')) as unknown as StatusRow;
}

/**
 * `inbox.waiting`: `{ entries, count, note }`. The rows are the route's, in
 * its order: the summary, the source's name, when it was filed, and the mark
 * the inbox card puts on content from outside. `note` says so when a source
 * did not answer, so the list never reads as whole when it is not.
 */
export function inboxItem(v: InboxView, requests: { id: string; data: SiteRequest; updated_at?: string }[] = [], unread = false): Item {
	// Site requests that wait for the yes are a decision too; they come first.
	const sites = requests
		.filter((r) => r.data.state === 'requested')
		.map((r) =>
			row({
				key: `request:${r.id}`,
				title: r.data.business_name,
				sub: HOME.siteRequest,
				when: jalali(r.updated_at),
				href: `${base}/fleet/requests?request=${encodeURIComponent(r.id)}`
			})
		);
	const filed = v.items.map((it) => {
		const outside = flags(it).includes('untrusted');
		return row({
			key: `${it.source}:${it.id}`,
			title: it.summary,
			sub: sourceLabel(it.source),
			state: outside ? INBOX.untrusted : undefined,
			tone: outside ? 'warning' : undefined,
			when: jalali(it.created_at)
		});
	});
	const entries = [...sites, ...filed];
	return { entries, count: entries.length, note: v.failed.length || unread ? INBOX.partial : null };
}

/** How a host is, as the fleet screen tells it; `current`: its last report still says how its sites are. */
function hostState(h: HostRow, staleAfterSecs: number, now: number): { state: string; tone: Tone; current: boolean } {
	if (!h.received_at) return { state: HOME.hostNoReport, tone: 'neutral', current: false };
	if (!h.ok) {
		const kind = errorKind(h.error ?? '');
		return { state: FLEET.errorLabel(kind) ?? (kind || '?'), tone: 'danger', current: false };
	}
	// Silent: no healthy report within the window (or never one), the fleet screen's rule.
	const silent = !h.last_ok_at || (now - new Date(h.last_ok_at).getTime()) / 1000 > staleAfterSecs;
	if (silent) return { state: FLEET.silent, tone: 'warning', current: false };
	return { state: HOME.hostOk, tone: 'success', current: true };
}

/**
 * `fleet.status`: `{ entries, count }`. Every host as a row (how it is, its
 * last report as an age, how many sites it reported), then every site, the
 * ones that are not ready first. What a failing or silent host last said of
 * its sites is a memory: those sites read as unknown. `now` is in
 * milliseconds, read once per load.
 */
export function hostsItem(s: FleetStatus, now: number): Item {
	const hosts: StatusRow[] = [];
	const sites: { rank: number; row: StatusRow }[] = [];
	for (const h of s.hosts) {
		const { state, tone, current } = hostState(h, s.stale_after_secs, now);
		const when = h.received_at ? ageText((now - new Date(h.received_at).getTime()) / 1000) : undefined;
		const reported = h.report?.sites ?? [];
		const down = current ? reported.filter((x) => !x.ready).length : 0;
		const sub = h.report ? (down > 0 ? HOME.sitesDown(reported.length, down) : HOME.sites(reported.length)) : undefined;
		hosts.push(row({ key: `host:${h.host_id}`, title: h.host_id, ltr: true, sub, state, tone, when }));
		for (const x of reported) {
			const [words, mood, rank]: [string, Tone, number] = !current
				? [HOME.siteUnknown, 'neutral', 1]
				: x.ready
					? [FLEET.statusUp, 'success', 2]
					: [FLEET.statusDown, 'danger', 0];
			sites.push({
				rank,
				row: row({ key: `site:${h.host_id}:${x.site}`, title: x.domain, ltr: true, sub: h.host_id, subLtr: true, state: words, tone: mood, when })
			});
		}
	}
	// A stable sort: within a rank the hosts' and the reports' own order stays.
	const entries = [...hosts, ...sites.sort((a, b) => a.rank - b.rank).map((x) => x.row)];
	return { entries, count: entries.length };
}

/** A request in one of these states is settled: it is on the requests screen, not here. */
const SETTLED = ['ready', 'suspended'];
/** How long a failed request stays news, in milliseconds. */
const FAILED_FOR = 7 * 86_400_000;

/**
 * `fleet.requests`: `{ entries, count }`. The requests in progress: every
 * state but the settled ones, and a failed one for seven days after its last
 * change. One that waits for the operator's accept comes first; the rest
 * keep the route's order. A row holds the site's name, the business's name,
 * the state and the date, and nothing else of the record: the phone and the
 * city stay here.
 */
export function requestsItem(list: { items: { id: string; data: SiteRequest; updated_at?: string }[] }, now: number): Item {
	const live = list.items.filter((r) => {
		const state = r.data.state;
		if (SETTLED.includes(state)) return false;
		if (state !== 'failed') return true;
		const at = new Date(r.updated_at ?? '').getTime();
		// A failure whose date cannot be read is shown: it cannot be called old.
		return Number.isNaN(at) || now - at <= FAILED_FOR;
	});
	const waiting = live.filter((r) => r.data.state === 'requested');
	const rest = live.filter((r) => r.data.state !== 'requested');
	const entries = [...waiting, ...rest].map((r) => {
		const state = r.data.state;
		return row({
			key: r.id,
			title: r.data.site,
			ltr: true,
			sub: r.data.business_name,
			state: Object.hasOwn(REQUESTS.states, state) ? REQUESTS.states[state] : state,
			tone: stateTone(state),
			when: jalali(r.updated_at)
		});
	});
	return { entries, count: entries.length };
}

/**
 * `wallet.status`: `{ figures, note }`. This site's wallet as three figures:
 * what can be spent, what is held, and what has been spent so far with how
 * many uses. `note` is the usage screen's own line while the wallet is not
 * active.
 */
export function walletItem(w: WalletStatus): Item {
	const spent = w.totals.reduce((sum, t) => sum + t.spent_rial, 0);
	const uses = w.totals.reduce((sum, t) => sum + t.uses, 0);
	const figures: Figure[] = [
		{ key: 'available', label: USAGE.available, value: w.available_rial, format: 'rial' },
		{ key: 'held', label: USAGE.held, value: w.held_rial, format: 'rial' },
		{ key: 'spent', label: HOME.spent, value: spent, format: 'rial', hint: HOME.uses(uses) }
	];
	return { figures, note: w.mode === 'free' ? USAGE.freeMode : null };
}
