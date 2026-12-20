import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { canApprove, decide, flags, hasOwnScreen, showEmpty, sourceLabel, type InboxItem } from './logic';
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
	it('a_proposal_item_has_no_link_to_the_inbox_itself', () => {
		expect(hasOwnScreen(item({ href: '/inbox' }))).toBe(false);
		expect(hasOwnScreen(item({ source: 'changeset', href: '/agent' }))).toBe(true);
	});
	it('a_stale_item_cannot_be_approved_from_the_inbox', () => {
		expect(canApprove(item())).toBe(true);
		expect(canApprove(item({ source: 'changeset', detail: { stale: true } }))).toBe(false);
		expect(canApprove(item({ approve: null }))).toBe(false);
	});
	it('a_failed_source_never_shows_the_empty_promise', () => {
		expect(showEmpty({ items: [], failed: [] })).toBe(true);
		expect(showEmpty({ items: [], failed: ['crm'] })).toBe(false);
		expect(showEmpty({ items: [item()], failed: [] })).toBe(false);
	});
});
