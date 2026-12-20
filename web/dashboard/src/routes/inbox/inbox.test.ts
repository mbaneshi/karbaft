import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { decide, flags, sourceLabel, type InboxItem } from './logic';
import { INBOX } from './messages';

const item = (over: Partial<InboxItem> = {}): InboxItem => ({
	source: 'proposal',
	id: 'p1',
	summary: 'یک پیشنهاد',
	created_at: '2026-12-20T10:00:00.000Z',
	expires_at: null,
	href: '/inbox',
	approve: { command: 'proposal.decide', input: { id: 'p1', approve: true } },
	reject: { command: 'proposal.decide', input: { id: 'p1', approve: false } },
	detail: {},
	...over
});

beforeEach(() => vi.resetAllMocks());

describe('the approvals inbox logic', () => {
	it('labels_each_known_source', () => {
		expect(sourceLabel('proposal')).toBe(INBOX.sources.proposal);
		expect(sourceLabel('changeset')).toBe(INBOX.sources.changeset);
		expect(sourceLabel('crm_outreach_draft')).toBe(INBOX.sources.crm_outreach_draft);
		expect(INBOX.sources.proposal).toBe('پیشنهاد دستیار');
	});
	it('an_unknown_source_falls_back_to_its_name', () => {
		expect(sourceLabel('brand_new')).toBe('brand_new');
	});
	it('flags_untrusted_and_stale', () => {
		expect(flags(item({ detail: { provenance: 'untrusted' } }))).toEqual(['untrusted']);
		expect(flags(item({ source: 'changeset', detail: { stale: true, pages: ['home'] } }))).toEqual(['stale']);
		expect(flags(item({ detail: { provenance: 'trusted' } }))).toEqual([]);
		expect(flags(item({ source: 'changeset', detail: { stale: false } }))).toEqual([]);
	});
	it('decide_posts_the_items_own_call', async () => {
		vi.mocked(runCommand).mockResolvedValue({});
		const i = item();
		await decide(i, true);
		expect(runCommand).toHaveBeenLastCalledWith('proposal.decide', { id: 'p1', approve: true });
		await decide(i, false);
		expect(runCommand).toHaveBeenLastCalledWith('proposal.decide', { id: 'p1', approve: false });
	});
	it('an_item_without_calls_offers_only_the_link', async () => {
		const i = item({ approve: null, reject: null });
		await decide(i, true);
		await decide(i, false);
		expect(runCommand).not.toHaveBeenCalled();
	});
});
