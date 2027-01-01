import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

// The base the dashboard is served under: a link without it leaves the dashboard.
vi.mock('$app/paths', () => ({ base: '/admin' }));
vi.mock('$lib/api/inbox', () => ({ inbox: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/crm', () => ({ checkOutreach: vi.fn(), approveOutreach: vi.fn() }));
vi.mock('$lib/api/agent', async (orig) => {
	const real = await orig<typeof import('$lib/api/agent')>();
	return { ...real, changeset: vi.fn(), approveChangeset: vi.fn(), rejectChangeset: vi.fn() };
});

import { Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { approveChangeset, changeset as changesetView } from '$lib/api/agent';
import { approveOutreach, checkOutreach, type OutreachCheck } from '$lib/api/crm';
import { inbox, type InboxItem } from '$lib/api/inbox';
import { modules } from '$lib/api/modules';
import { AGENT } from '$lib/messages/agent';
import type { ChangesetView } from '$lib/types';
import { refusalMessage } from '../crm/queue/logic';
import { CRM } from '../crm/messages';
import { problemMessage } from '$lib/messages';
import { INBOX } from './messages';
import Page from './+page.svelte';

const item: InboxItem = {
	source: 'proposal',
	id: 'p1',
	summary: 'یک پیشنهاد',
	created_at: '2026-12-20T10:00:00.000Z',
	expires_at: null,
	href: '/inbox',
	approve: { command: 'proposal.decide', input: { id: 'p1', approve: true } },
	reject: { command: 'proposal.decide', input: { id: 'p1', approve: false } },
	detail: { command: 'page.create', origin: 'engine', provenance: 'internal', input: { n: 1 } }
};

const draft: InboxItem = {
	source: 'crm_outreach_draft',
	id: 'd1',
	summary: 'سلام، نمونهٔ کار ما را ببینید.',
	created_at: '2026-12-20T11:00:00.000Z',
	expires_at: null,
	href: '/crm/queue',
	approve: { command: 'crm.outreach.approve', input: { id: 'd1', version: 1 } },
	reject: { command: 'crm.outreach.reject', input: { id: 'd1', reason: '' } },
	detail: { channel: 'bale', asset_tag: 'intro-1', reason: 'فرصت تازه' }
};

const changeset: InboxItem = {
	source: 'changeset',
	id: 'c1',
	summary: 'بخش خدمات را بالا ببر',
	created_at: '2026-12-20T12:00:00.000Z',
	expires_at: null,
	href: '/agent',
	approve: { command: 'changeset.approve', input: { id: 'c1' } },
	reject: { command: 'changeset.reject', input: { id: 'c1' } },
	detail: { stale: false, pages: ['home'] }
};

const label = (action: string, i: InboxItem) => INBOX.actionLabel(action, INBOX.sources[i.source]);

const check = (over: Partial<OutreachCheck> = {}): OutreachCheck => ({
	ok: true,
	recipient_masked: '•••• 4567',
	channel: 'bale',
	version: 3,
	body: 'سلام، نمونهٔ کار ما را ببینید. لغو: ۱۱',
	...over
});

const homePage = (title: string) => ({
	slug: 'home',
	title: 'خانه',
	published: true,
	doc: { sections: [{ blocks: [{ id: 'hero', type: 'hero', props: { title } }] }] }
});
const view: ChangesetView = {
	id: 'c1',
	status: 'proposed',
	summary: 'بخش خدمات را بالا ببر',
	changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: homePage('قدیمی'), after: homePage('جدید') }],
	stale: false
};

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(inbox).mockResolvedValue({ items: [item], failed: [] });
});

describe('the inbox page', () => {
	it('a_refusal_whose_item_is_gone_shows_on_the_page', async () => {
		const p = new Problem({ status: 409, title: 'x', detail: 'x', code: 'approval.decided' });
		vi.mocked(runCommand).mockRejectedValue(p);
		vi.mocked(inbox).mockResolvedValueOnce({ items: [item], failed: [] }).mockResolvedValue({ items: [], failed: [] });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: label(INBOX.approve, item) }));
		await waitFor(() => expect(inbox).toHaveBeenCalledTimes(2));
		await waitFor(() => expect(screen.getByTestId('gone')).toHaveTextContent(problemMessage(p)));
		expect(screen.queryByTestId('inbox-item')).toBeNull();
	});

	it('a_refusal_whose_item_is_still_listed_shows_on_its_card', async () => {
		const p = new Problem({ status: 403, title: 'x', detail: 'x', code: 'forbidden' });
		vi.mocked(runCommand).mockRejectedValue(p);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: label(INBOX.approve, item) }));
		await waitFor(() => expect(inbox).toHaveBeenCalledTimes(2));
		const card = await screen.findByTestId('inbox-item');
		await waitFor(() => expect(card.querySelector('[role="alert"]')).toHaveTextContent(problemMessage(p)));
		expect(screen.getByTestId('gone')).toHaveTextContent('');
	});

	it('a_refusal_in_the_answer_says_to_open_the_items_own_screen', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check());
		vi.mocked(runCommand).mockResolvedValue({ refused: 'quiet_hours' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: label(INBOX.reject, draft) }));
		const card = await screen.findByTestId('inbox-item');
		await waitFor(() => expect(card.querySelector('[role="alert"]')).toHaveTextContent(INBOX.notDoneHere));
		const alert = card.querySelector('[role="alert"]') as HTMLElement;
		expect(alert.querySelector('a')).toHaveAttribute('href', '/admin/crm/queue');
	});

	it('a_proposal_card_shows_its_command_and_input_and_offers_approve', async () => {
		render(Page);
		const ok = await screen.findByRole('button', { name: label(INBOX.approve, item) });
		expect(ok).toHaveAttribute('aria-describedby');
		expect(document.getElementById(ok.getAttribute('aria-describedby') ?? '')).toHaveTextContent(item.summary);
		expect(screen.getByText('page.create')).toBeInTheDocument();
		expect(screen.getByTestId('inbox-item')).toHaveTextContent('n: 1');
	});

	it('a_draft_shows_its_recipient_and_exact_text_and_is_approved_at_the_checked_version', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check());
		vi.mocked(approveOutreach).mockResolvedValue({ state: 'queued' });
		render(Page);
		const ok = await screen.findByRole('button', { name: label(INBOX.approve, draft) });
		expect(checkOutreach).toHaveBeenCalledWith('d1');
		// The card shows what approve would send, to whom, not the stored draft text.
		expect(screen.getByText(check().body)).toBeInTheDocument();
		expect(screen.queryByText(draft.summary)).toBeNull();
		expect(screen.getByText('•••• 4567')).toBeInTheDocument();
		expect(screen.getByText('فرصت تازه')).toBeInTheDocument();
		await fireEvent.click(ok);
		await waitFor(() => expect(approveOutreach).toHaveBeenCalledWith('d1', 3));
		expect(runCommand).not.toHaveBeenCalled();
		await waitFor(() => expect(inbox).toHaveBeenCalledTimes(2));
	});

	it('a_manual_draft_says_the_owner_sends_it_by_hand', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check({ channel: 'manual', recipient_masked: null }));
		render(Page);
		await screen.findByRole('button', { name: label(INBOX.approve, draft) });
		expect(screen.getByText(CRM.recipientManual)).toBeInTheDocument();
	});

	it('a_message_about_their_site_links_to_it', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check({ site: 'https://clinic.test' }));
		render(Page);
		const link = await screen.findByRole('link', { name: CRM.openSite });
		expect(link).toHaveAttribute('href', 'https://clinic.test');
		expect(link).toHaveAttribute('target', '_blank');
		expect(screen.getByText(`${CRM.openSiteFirst}:`)).toBeInTheDocument();
	});

	it('a_draft_that_would_be_refused_says_why_and_offers_no_approve', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check({ ok: false, code: 'quiet_hours' }));
		render(Page);
		const card = await screen.findByTestId('inbox-item');
		await waitFor(() => expect(card).toHaveTextContent(refusalMessage('quiet_hours')));
		expect(screen.queryByRole('button', { name: label(INBOX.approve, draft) })).toBeNull();
		expect(screen.getByRole('link', { name: label(INBOX.review, draft) })).toHaveAttribute('href', '/admin/crm/queue');
		expect(screen.getByRole('button', { name: label(INBOX.reject, draft) })).toBeInTheDocument();
	});

	it('a_refusing_check_without_a_code_still_says_it_cannot_be_done_here', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check({ ok: false }));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('would-refuse')).toHaveTextContent(INBOX.notDoneHere));
		expect(screen.queryByRole('button', { name: label(INBOX.approve, draft) })).toBeNull();
	});

	it('the_list_shows_before_a_slow_check_answers', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockReturnValue(new Promise(() => undefined));
		render(Page);
		expect(await screen.findByText(draft.summary)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: label(INBOX.reject, draft) })).not.toBeDisabled();
	});

	it('a_draft_whose_check_fails_is_opened_on_its_own_screen', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockRejectedValue(new Problem({ status: 403, title: 'x', detail: 'x', code: 'forbidden' }));
		render(Page);
		await screen.findByTestId('inbox-item');
		await waitFor(() => expect(checkOutreach).toHaveBeenCalled());
		expect(screen.queryByRole('button', { name: label(INBOX.approve, draft) })).toBeNull();
		expect(screen.getByRole('link', { name: label(INBOX.review, draft) })).toHaveAttribute('href', '/admin/crm/queue');
		expect(screen.getByText(draft.summary)).toBeInTheDocument();
	});

	it('a_refused_approval_of_a_draft_shows_its_reason', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [draft], failed: [] });
		vi.mocked(checkOutreach).mockResolvedValue(check());
		vi.mocked(approveOutreach).mockResolvedValue({ refused: 'daily_cap' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: label(INBOX.approve, draft) }));
		const card = await screen.findByTestId('inbox-item');
		await waitFor(() => expect(card.querySelector('[role="alert"]')).toHaveTextContent(refusalMessage('daily_cap')));
	});

	it('a_page_change_shows_its_changes_and_is_approved_here', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [changeset], failed: [] });
		vi.mocked(changesetView).mockResolvedValue(view);
		vi.mocked(approveChangeset).mockResolvedValue({ ...view, status: 'approved' });
		render(Page);
		const ok = await screen.findByRole('button', { name: AGENT.approve });
		expect(changesetView).toHaveBeenCalledWith('c1');
		expect(screen.getByText('قدیمی')).toBeInTheDocument();
		expect(screen.getByText('جدید')).toBeInTheDocument();
		expect(screen.getByRole('link', { name: AGENT.preview })).toHaveAttribute('href', '/v1/changesets/c1/preview/p1');
		// The card's own approve is the only one: no second button from the list.
		expect(screen.queryByRole('button', { name: label(INBOX.approve, changeset) })).toBeNull();
		await fireEvent.click(ok);
		await waitFor(() => expect(approveChangeset).toHaveBeenCalledWith('c1'));
		await waitFor(() => expect(inbox).toHaveBeenCalledTimes(2));
	});

	it('a_page_change_whose_view_fails_is_opened_on_its_own_screen', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [changeset], failed: [] });
		vi.mocked(changesetView).mockRejectedValue(new Problem({ status: 500, title: 'x', detail: 'x' }));
		render(Page);
		await screen.findByTestId('inbox-item');
		await waitFor(() => expect(changesetView).toHaveBeenCalled());
		expect(screen.queryByRole('button', { name: AGENT.approve })).toBeNull();
		expect(screen.getByRole('link', { name: label(INBOX.review, changeset) })).toHaveAttribute('href', '/admin/agent');
		expect(screen.getByText('home')).toBeInTheDocument();
	});

	it('a_stale_page_change_is_opened_not_approved_here', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [{ ...changeset, detail: { stale: true, pages: ['home'] } }], failed: [] });
		render(Page);
		await screen.findByTestId('inbox-item');
		expect(changesetView).not.toHaveBeenCalled();
		expect(screen.getByRole('link', { name: label(INBOX.review, changeset) })).toHaveAttribute('href', '/admin/agent');
	});

	it('a_full_page_says_there_may_be_more', async () => {
		const many = Array.from({ length: 100 }, (_, n) => ({ ...item, id: `p${n}` }));
		vi.mocked(inbox).mockResolvedValue({ items: many, failed: [] });
		render(Page);
		expect(await screen.findByRole('heading', { name: `${INBOX.title} (۱۰۰+)` })).toBeInTheDocument();
	});

	it('both_buttons_are_disabled_while_a_decision_is_in_flight', async () => {
		let release: (v: unknown) => void = () => undefined;
		vi.mocked(runCommand).mockReturnValue(new Promise((r) => (release = r)));
		render(Page);
		const ok = await screen.findByRole('button', { name: label(INBOX.approve, item) });
		const no = screen.getByRole('button', { name: label(INBOX.reject, item) });
		await fireEvent.click(ok);
		await waitFor(() => expect(ok).toBeDisabled());
		expect(no).toBeDisabled();
		release({});
		await waitFor(() => expect(ok).not.toBeDisabled());
	});

	it('a_proposal_with_a_preview_shows_the_changed_fields_with_their_labels', async () => {
		const proposed: InboxItem = {
			...item,
			detail: {
				command: 'faq_item.update',
				origin: 'assistant',
				provenance: 'internal',
				input: { id: 'f1', version: 1, data: { question: 'ساعت کاری؟', answer: '۹ تا ۶' } },
				preview: { before: { question: 'ساعت کاری؟', answer: '۹ تا ۵' }, after: { question: 'ساعت کاری؟', answer: '۹ تا ۶' } }
			}
		};
		vi.mocked(inbox).mockResolvedValue({ items: [proposed], failed: [] });
		vi.mocked(modules).mockResolvedValue([
			{
				id: 'faq',
				version: '1',
				label: 'پرسش‌ها',
				enabled: true,
				reason: null,
				settings: [],
				entities: [
					{
						type: 'faq_item',
						label: 'پرسش',
						label_plural: 'پرسش‌ها',
						title_field: 'question',
						schema: { type: 'object', properties: { question: { 'x-label': 'پرسش' }, answer: { 'x-label': 'پاسخ' } } }
					}
				]
			}
		] as never);
		render(Page);
		const table = await screen.findByTestId('preview');
		// Only the field that changes, with its own label, before and after.
		await waitFor(() => expect(table).toHaveTextContent('پاسخ'));
		expect(table).toHaveTextContent('۹ تا ۵');
		expect(table).toHaveTextContent('۹ تا ۶');
		expect(table).not.toHaveTextContent('ساعت کاری؟');
		// The card names the record it changes: its kind, its own title and its id.
		const record = screen.getByTestId('preview-record');
		await waitFor(() => expect(record).toHaveTextContent('پرسش'));
		expect(record).toHaveTextContent('ساعت کاری؟');
		expect(record).toHaveTextContent('f1');
		// The table replaces the raw input; approving is still one tap.
		expect(screen.queryByText(/"version":1/)).toBeNull();
		expect(screen.getByRole('button', { name: label(INBOX.approve, proposed) })).toBeInTheDocument();
	});

	it('a_proposal_that_changes_nothing_says_so_and_still_names_the_record', async () => {
		const same = { question: 'ساعت کاری؟', answer: '۹ تا ۵' };
		const proposed: InboxItem = {
			...item,
			detail: { command: 'faq_item.update', origin: 'assistant', provenance: 'internal', input: { id: 'f1', version: 1, data: same }, preview: { before: same, after: same } }
		};
		vi.mocked(inbox).mockResolvedValue({ items: [proposed], failed: [] });
		vi.mocked(modules).mockRejectedValue(new Error('offline'));
		render(Page);
		expect(await screen.findByTestId('preview-no-change')).toHaveTextContent(INBOX.noChange);
		// Without the record types' labels the id still says which record.
		expect(screen.getByTestId('preview-record')).toHaveTextContent('f1');
		expect(screen.queryByTestId('preview')).toBeNull();
	});

	it('a_delete_always_says_it_deletes_even_when_the_record_cannot_be_read', async () => {
		const proposed: InboxItem = {
			...item,
			detail: { command: 'faq_item.delete', origin: 'assistant', provenance: 'internal', input: { id: 'f1', version: 1 }, preview: { before: null, after: null } }
		};
		vi.mocked(inbox).mockResolvedValue({ items: [proposed], failed: [] });
		vi.mocked(modules).mockResolvedValue([] as never);
		render(Page);
		expect(await screen.findByTestId('preview-deletes')).toHaveTextContent(INBOX.deletes);
		expect(screen.getByTestId('preview-record')).toHaveTextContent('f1');
		// Never "changes nothing" for a delete.
		expect(screen.queryByTestId('preview-no-change')).toBeNull();
	});

	it('a_preview_that_cannot_be_shown_says_so_and_keeps_the_input', async () => {
		const proposed: InboxItem = { ...item, detail: { ...item.detail, preview: null } };
		vi.mocked(inbox).mockResolvedValue({ items: [proposed], failed: [] });
		render(Page);
		expect(await screen.findByTestId('preview-unavailable')).toHaveTextContent(INBOX.previewUnavailable);
		expect(screen.getByTestId('inbox-item')).toHaveTextContent('n: 1');
	});
});

describe('a proposal card', () => {
	const filed = (over: Partial<InboxItem> = {}): InboxItem => ({
		...item,
		detail: { command: 'shop_product.update', origin: 'assistant', input: { id: 'x' }, preview: null },
		...over
	});

	it('says who asked and keeps approve off, with why, when the record changed', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [filed()], failed: [] });
		vi.mocked(modules).mockResolvedValue([]);
		render(Page);
		const button = await screen.findByRole('button', { name: label(INBOX.approve, item) });
		expect(button).toBeDisabled();
		expect(screen.getByTestId('blocked')).toHaveTextContent(INBOX.blocked.changed);
		expect(screen.getByTestId('asked-by')).toHaveTextContent(INBOX.askers.assistant);
		expect(screen.getByRole('button', { name: label(INBOX.reject, item) })).toBeEnabled();
	});

	it('shows the source and the person on one line', async () => {
		const base = filed();
		vi.mocked(inbox).mockResolvedValue({ items: [filed({ detail: { ...base.detail, asked_by: 'sara' } })], failed: [] });
		vi.mocked(modules).mockResolvedValue([]);
		render(Page);
		const line = await screen.findByTestId('asked-by');
		expect(line).toHaveTextContent(`${INBOX.askedBy}: ${INBOX.askers.assistant}${INBOX.listSep}sara`);
	});

	it('keeps approve off when the module is off', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [filed()], failed: [] });
		vi.mocked(modules).mockResolvedValue([{ id: 'shop', enabled: false, entities: [{ type: 'shop_product', label: 'کالا', schema: {} }] }] as never);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('blocked')).toHaveTextContent(INBOX.blocked.module_off));
	});
});

describe('a link to one card', () => {
	it('scrolls to it once the list has arrived', async () => {
		const scrolled = vi.fn();
		Element.prototype.scrollIntoView = scrolled;
		location.hash = '#item-proposal-p1';
		vi.mocked(inbox).mockResolvedValue({ items: [item], failed: [] });
		render(Page);
		await waitFor(() => expect(scrolled).toHaveBeenCalledTimes(1));
		expect((scrolled.mock.contexts[0] as Element).id).toBe('item-proposal-p1');
		location.hash = '';
	});
});
