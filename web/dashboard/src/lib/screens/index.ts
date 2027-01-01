/**
 * Screen documents (UI primitives stage 6b-2): the content of a dashboard
 * screen as a view tree (ADR 0047) with declared arguments, shipped with
 * the dashboard as `<screen>.json`. The route keeps the screen's frame (its
 * header, what it loads, its whole-screen waiting, failed and empty states)
 * and hands the tree what it loaded; `ViewTree` draws the content.
 *
 * A document is one for every language: where it holds words it names text
 * keys of its modules' words (`worded`). A server test
 * (`crates/server/tests/screens.rs`) checks every file with the kernel's
 * `check_view`, as written and with its arguments' examples filled in.
 *
 * A screen that also has a route's own drawing draws from its document
 * only when its switch is on (`switch.ts`). To try every document in
 * one browser, run
 * `localStorage.setItem('karb.screens.tree', '1'); location.reload()` in
 * the console, and `localStorage.removeItem('karb.screens.tree')` to go back.
 * A screen with one drawing, its document, has no switch: the operator home
 * (#804) is drawn from `operator-home.json` and by nothing else, and each of
 * its blocks reads for itself through `apiReads`.
 */
import type { ViewNode } from '$lib/api/views';
import { LOCALE } from '$lib/i18n';
import { INBOX as EN_INBOX } from '$lib/messages/en/inbox';
import { USAGE as EN_USAGE } from '$lib/messages/en/usage';
import { USAGE } from '$lib/messages/usage';
import { INBOX } from '../../routes/inbox/messages';
import { BAZDID } from '$lib/messages/bazdid';
import { FLEET, REQUESTS } from '$lib/messages/fleet';
import { HOME } from '$lib/messages/home';
import bazdidLive from './bazdid-live.json';
import bazdidSources from './bazdid-sources.json';
import bazdidPages from './bazdid-pages.json';
import bazdidPaths from './bazdid-paths.json';
import bazdidPlaces from './bazdid-places.json';
import bazdidClicks from './bazdid-clicks.json';
import bazdidDevices from './bazdid-devices.json';
import bazdidOverview from './bazdid-overview.json';
import daftarTable from './daftar-table.json';
import operatorHome from './operator-home.json';
import salesNumbers from './sales-numbers.json';
import appointmentsAll from './appointments-all.json';
import appointmentsPast from './appointments-past.json';
import chargesExpenses from './charges-expenses.json';
import chargesLeases from './charges-leases.json';
import chargesOverview from './charges-overview.json';
import appointmentsClosed from './appointments-closed.json';
import shopCategories from './shop-categories.json';
import shopDelivery from './shop-delivery.json';
import shopRequests from './shop-requests.json';
import shopRequest from './shop-request.json';
import shopCategory from './shop-category.json';
import shopProduct from './shop-product.json';
import shopDeliveryMethod from './shop-delivery-method.json';
import shopSettings from './shop-settings.json';
import guide from './guide.json';
import outbox from './outbox.json';
import { GUIDE } from '$lib/messages/guide';
import { OUTBOX } from '$lib/messages/outbox';
import translations from './translations.json';
import daftar from './daftar.json';
import daftarQuery from './daftar-query.json';
import { TRANSLATIONS } from '$lib/messages/translations';
import crmImport from './crm-import.json';
import chargesSetup from './charges-setup.json';
import { CHARGES } from '../../routes/charges/messages';
import { CRM } from '../../routes/crm/messages';
import crmPipeline from './crm-pipeline.json';
import appointmentsDay from './appointments-day.json';
import contentWeek from './content-week.json';
import { WEEK } from '../../routes/content/messages';
import crmQueue from './crm-queue.json';
import modulesList from './modules-list.json';
import shopOrders from './shop-orders.json';
import shopProducts from './shop-products.json';
import files from './files.json';
import { MODULES } from '$lib/messages/modules';
import { guideFor } from '$lib/messages/guides';
import mcpKeys from './mcp-keys.json';
import walletScreen from './wallet.json';
import { WALLET } from '$lib/wallet';
import { MCP } from '../../routes/mcp/messages';
import { APPT, CLOSED } from '../../routes/appointments/messages';
import { FILES } from '$lib/messages/files';
import { ORDERS, SHOP } from '../../routes/shop/messages';
import { SALES } from '../../routes/sales/messages';
import { DAYS, WEEKS } from '../../routes/sales/numbers/span';

import languagesScreen from './languages.json';
import { LANGUAGES } from '$lib/messages/languages';
import usageScreen from './usage.json';
import endUsersScreen from './end-users.json';
import { END_USERS } from '$lib/messages/end-users';
import salesScreen from './sales.json';
import colleaguesScreen from './colleagues.json';
import { COLLEAGUES } from '$lib/messages/colleagues';
import bookingSettingsScreen from './appointments-settings.json';
import { SWITCHES } from '../../routes/appointments/messages';
import crmNoticeScreen from './crm-notice.json';
import fleetSitesScreen from './fleet-sites.json';
import fleetRequestsScreen from './fleet-requests.json';
import plansScreen from './plans.json';
import { PLANS } from '$lib/messages/plans';
import studioScreen from './studio-list.json';
import { STUDIO } from '../../routes/studio/messages';
export type ScreenName = 'bazdid-clicks' | 'bazdid-devices' | 'bazdid-pages' | 'bazdid-paths' | 'bazdid-places' | 'bazdid-live' | 'bazdid-overview' | 'bazdid-sources' | 'daftar-table' | 'operator-home' | 'sales-numbers' | 'shop-categories' | 'shop-delivery' | 'shop-requests' | 'shop-request' | 'shop-category' | 'shop-delivery-method' | 'shop-product' | 'shop-settings' | 'guide' | 'outbox' | 'translations' | 'daftar' | 'daftar-query' | 'crm-import' | 'charges-setup' | 'crm-pipeline' | 'appointments-day' | 'content-week' | 'crm-queue' | 'modules-list' | 'shop-orders' | 'appointments-all' | 'appointments-past' | 'charges-overview' | 'charges-expenses' | 'charges-leases' | 'appointments-closed' | 'mcp-keys' | 'languages' | 'usage' | 'end-users' | 'sales' | 'colleagues' | 'appointments-settings' | 'shop-products' | 'files' | 'wallet' | 'crm-notice' | 'fleet-sites' | 'fleet-requests' | 'plans' | 'studio-list';

export { localTree, TREE_KEY, TREE_SCREENS, useTree } from './switch';

/** The screens that also have a route's own drawing, and so a switch. */
export type SwitchedScreen = Exclude<ScreenName, 'bazdid-clicks' | 'bazdid-devices' | 'bazdid-pages' | 'bazdid-paths' | 'bazdid-places' | 'operator-home' | 'sales-numbers' | 'bazdid-live' | 'bazdid-overview' | 'bazdid-sources'>;

/** One hole the route fills: a filter of the node's bind, or one of its props. */
export interface ScreenArgument {
	/** The id of the node the argument belongs to. */
	node: string;
	/** A filter of that node's `bind`. */
	where?: string;
	/** A prop of that node; never one that shows a fact. */
	prop?: string;
	/** A value the server test fills in to check the filled document. */
	example: unknown;
}

/** The page's own title and line under it (a trial: read only behind the switch). */
export interface ScreenHeader {
	title: string;
	description?: string;
}

/** The words of the two ways a screen can have nothing: a list's own two. */
export interface EmptyWords {
	emptyTitle?: string;
	emptyText?: string;
}

/**
 * The words for a screen whose one main read has nothing (a trial). The read
 * says which: nothing has ever come in, or nothing for what was asked.
 */
export interface ScreenStates {
	nothingYet?: EmptyWords;
	nothingHere?: EmptyWords;
}

/** What a screen's main read says about itself. */
export type ReadState = 'data' | 'nothing-yet' | 'nothing-here';

export interface ScreenDocument {
	/** The document's form. A screen with `shape` also draws its header, waiting and failed. */
	shape?: 1;
	/** The screen asks its read again while it is looked at. */
	follow?: boolean;
	header?: ScreenHeader;
	states?: ScreenStates;
	screen: ScreenName;
	arguments: Record<string, ScreenArgument>;
	root: ViewNode;
}

/** How a document names a word of its module's words. Declared first: `SCREENS` words a document as it loads. */
export const TEXT = 'text:';

/** A JSON file as a document; its shape is checked by the server test, not here. */
const document = (file: unknown) => file as ScreenDocument;

/** Each screen's document, worded in the language of this page load. */
export const SCREENS: Record<ScreenName, ScreenDocument> = {
	'bazdid-overview': document(worded(bazdidOverview, BAZDID)),
	'bazdid-live': document(worded(bazdidLive, BAZDID)),
	'bazdid-sources': document(worded(bazdidSources, BAZDID)),
	'bazdid-pages': document(worded(bazdidPages, BAZDID)),
	'bazdid-paths': document(worded(bazdidPaths, BAZDID)),
	'bazdid-places': document(worded(bazdidPlaces, BAZDID)),
	'bazdid-clicks': document(worded(bazdidClicks, BAZDID)),
	'bazdid-devices': document(worded(bazdidDevices, BAZDID)),
	'daftar-table': document(daftarTable),
	'sales-numbers': document(
		worded(salesNumbers, { SALES, contacts: SALES.tileContacts(DAYS), replyRate: SALES.tileReplyRate(DAYS), daily: SALES.dailyTitle(DAYS), weekly: SALES.weeklyTitle(WEEKS) })
	),
	'shop-categories': document(worded(shopCategories, { SHOP, why: guideFor('/shop/categories')?.why, edit: SHOP.editCategory('{name}') })),
	'shop-delivery': document(worded(shopDelivery, { ORDERS, SHOP, why: guideFor('/shop/delivery')?.why, edit: ORDERS.editMethod('{name}') })),
	'shop-requests': document(worded(shopRequests, { SHOP, why: guideFor('/shop/requests')?.why, open: SHOP.openRequest('{name}') })),
	'shop-request': document(worded(shopRequest, { SHOP, back: SHOP.back(SHOP.requests) })),
	'appointments-all': document(worded(appointmentsAll, { APPT })),
	'appointments-past': document(worded(appointmentsPast, { APPT })),
	'charges-overview': document(worded(chargesOverview, { CHARGES })),
	'charges-expenses': document(worded(chargesExpenses, { CHARGES })),
	'charges-leases': document(worded(chargesLeases, { CHARGES })),
	'appointments-closed': document(worded(appointmentsClosed, { APPT, CLOSED })),
	'mcp-keys': document(worded(mcpKeys, { MCP })),
	wallet: document(worded(walletScreen, { WALLET, GUIDE })),
	'studio-list': document(worded(studioScreen, { STUDIO })),
	plans: document(worded(plansScreen, { PLANS })),
	'fleet-requests': document(worded(fleetRequestsScreen, { REQUESTS })),
	'fleet-sites': document(worded(fleetSitesScreen, { FLEET })),
	'crm-notice': document(worded(crmNoticeScreen, { CRM })),
	'appointments-settings': document(worded(bookingSettingsScreen, { SWITCHES })),
	colleagues: document(worded(colleaguesScreen, { COLLEAGUES })),
	sales: document(worded(salesScreen, { SALES })),
	'end-users': document(worded(endUsersScreen, { END_USERS })),
	usage: document(worded(usageScreen, { USAGE })),
	languages: document(worded(languagesScreen, { LANGUAGES })),
	'guide': document(worded(guide, { GUIDE })),
	'outbox': document(worded(outbox, { OUTBOX })),
	translations: document(worded(translations, { T: TRANSLATIONS })),
	daftar: document(daftar),
	'daftar-query': document(daftarQuery),
	'crm-import': document(worded(crmImport, { CRM })),
	'charges-setup': document(worded(chargesSetup, { CHARGES })),
	'shop-category': document(worded(shopCategory, { SHOP, back: SHOP.back(SHOP.categories) })),
	'shop-delivery-method': document(worded(shopDeliveryMethod, { SHOP, ORDERS, back: SHOP.back(ORDERS.delivery) })),
	'shop-settings': document(worded(shopSettings, { SHOP, ORDERS, back: SHOP.back(ORDERS.orders) })),
	'shop-product': document(worded(shopProduct, { SHOP, back: SHOP.back(SHOP.products) })),
	'crm-pipeline': document(crmPipeline),
	'appointments-day': document(appointmentsDay),
	'content-week': document(worded(contentWeek, { WEEK })),
	'crm-queue': document(worded(crmQueue, { CRM })),
	'modules-list': document(worded(modulesList, { MODULES })),
	'shop-orders': document(worded(shopOrders, { ORDERS, why: guideFor('/shop/orders')?.why })),
	files: document(worded(files, { FILES })),
	'shop-products': document(worded(shopProducts, { SHOP, why: guideFor('/shop')?.why })),
	// In Portuguese the inbox's and the usage page's words stay English here, as this screen
	// showed them before its document was one for every language: texts wait for the founder.
	'operator-home': document(
		worded(operatorHome, { home: HOME, fleet: FLEET, requests: REQUESTS, inbox: LOCALE === 'pt' ? EN_INBOX : INBOX, usage: LOCALE === 'pt' ? EN_USAGE : USAGE })
	)
};

/**
 * The document with every `text:a.b` replaced by that word of the module's
 * words, so one document serves every language. A key with no word stays as
 * it is, and `check.ts` names it.
 */
export function worded<T>(value: T, words: object): T {
	if (typeof value === 'string' && value.startsWith(TEXT)) {
		let at: unknown = words;
		for (const k of value.slice(TEXT.length).split('.')) at = (at as Record<string, unknown> | undefined)?.[k];
		return (typeof at === 'string' ? at : value) as T;
	}
	if (Array.isArray(value)) return value.map((v) => worded(v, words)) as T;
	if (typeof value !== 'object' || value === null) return value;
	return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, worded(v, words)])) as T;
}

/**
 * The one question the browser asks: does this document draw? The long check
 * (`check.ts`) runs in the tests, over every document and language, so a wrong
 * document never ships; here only a newer shape or a key without a word is
 * caught, and the screen then says so instead of drawing.
 */
export function draws(doc: ScreenDocument): boolean {
	return doc.shape === 1 && !JSON.stringify(doc).includes(`"${TEXT}`);
}

function find(node: ViewNode, id: string): ViewNode | undefined {
	if (node.id === id) return node;
	for (const c of node.children ?? []) {
		const hit = find(c, id);
		if (hit) return hit;
	}
	return undefined;
}

/**
 * The document's tree with the given arguments set, as a copy: the document
 * is never changed. `undefined` leaves an argument unset; a name the
 * document does not declare throws, so a route can set nothing else.
 */
export function fill(doc: ScreenDocument, values: Record<string, unknown> = {}): ViewNode {
	const root = structuredClone(doc.root);
	for (const [name, value] of Object.entries(values)) {
		if (!Object.hasOwn(doc.arguments, name)) throw new Error(`screen ${doc.screen}: no argument ${name}`);
		if (value === undefined) continue;
		const arg = doc.arguments[name];
		const node = find(root, arg.node);
		if (!node) throw new Error(`screen ${doc.screen}: argument ${name} names no node`);
		if (arg.where !== undefined) {
			if (!node.bind) throw new Error(`screen ${doc.screen}: argument ${name} filters a node that reads nothing`);
			node.bind = {
				...node.bind,
				where: { ...node.bind.where, [arg.where]: value }
			};
		} else if (arg.prop !== undefined) {
			node.props = { ...node.props, [arg.prop]: value };
		}
	}
	return root;
}
