/**
 * What a whole piece's server calls answer in the gallery, and in the test
 * that holds the gallery's drawing against the view's: one set of answers, so
 * a preview asks nothing and writes nothing.
 */
import { Problem } from '$lib/api/core';
import type { OutboxFailure } from '$lib/api/outbox';

const failure: OutboxFailure = { id: 'a', channel: 'bale', recipient: '…۷۷۷', created_at: '2026-12-07T10:00:00.000Z', failed_at: '2026-12-07T16:00:00.000Z', attempts: 6, error: 'invalid recipient', retryable: true };

export const SAMPLE = {
	reload: () => {},
	checkOutreach: async () => ({ ok: true, version: 1, body: 'سلام، نمونهٔ کار ما را ببینید.' }),
	reconcileOutreach: async () => undefined,
	closedBusinesses: async () => [],
	approveOutreach: async () => ({ state: 'approved' }),
	markSentOutreach: async () => ({ state: 'sent' }),
	rejectOutreach: async () => ({ state: 'rejected' }),
	setOutreachSettings: async () => ({}),
	refreshWaiting: async () => {},
	// The module list's own reader, so the older entries' `modules` stays as their pictures know it.
	listParts: async () => [
		{ id: 'sample-one', label: 'فروشگاه', enabled: true, entities: [] },
		{ id: 'sample-two', label: 'وبلاگ', enabled: false, entities: [] }
	],
	runCommand: async (name?: string) => (name === 'crm.notice.clients' ? { clients: [{ business: 'b1', name: 'کلینیک نمونه', category: 'dental', channel: 'sms', why: null }], daily_cap: 50, sms_part_rial: 700 } : name === 'crm.notice.result' ? { key: null, messages: [] } : name === 'appointment.hours.get' ? { providers: [{ id: 'p1', name: 'دکتر نمونه', days: [{ weekday: 'sat', ranges: [{ start: '09:00', end: '13:00' }] }], dated_rules: 0 }], same: true, extra_openings: 0, inactive_with_hours: 0 } : {}),
	// A preview opens none of a piece's windows, so nothing is written from one.
	noWindow: () => false,
	listAll: async (type: string) => ({
		items: type === 'crm_outreach_draft' ? [{ id: 'd1', version: 1, data: { state: 'draft', channel: 'manual', asset_tag: 'sample', body: 'سلام، نمونهٔ کار ما را ببینید.', opportunity: 'o1' } }] : type === 'crm_opportunity' ? [{ id: 'o1', version: 1, data: { title: 'سایت کلینیک نمونه', stage: 'demo', estimated_value_rial: 120000000 }, updated_at: '2026-12-01T00:00:00Z' }] : [],
		refTitles: {}
	}),
	updateEntity: async () => ({ id: 'o1', version: 2 }),
	apptInfo: async () => ({ booking_settings: { schema: { type: 'object', properties: { key: { type: 'string' }, sms_code: { type: 'boolean', title: 'کد پیامکی' } } } } }),
	loadDay: async () => ({
		date_label: 'شنبه ۲۱ آذر',
		providers: [{ id: 'p1', name: 'دکتر نمونه', bookings: [{ id: 'k1', start_label: '۰۹:۰۰', end_label: '۰۹:۳۰', service: 'معاینه', service_id: 's1', status: 'confirmed', name: 'مراجع نمونه', mobile: '۰۹۱۲۰۰۰۰۰۰۰', tracking_code: '', allowed: ['attended'], movable: true }] }]
	}),
	loadUpcoming: async () => ({ bookings: [], waiting: 0 }),
	setStatus: async () => ({}),
	loadWeek: async () => ({
		today: '2026-12-12',
		days: [{ day: '2026-12-12', items: [{ id: 'i1', post_id: 'w1', title: 'نوشتهٔ نمونه', channel: 'bale', state: 'planned', day: '2026-12-12', text: 'متن کوتاهِ نمونه.' }] }, { day: '2026-12-13', items: [] }],
		missed: [],
		posts: [{ id: 'w1', title: 'نوشتهٔ نمونه', published: false }],
		channel: true
	}),
	siteInfo: async () => ({ bale_bot: false }),
	look: async () => null,
	plan: async () => ({}),
	movePlan: async () => ({}),
	cancelPlan: async () => ({}),
	publishNow: async () => {},
	crmInfo: async () => ({ crm_outreach_draft: {} }),
	createEntity: async () => ({ id: 'b1', version: 1 }),
	shopInfo: async () => ({}),
	listUpTo: async (type: string) =>
		type === 'shop_order'
			? { items: [{ id: 's1', version: 1, data: { number: '1001', name: 'مشتری نمونه', state: 'placed', total_rial: 2500000, placed_at: '2026-12-01T08:00:00Z' }, updated_at: '2026-12-01T08:00:00Z' }], refTitles: {}, complete: true, capped: false }
			: { items: [{ id: 'b1', version: 1, data: { title: 'ساختمان نمونه' }, updated_at: '2026-12-01T00:00:00Z' }], refTitles: {}, complete: true },
	run: async <T>() => ({ added: 1 }) as T,
	// Only the studio's record: enough for its list to draw, no lesson of a module.
	modules: async () => [{ id: 'sample', enabled: true, entities: [{ type: 'studio_composition' }] }],
	outboxFailures: async () => ({ items: [failure], total: 1, waiting: 0, waiting_since: null }),
	retryOutbox: async () => ({ id: 'a', status: 'pending' }),
	getSettings: async () => ({ value: { base: 'fa', enabled: [] as string[] }, version: 1 }),
	listEntities: async (type?: string) => ({ items: type === 'studio_composition' ? [{ id: 'c1', data: { title: 'راهنمای تازه' }, updated_at: '2026-12-10T10:00:00Z' }] : [], next: null }),
	// The closing form asks a day's bookings too; its preview has none.
	closingDay: async () => ({ date_label: '', provider_label: '', providers: [] }),
	translationView: async () => ({ published: false, fields: [] }),
	setTranslation: async () => ({}),
	putSettings: async () => ({ version: 2 }),
	wallet: async () => ({ mode: 'prepaid' as const, balance_rial: 1970000, held_rial: 50000, available_rial: 1920000, totals: [], holds: [], prices: { ai_hold_rial: 5000, min_charge_rial: 1000, ai_markup_percent: 20, ai_models: [], units: [] } }),
	walletLedger: async () => ({ items: [], next: null }),
	aiInvocations: async () => ({ items: [] }),
	endUsers: async () => ({ total: 1, rows: [{ key: 'u1', version: null, cells: { id: { state: 'value' as const, value: 'u1' }, phone: { state: 'value' as const, value: '۰۹۱۲•••۰۰۰۰' }, created_at: { state: 'value' as const, value: '2026-12-01T08:00:00Z' }, last_seen_at: { state: 'value' as const, value: '2026-12-02T08:00:00Z' }, sessions: { state: 'value' as const, value: 1 } } }], next: null }),
	eraseEndUser: async () => undefined,
	payments: async () => ({ payments: [] }),
	offers: async () => ({ offers: [] }),
	colleagues: async () => [{ id: 'c1', username: 'nemune', role: 'secretary', active: true, phone: '۰۹۱۲•••۰۰۰۰' }],
	loadSettings: async () => null,
	saveSettings: async () => ({ id: 'b1', version: 1 }),
	siteOverview: async () => ({ services: { sms: { configured: true } } }),
	fleetStatus: async () => ({ hosts: [{ host_id: 'sample-host', ok: false, error: '', received_at: null, last_ok_at: null, report: null }], stale_after_secs: 900 }),
	listSiteRequests: async () => ({ items: [] }),
	requestSite: async () => undefined,
	siteAction: async () => undefined,
	attachDemo: async () => undefined,
	getEntity: async () => ({ id: 'l1', version: 1, data: {} }),
	plans: async () => ({ items: [] }),
	purchases: async () => ({ items: [] }),
	savePlan: async () => undefined,
	refundPurchase: async () => undefined,
	mcpTypes: async () => ({ items: [{ type: 'page', label: 'صفحه‌ها', read: true, propose: true }] }),
	apiNames: async () => ({ items: [] }),
	createKey: async () => ({ id: 'a', key: '…', expires_at: '2027-03-07T10:00:00.000Z' }),
	/** Opens no payment: a press says the gateway is not there, and nobody leaves the gallery. */
	openPayment: () => Promise.reject(new Problem({ status: 503, title: '', detail: '', code: 'payment.unavailable' })),
	me: async () => ({ sub: 'u', username: 'u', perms: ['data:query', 'crm_outreach:approve'] }),
	catalogue: async () => ({ tables: [{ name: 'note', class: 'entity', rows: 3, editable: true, columns: [], text: 'یادداشت‌ها' }] }),
	runQuery: async () => ({ columns: [], rows: [], truncated: false, elapsed_ms: 1, event_seq: 1 })
};
