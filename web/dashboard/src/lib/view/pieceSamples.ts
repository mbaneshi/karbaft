/**
 * What a whole piece's server calls answer in the gallery, and in the test
 * that holds the gallery's drawing against the view's: one set of answers, so
 * a preview asks nothing and writes nothing.
 */
import type { OutboxFailure } from '$lib/api/outbox';

const failure: OutboxFailure = { id: 'a', channel: 'bale', recipient: '…۷۷۷', created_at: '2026-12-07T10:00:00.000Z', failed_at: '2026-12-07T16:00:00.000Z', attempts: 6, error: 'invalid recipient', retryable: true };

export const SAMPLE = {
	modules: async () => [],
	outboxFailures: async () => ({ items: [failure], total: 1, waiting: 0, waiting_since: null }),
	retryOutbox: async () => ({ id: 'a', status: 'pending' }),
	getSettings: async () => ({ value: { base: 'fa', enabled: [] as string[] }, version: 1 }),
	listEntities: async () => ({ items: [], next: null }),
	createEntity: async () => ({ id: 'a', version: 1, data: {} }),
	loadDay: async () => ({ date_label: '', provider_label: '', providers: [] }),
	translationView: async () => ({ published: false, fields: [] }),
	setTranslation: async () => ({}),
	mcpTypes: async () => ({ items: [{ type: 'page', label: 'صفحه‌ها', read: true, propose: true }] }),
	apiNames: async () => ({ items: [] }),
	createKey: async () => ({ id: 'a', key: '…', expires_at: '2027-03-07T10:00:00.000Z' }),
	me: async () => ({ sub: 'u', username: 'u', perms: ['data:query'] }),
	catalogue: async () => ({ tables: [{ name: 'note', class: 'entity', rows: 3, editable: true, columns: [], text: 'یادداشت‌ها' }] }),
	runQuery: async () => ({ columns: [], rows: [], truncated: false, elapsed_ms: 1, event_seq: 1 })
};
