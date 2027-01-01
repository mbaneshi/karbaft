/**
 * The read provider of a real screen: each declared read is the route that
 * already serves it, called as the signed-in person (UI primitives stage
 * 6b-1). No new door to data: the routes keep their own permission checks.
 */
import { Problem } from '$lib/api';
import { me } from '$lib/api/auth';
import { overview } from '$lib/api/bazdid';
import { browse, catalogue, PERM_REVEAL, type Table } from '$lib/api/daftar';
import { getEntity } from '$lib/api/entities';
import { fleetStatus, listSiteRequests } from '$lib/api/fleet';
import { inbox } from '$lib/api/inbox';
import { modules } from '$lib/api/modules';
import { sourceItems, type ViewBind } from '$lib/api/views';
import { wallet } from '$lib/api/wallet';
import { allowed } from '$lib/menu';
import type { EntityInfo } from '$lib/types';
import {
	commandRunner,
	describeRecord,
	historyLoader,
	linkTo,
	revealer,
	rowLoader,
	tableLoader,
	valueLoader
} from '../../routes/daftar/describe';
import { hostsItem, inboxItem, requestsItem, walletItem } from './operatorItems';
import { moduleReads } from './moduleReads';
import { refusalOf } from './screenState.svelte';
import { bazdidItem, type Item, type ReadProvider, type RecordsSource } from './reads';
import { RECORD_READS, recordsOf } from './recordReads';

/** What a screen that acts on rows is told of an answer (#852). */
export interface Seen {
	/** The requests that wait for the operator's accept. */
	onRequested?: (requests: { id: string; site: string }[]) => void;
}

/**
 * The operator home's reads (#804): each is the route that already serves
 * its own screen, asked once, and its answer made into the read's item. The
 * clock is read once per answer.
 */
type Requests = () => ReturnType<typeof listSiteRequests>;

const HOME_READS: Record<string, (seen: Seen, siteRequests: Requests) => Promise<Item>> = {
	'inbox.waiting': async (_seen, siteRequests) => {
		let unread = false;
		const [view, requests] = await Promise.all([
			inbox(),
			siteRequests().then(
				(l) => l.items,
				// A person or a site without the fleet simply has none.
				(e: unknown) => {
					unread = !(e instanceof Problem && (e.status === 403 || e.status === 404));
					return [];
				}
			)
		]);
		return inboxItem(view, requests, unread);
	},
	'fleet.status': () => fleetStatus().then((s) => hostsItem(s, Date.now())),
	'fleet.requests': (seen, siteRequests) =>
		siteRequests().then((l) => {
			seen.onRequested?.(l.items.filter((r) => r.data.state === 'requested').map((r) => ({ id: r.id, site: r.data.site })));
			return requestsItem(l, Date.now());
		}),
	'wallet.status': () => wallet().then(walletItem)
};

/** A route's refusal in its own Persian words; anything else is the connection. */

const day = (d: Date) => d.toISOString().slice(0, 10);

/** `days` days ending today, unless the screen gives its range. */
function range(days: unknown, context?: { range?: { from: string; to: string } }) {
	if (context?.range) return context.range;
	const n = typeof days === 'number' && days >= 1 && days <= 366 ? Math.floor(days) : 14;
	const to = new Date();
	const from = new Date(to.getTime() - (n - 1) * 86_400_000);
	return { from: day(from), to: day(to) };
}

async function tableOf(name: string): Promise<{ t: Table; info?: EntityInfo }> {
	const c = await catalogue();
	const t = c.tables.find((x) => x.name === name);
	if (!t) {
		// The list holds only what this person may read; the table's own address says why.
		await browse(name, { limit: 1 }).catch((e: unknown) => {
			throw refusalOf(e);
		});
		throw new Error(`no table ${name}`);
	}
	if (!t.entity_type) return { t };
	const mods = await modules();
	const info = mods.filter((m) => m.enabled).flatMap((m) => m.entities).find((e) => e.type === t.entity_type);
	return { t, info };
}

export function apiReads(context?: { range?: { from: string; to: string }; chosen?: Record<string, string> } & Seen): ReadProvider {
	// Two blocks draw the site requests; one drawing asks for them once.
	let listed: ReturnType<typeof listSiteRequests> | undefined;
	const siteRequests: Requests = () => (listed ??= listSiteRequests());
	const ofModule = moduleReads(context?.chosen);
	return {
		item(bind: ViewBind): Promise<Item> {
			if (Object.hasOwn(HOME_READS, bind.from)) {
				return HOME_READS[bind.from](context ?? {}, siteRequests).catch((e: unknown) => {
					throw refusalOf(e);
				});
			}
			if (bind.from !== 'bazdid.overview') return ofModule.item(bind);
			const w = bind.where ?? {};
			return overview({ ...range(w.days, context), compare: w.compare === true }).then(bazdidItem);
		},
		async records(bind: ViewBind): Promise<RecordsSource> {
			if (RECORD_READS.includes(bind.from)) return recordsOf(bind);
			if (!bind.from.startsWith('daftar.')) return ofModule.records(bind);
			const w = bind.where ?? {};
			const name = String(w.table ?? '');
			if (bind.from === 'daftar.browse') {
				const [{ t, info }, u] = await Promise.all([tableOf(name), me()]);
				const canEdit = !!t.editable && !!t.entity_type && !!info;
				const fixed = typeof w.q === 'string' ? w.q : '';
				const load = tableLoader(t.name);
				return {
					entity: describeRecord(info, t),
					searches: 'all',
					load: fixed ? (q, search) => load(q, search || fixed) : load,
					loadRow: rowLoader(t.name),
					loadHistory: historyLoader(t.name),
					reveal: allowed(u.perms, PERM_REVEAL) ? revealer(t.name) : undefined,
					link: linkTo,
					loadValue: canEdit ? valueLoader(t.entity_type!) : undefined,
					run: canEdit ? commandRunner : undefined
				};
			}
			if (bind.from === 'daftar.row') {
				const { t, info } = await tableOf(name);
				const entity = describeRecord(info, t);
				const key = typeof w.key === 'string' ? w.key : undefined;
				const source: RecordsSource = { entity, load: tableLoader(t.name), run: commandRunner };
				if (key && t.entity_type) {
					const e = await getEntity(t.entity_type, key);
					const title = info ? e.data[info.title_field] : undefined;
					source.row = { id: e.id, version: e.version, value: e.data, title: title === undefined ? undefined : String(title) };
				}
				return source;
			}
			throw new Error(`no read ${bind.from}`);
		},
		items(bind: ViewBind): Promise<Item[]> {
			return sourceItems(bind.from, bind.where, bind.limit);
		}
	};
}
