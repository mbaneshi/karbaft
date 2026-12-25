import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { askedBy, askedByName, blockedReason, buttonLabels, canApprove, changedFields, channelLabel, countLabel, decide, detailLines, flags, hasOwnScreen, heldCode, isRefusal, offNames, previewOf, showEmpty, sourceLabel, type InboxItem } from './logic';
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
	detail: { command: 'page.create', input: { n: 1 } },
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
	it('only_a_proposal_whose_card_shows_its_input_is_approved_here', () => {
		const call = { command: 'x.approve', input: { id: 'x' } };
		expect(canApprove(item({ detail: { command: 'page.create' } }))).toBe(false);
		expect(canApprove(item({ source: 'changeset', approve: call, detail: { stale: false, pages: ['home'] } }))).toBe(false);
		expect(canApprove(item({ source: 'crm_outreach_draft', approve: call, detail: { channel: 'bale', input: {} } }))).toBe(false);
	});
	it('each_card_shows_what_its_source_carries', () => {
		expect(detailLines(item())).toEqual([
			{ label: INBOX.command, text: 'page.create', code: true },
			{ label: INBOX.input, text: '', code: false, value: { n: 1 } }
		]);
		expect(detailLines(item({ detail: { command: 'page.create' } }))).toEqual([{ label: INBOX.command, text: 'page.create', code: true }]);
		expect(detailLines(item({ source: 'changeset', detail: { stale: false, pages: ['home', 'about'] } }))).toEqual([
			{ label: INBOX.pages, text: `home${INBOX.listSep}about`, code: false }
		]);
		expect(detailLines(item({ source: 'crm_outreach_draft', detail: { channel: 'bale', reason: 'فرصت تازه', asset_tag: 't' } }))).toEqual([
			{ label: INBOX.channel, text: INBOX.channels.bale, code: false },
			{ label: INBOX.reason, text: 'فرصت تازه', code: false }
		]);
		expect(detailLines(item({ source: 'brand_new', detail: { secret: 'x' } }))).toEqual([]);
	});
	it('a_full_page_says_there_may_be_more', () => {
		expect(countLabel(3)).toBe('۳');
		expect(countLabel(100)).toBe('۱۰۰+');
	});
	it('a_channel_is_shown_in_plain_words_and_an_unknown_one_as_it_is', () => {
		expect(channelLabel('bale')).toBe(INBOX.channels.bale);
		expect(channelLabel('sms')).toBe(INBOX.channels.sms);
		expect(channelLabel('manual')).toBe(INBOX.channels.manual);
		expect(channelLabel('fax')).toBe('fax');
		expect(INBOX.channels.bale).not.toBe('bale');
	});
	it('decide_returns_what_the_command_answered_and_spots_a_refusal', async () => {
		vi.mocked(runCommand).mockResolvedValue({ refused: 'quiet_hours' });
		const answer = await decide(item(), true);
		expect(isRefusal(answer)).toBe(true);
		expect(isRefusal({ state: 'queued' })).toBe(false);
		expect(isRefusal(undefined)).toBe(false);
		expect(isRefusal(null)).toBe(false);
	});
	it('a_failed_source_never_shows_the_empty_promise', () => {
		expect(showEmpty({ items: [], failed: [] })).toBe(true);
		expect(showEmpty({ items: [], failed: ['crm'] })).toBe(false);
		expect(showEmpty({ items: [item()], failed: [] })).toBe(false);
	});

	it('changed_fields_lists_only_what_differs', () => {
		const before = { question: 'ساعت کاری؟', answer: '۹ تا ۵', published: true, position: 1 };
		const after = { question: 'ساعت کاری؟', answer: '۹ تا ۶', published: true, position: 1 };
		expect(changedFields(before, after)).toEqual([{ field: 'answer', before: '۹ تا ۵', after: '۹ تا ۶' }]);
		// A field that appears or disappears counts as changed; nested values are compared whole.
		expect(changedFields({ a: 1, tags: ['x'] }, { tags: ['x'], b: 2 })).toEqual([
			{ field: 'a', before: 1, after: undefined },
			{ field: 'b', before: undefined, after: 2 }
		]);
	});

	it('a_created_record_lists_every_field_as_new', () => {
		expect(changedFields(null, { question: 'س', answer: 'ج' })).toEqual([
			{ field: 'question', before: undefined, after: 'س' },
			{ field: 'answer', before: undefined, after: 'ج' }
		]);
		// A deleted record lists every field as removed.
		expect(changedFields({ question: 'س' }, null)).toEqual([{ field: 'question', before: 'س', after: undefined }]);
	});

	it('a_null_preview_shows_the_fallback', () => {
		// No `preview` key: the command offers none. `null`: it cannot be shown now.
		expect(previewOf(item())).toEqual({ kind: 'none' });
		expect(previewOf(item({ detail: { command: 'faq_item.update', input: {}, preview: null } }))).toEqual({ kind: 'unavailable' });
		expect(previewOf(item({ detail: { command: 'faq_item.create', input: { data: {} }, preview: { before: null, after: { question: 'س' } } } }))).toEqual({
			kind: 'changes',
			type: 'faq_item',
			verb: 'create',
			comparable: false,
			id: null,
			record: { question: 'س' },
			changes: [{ field: 'question', before: undefined, after: 'س' }]
		});
		// An update names its record: the id from the input, the record as it is now.
		const update = previewOf(
			item({ detail: { command: 'faq_item.update', input: { id: 'f1', version: 2 }, preview: { before: { question: 'س', answer: 'الف' }, after: { question: 'س', answer: 'ب' } } } })
		);
		expect(update).toMatchObject({ kind: 'changes', verb: 'update', comparable: true, id: 'f1', record: { question: 'س', answer: 'الف' } });
		// A delete seen by someone who may not read the record: nothing to compare, and it is still a delete.
		const hidden = previewOf(item({ detail: { command: 'faq_item.delete', input: { id: 'f1', version: 2 }, preview: { before: null, after: null } } }));
		expect(hidden).toMatchObject({ kind: 'changes', verb: 'delete', comparable: false, id: 'f1', changes: [] });
		// Only a proposal carries a preview.
		expect(previewOf(item({ source: 'changeset', detail: { preview: null } }))).toEqual({ kind: 'none' });
	});
});

describe('a proposal the outreach rules would hold', () => {
	it('names the rule it knows and nothing else', () => {
		expect(heldCode(item({ detail: { preview: { before: null, after: null, held: 'quiet_hours' } } }))).toBe('quiet_hours');
		expect(heldCode(item({ detail: { preview: { held: 'something new' } } }))).toBeNull();
		expect(heldCode(item({ detail: { preview: null } }))).toBeNull();
		expect(heldCode(item())).toBeNull();
	});
});

describe('a follow-up card', () => {
	const card = (origin: string): InboxItem =>
		({ source: 'proposal', detail: { origin }, approve: null, reject: null }) as unknown as InboxItem;

	it('says what a tap does, and other proposals keep their words', () => {
		expect(buttonLabels(card('proactive'))).toEqual({ approve: INBOX.send, reject: INBOX.setAside });
		expect(buttonLabels(card('assistant'))).toEqual({ approve: INBOX.approve, reject: INBOX.reject });
	});
});

describe('what a proposal card says', () => {
	const filed = (over: Partial<InboxItem> = {}, detail: Record<string, unknown> = {}) =>
		item({ detail: { command: 'shop_product.update', origin: 'assistant', input: { id: 'x' }, preview: { before: {}, after: {} }, ...detail }, ...over });
	const off = offNames([
		{ id: 'shop', enabled: false, entities: [{ type: 'shop_product' }] },
		{ id: 'faq', enabled: true, entities: [{ type: 'faq_item' }] }
	]);

	it('says_why_approving_cannot_work', () => {
		const now = Date.parse('2026-12-20T12:00:00Z');
		expect(blockedReason(filed(), new Set(), now)).toBeNull();
		expect(blockedReason(filed({ expires_at: '2026-12-20T11:00:00Z' }), new Set(), now)).toBe('expired');
		expect(blockedReason(filed(), off, now)).toBe('module_off');
		expect(blockedReason(filed({}, { preview: null }), new Set(), now)).toBe('changed');
	});
	it('says_who_asked', () => {
		expect(askedBy(filed())).toBe(INBOX.askers.assistant);
		expect(askedBy(filed({}, { origin: 'leads' }))).toBe('leads');
		expect(askedBy(item())).toBe('');
	});
	it('names_the_person_after_the_source_as_the_server_sends_it', () => {
		expect(askedByName(filed({}, { asked_by: 'sara' }))).toBe('sara');
		expect(askedByName(filed({}, { asked_by: 'someone who has left' }))).toBe('someone who has left');
		expect(askedByName(filed())).toBe('');
		expect(askedByName(item({ source: 'changeset', detail: { asked_by: 'sara' } }))).toBe('');
	});
});
