import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/agent'), params: {} } }));
vi.mock('$lib/api/agent', async (orig) => {
	const real = await orig<typeof import('$lib/api/agent')>();
	return { ...real, chat: vi.fn(), conversations: vi.fn(), conversation: vi.fn(), changesets: vi.fn(), changeset: vi.fn(), changesetPreview: vi.fn() };
});

vi.mock('$lib/api/inbox', () => ({ inbox: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<typeof import('$lib/api/modules')>()), modules: vi.fn() }));
vi.mock('$lib/api/auth', async (orig) => ({ ...(await orig<typeof import('$lib/api/auth')>()), me: vi.fn() }));

vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ createEntity: vi.fn(), updateEntity: vi.fn(), getEntity: vi.fn() }));

import { createEntity, getEntity, updateEntity } from '$lib/api/entities';
import { inbox } from '$lib/api/inbox';
import { runCommand } from '$lib/api/commands';
import { modules } from '$lib/api/modules';
import { me } from '$lib/api/auth';
import { siteInfo } from '$lib/api/site';
import * as api from '$lib/api/agent';
import { Problem } from '$lib/api';
import { KIT } from '$lib/messages/kit';
import { AGENT, AGENT_EXAMPLES, assistantOff } from '$lib/messages/agent';
import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
import { GUIDE_UI } from '$lib/messages/guides';
import { PATTERNS } from '$lib/messages/patterns';
import { INBOX } from '../inbox/messages';
import Page from './+page.svelte';

beforeEach(() => {
	vi.resetAllMocks();
	sessionStorage.clear();
	vi.mocked(api.changesets).mockResolvedValue([]);
	vi.mocked(siteInfo).mockResolvedValue({ site_name: 'کافه', operator_name: 'رهنما', bale_bot: false, assistant: true });
});

describe('agent page', () => {
	it('sends on Enter, not on Shift+Enter', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'سلام!', changeset_id: null });
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'سلام' } });
		await fireEvent.keyDown(box, { key: 'Enter', shiftKey: true });
		expect(api.chat).not.toHaveBeenCalled();
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('سلام', null, null, { views: true }));
		await waitFor(() => expect(screen.getByText('سلام!')).toBeInTheDocument());
		expect(sessionStorage.getItem('agent.conversation')).toBe('k1');
	});

	it('restores conversation from sessionStorage, skipping empty bubbles', async () => {
		sessionStorage.setItem('agent.conversation', 'k1');
		vi.mocked(api.conversation).mockResolvedValue({
			messages: [
				{ role: 'user', content: 'پرسش' },
				{ role: 'assistant', content: '' },
				{ role: 'assistant', content: 'پاسخ' }
			]
		});
		render(Page);
		await waitFor(() => expect(screen.getByText('پاسخ')).toBeInTheDocument());
		expect(screen.getByText('پرسش')).toBeInTheDocument();
		expect(api.conversation).toHaveBeenCalledWith('k1');
		expect(document.querySelectorAll('.bubble')).toHaveLength(2);
	});

	it('drops an unknown stored conversation id', async () => {
		sessionStorage.setItem('agent.conversation', 'gone');
		vi.mocked(api.conversation).mockRejectedValue(
			new Problem({ status: 404, title: 'x', detail: 'x', code: 'agent.conversation_not_found' })
		);
		render(Page);
		await waitFor(() => expect(sessionStorage.getItem('agent.conversation')).toBeNull());
	});

	it('has a heading, an explanation and example requests that fill the message box', async () => {
		render(Page);
		await screen.findByRole('textbox');
		expect(screen.getByRole('heading', { level: 1, name: AGENT.nav })).toBeInTheDocument();
		expect(screen.getByText(AGENT.intro)).toBeInTheDocument();
		const box = screen.getByRole('textbox', { name: AGENT.message });
		// Empty: right-to-left, so the caret starts on the right.
		expect(box).toHaveAttribute('dir', 'rtl');
		await fireEvent.click(screen.getByRole('button', { name: new RegExp(AGENT_EXAMPLES[0].slice(0, 10)) }));
		expect(box).toHaveValue(AGENT_EXAMPLES[0]);
		expect(box).toHaveAttribute('dir', 'auto');
		await waitFor(() => expect(box).toHaveFocus());
	});

	it('starts a new conversation', async () => {
		sessionStorage.setItem('agent.conversation', 'k1');
		vi.mocked(api.conversation).mockResolvedValue({ messages: [{ role: 'user', content: 'پرسش' }] });
		render(Page);
		await screen.findByText('پرسش');
		await fireEvent.click(screen.getByRole('button', { name: AGENT.newConversation }));
		expect(screen.queryByText('پرسش')).not.toBeInTheDocument();
		expect(sessionStorage.getItem('agent.conversation')).toBeNull();
		expect(screen.getByText(AGENT.emptyTitle)).toBeInTheDocument();
	});

	it('the assistant screen asks for views and draws a reply that carries one', async () => {
		const view = { id: '', type: 'view', children: [{ id: 'g', type: 'view-grid', props: { label: 'خلاصه' } }] };
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'نما را گذاشتم.', changeset_id: null, view });
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'بازدید' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('بازدید', null, null, { views: true }));
		await screen.findByText('نما را گذاشتم.');
		expect(await screen.findByRole('region', { name: AGENT.viewLabel })).toBeInTheDocument();
	});
});

describe('where the assistant is not on for this site', () => {
	async function open(perms: string[]) {
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 'کافه', operator_name: 'رهنما', bale_bot: false, assistant: false });
		vi.mocked(me).mockResolvedValue({ sub: 'u', username: 'u', perms } as never);
		render(Page);
		await screen.findByText(assistantOff(perms.includes('*:*'), 'رهنما'));
		expect(screen.queryByRole('textbox')).toBeNull();
		expect(screen.queryByRole('button', { name: AGENT.send })).toBeNull();
		expect(screen.queryByText(AGENT.intro)).toBeNull();
		expect(screen.queryByText(AGENT.emptyTitle)).toBeNull();
		expect(screen.queryByText(AGENT_EXAMPLES[0])).toBeNull();
		expect(screen.queryByText(GUIDE_UI.gotIt)).toBeNull();
	}

	it('tells the owner who to ask, with the way to the AI settings', async () => {
		await open(['*:*']);
		expect(screen.getByRole('link', { name: PAGE_CONVERSATION.aiSettings })).toHaveAttribute('href', '/settings/ai');
	});

	it('tells a colleague to ask the manager', async () => {
		await open(['agent:chat']);
		expect(screen.queryByRole('link', { name: PAGE_CONVERSATION.aiSettings })).toBeNull();
	});

	it('keeps an earlier conversation readable', async () => {
		sessionStorage.setItem('agent.conversation', 'k1');
		vi.mocked(api.conversation).mockResolvedValue({ messages: [{ role: 'user', content: 'پرسش' }] });
		await open(['*:*']);
		expect(await screen.findByText('پرسش')).toBeInTheDocument();
		expect(screen.getByRole('button', { name: AGENT.past })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: AGENT.newConversation })).toBeNull();
	});
});

describe('a proposal stands under the reply that made it', () => {
	const cs = (id: string, status = 'proposed') =>
		({ id, status, summary: `تغییر ${id}`, stale: false, changes: [{ page_id: 'p1', slug: 'home', before: null, after: { title: 'خانه', slug: 'home', published: true, doc: { sections: [] } } }], settings: [], ops: [] }) as never;
	const talk = { messages: [{ role: 'user', content: 'پرسش' }, { role: 'assistant', content: 'پیشنهاد دادم.' }] };
	const reply = () => screen.getByText('پیشنهاد دادم.').closest('li')!;
	const card = (id: string) => screen.getByText(`تغییر ${id}`);
	const wide = (matches: boolean) =>
		vi.stubGlobal('matchMedia', (q: string) => ({ matches: matches && !q.includes('pointer'), addEventListener() {}, removeEventListener() {} }));
	const keep = (at: Record<string, string>) => {
		sessionStorage.setItem('agent.conversation', 'k1');
		sessionStorage.setItem('agent.conversation.proposals', JSON.stringify({ conversation: 'k1', at }));
		vi.mocked(api.conversation).mockResolvedValue(talk as never);
	};

	beforeEach(() => {
		wide(false);
		vi.mocked(api.changesetPreview).mockResolvedValue('<h1>x</h1>');
	});
	afterEach(() => vi.unstubAllGlobals());

	async function ask() {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پیشنهاد دادم.', changeset_id: 'cs1' });
		vi.mocked(api.changeset).mockResolvedValue(cs('cs1'));
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'پرسش' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await screen.findAllByText('تغییر cs1');
	}

	it('a new proposal is inside its reply, and only the two ids and a position are kept', async () => {
		await ask();
		expect(reply()).toContainElement(card('cs1'));
		expect(screen.getAllByText('تغییر cs1')).toHaveLength(1);
		expect(JSON.parse(sessionStorage.getItem('agent.conversation.proposals')!)).toEqual({ conversation: 'k1', at: { '0': 'cs1' }, rows: {} });
	});

	it('after a reload it is under its reply again', async () => {
		keep({ '0': 'cs1' });
		vi.mocked(api.changesets).mockResolvedValue([cs('cs1')]);
		render(Page);
		await waitFor(() => expect(reply()).toContainElement(card('cs1')));
		expect(screen.queryByRole('heading', { name: AGENT.pending })).toBeNull();
	});

	it('without the pair it stands at the top, as before', async () => {
		sessionStorage.setItem('agent.conversation', 'k1');
		vi.mocked(api.conversation).mockResolvedValue(talk as never);
		vi.mocked(api.changesets).mockResolvedValue([cs('cs1')]);
		render(Page);
		await screen.findByText('پیشنهاد دادم.');
		expect(screen.getByRole('heading', { name: AGENT.pending })).toBeInTheDocument();
		expect(reply()).not.toContainElement(card('cs1'));
	});

	it('one that is no longer open says what became of it', async () => {
		keep({ '0': 'cs1' });
		vi.mocked(api.changeset).mockResolvedValue(cs('cs1', 'approved'));
		render(Page);
		await waitFor(() => expect(reply()).toHaveTextContent(AGENT.published));
		expect(api.changeset).toHaveBeenCalledWith('cs1');
		expect(screen.queryByRole('button', { name: AGENT.approve })).toBeNull();
	});

	it('on a narrow screen the preview opens in a sheet', async () => {
		await ask();
		// One control for one wish: the card's own link is not offered beside the button.
		expect(screen.queryByRole('link', { name: new RegExp(`^${AGENT.preview}`) })).toBeNull();
		expect(api.changesetPreview).not.toHaveBeenCalled();
		const press = screen.getByRole('button', { name: PAGE_CONVERSATION.openProposal });
		const approve = screen.getByRole('button', { name: AGENT.approve });
		// In the card, in the row with approve and refuse, approve first.
		expect(press.parentElement).toBe(approve.parentElement);
		expect(approve.compareDocumentPosition(press) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		await fireEvent.click(press);
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
		expect(screen.getByRole('link', { name: new RegExp(AGENT.previewTab) })).toHaveAttribute('href', expect.stringContaining('cs1'));
		await waitFor(() => expect(api.changesetPreview).toHaveBeenCalledWith('cs1', 'p1', expect.anything()));
	});

	it('on a wide screen the preview is beside the conversation, with no press', async () => {
		wide(true);
		await ask();
		await waitFor(() => expect(api.changesetPreview).toHaveBeenCalledWith('cs1', 'p1', expect.anything()));
		expect(screen.getByRole('heading', { name: PAGE_CONVERSATION.proposal })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: PAGE_CONVERSATION.openProposal })).toBeNull();
		expect(screen.queryByRole('link', { name: new RegExp(`^${AGENT.preview}`) })).toBeNull();
	});
});

describe('the guide while a conversation runs', () => {
	it('folds to one line once there is a message, opens on a press, and remembers nothing', async () => {
		localStorage.clear();
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'سلام!', changeset_id: null });
		render(Page);
		await screen.findByRole('textbox');
		expect(screen.getByRole('region', { name: GUIDE_UI.what })).toBeInTheDocument();
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'سلام' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(screen.queryByRole('region', { name: GUIDE_UI.what })).toBeNull());
		expect(localStorage.length).toBe(0);
		await fireEvent.click(screen.getByRole('button', { name: GUIDE_UI.what }));
		expect(screen.getByRole('region', { name: GUIDE_UI.what })).toBeInTheDocument();
	});
});

describe('records a reply proposed stand under it', () => {
	const item = (id: string, name: string, decides = true) => ({
		source: 'proposal',
		id,
		summary: `افزودن ${name}`,
		created_at: '2026-12-23T10:00:00Z',
		expires_at: null,
		href: '/inbox',
		approve: decides ? { command: 'proposal.decide', input: { id, approve: true } } : null,
		reject: decides ? { command: 'proposal.decide', input: { id, approve: false } } : null,
		detail: { command: 'shop_product.create', input: { data: { title: name } }, preview: { before: null, after: { title: name, price: 250000 } } }
	});

	beforeEach(() => {
		vi.mocked(modules).mockResolvedValue([
			{ name: 'shop', enabled: true, entities: [{ type: 'shop_product', label: 'محصول', title_field: 'title', schema: { properties: { title: { 'x-label': 'نام' }, price: { 'x-label': 'قیمت' } } } }] }
		] as never);
		vi.mocked(me).mockResolvedValue({ sub: 'u1', username: 'a', perms: ['*:*'] } as never);
		vi.mocked(inbox).mockResolvedValue({ items: [item('r1', 'قاب گوشی'), item('r2', 'شارژر')], failed: [] } as never);
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'دو محصول پیشنهاد دادم.', changeset_id: null, proposal_ids: ['r1', 'r2'] });
	});

	async function ask() {
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'اضافه کن' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await screen.findByRole('article', { name: 'افزودن قاب گوشی' });
	}
	const card = (name: string) => within(screen.getByRole('article', { name: `افزودن ${name}` }));

	it('one card each, inside the reply, with what would change and no approve-all', async () => {
		await ask();
		const reply = screen.getByText('دو محصول پیشنهاد دادم.').closest('li')!;
		expect(reply).toContainElement(screen.getByRole('article', { name: 'افزودن شارژر' }));
		expect(card('قاب گوشی').getAllByText(/قاب گوشی/).length).toBeGreaterThan(1);
		expect(screen.getAllByRole('button', { name: INBOX.approve })).toHaveLength(2);
		expect(JSON.parse(sessionStorage.getItem('agent.conversation.proposals')!).rows).toEqual({ '0': ['r1', 'r2'] });
	});

	it('approving runs the inbox call, says what happened and links to the record', async () => {
		vi.mocked(runCommand).mockResolvedValue({ id: 'r1', status: 'approved', result: { id: 'p9' } });
		await ask();
		await fireEvent.click(card('قاب گوشی').getByRole('button', { name: INBOX.approve }));
		expect(runCommand).toHaveBeenCalledWith('proposal.decide', { id: 'r1', approve: true });
		expect(await card('قاب گوشی').findByRole('status')).toHaveTextContent(AGENT.recorded);
		expect(card('قاب گوشی').getByRole('link', { name: AGENT.seeRecord })).toHaveAttribute('href', '/e/shop_product/p9');
		// The other one still waits for its own press.
		expect(card('شارژر').getByRole('button', { name: INBOX.approve })).toBeInTheDocument();
	});

	it('a refusal keeps what was proposed and asks what to change', async () => {
		vi.mocked(runCommand).mockResolvedValue({ id: 'r1', status: 'rejected' });
		await ask();
		await fireEvent.click(card('قاب گوشی').getByRole('button', { name: INBOX.reject }));
		expect(await card('قاب گوشی').findByRole('status')).toHaveTextContent(AGENT.refused);
		expect(card('قاب گوشی').getAllByText(/قاب گوشی/).length).toBeGreaterThan(1);
	});

	it('who may not approve reads who can, with no dead button', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [item('r1', 'قاب گوشی', false), item('r2', 'شارژر', false)], failed: [] } as never);
		await ask();
		expect(card('قاب گوشی').getByText(AGENT.whoApproves)).toBeInTheDocument();
		expect(card('قاب گوشی').queryByRole('button', { name: INBOX.approve })).toBeNull();
	});

	it('one that is not waiting any more says so and points to the inbox', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [], failed: [] } as never);
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'اضافه کن' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		expect(await screen.findAllByText(new RegExp(AGENT.notWaiting))).toHaveLength(2);
		expect(screen.getAllByRole('link', { name: INBOX.title })[0]).toHaveAttribute('href', '/inbox');
	});

	it('a full inbox list never says a proposal is not waiting', async () => {
		const others = Array.from({ length: 100 }, (_, n) => item(`o${n}`, `کالا ${n}`));
		vi.mocked(inbox).mockResolvedValue({ items: others, failed: [] } as never);
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'اضافه کن' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		expect(await screen.findAllByText(new RegExp(AGENT.notShown))).toHaveLength(2);
		expect(screen.queryByText(new RegExp(AGENT.notWaiting))).toBeNull();
	});
});

describe('a proposed record can be corrected and saved as one\'s own', () => {
	const info = {
		type: 'faq_item',
		label: 'پرسش',
		title_field: 'question',
		schema: {
			type: 'object',
			required: ['question', 'answer'],
			'x-order': ['question', 'answer', 'note'],
			properties: {
				question: { type: 'string', 'x-label': 'پرسش' },
				answer: { type: 'string', 'x-label': 'پاسخ' },
				note: { type: 'string', 'x-label': 'یادداشت' }
			}
		}
	};
	const before = { question: 'ساعت کار؟', answer: 'نه تا پنج', note: 'قدیمی' };
	const after = { ...before, answer: 'نه تا هفت' };
	const item = (decides = true) => ({
		source: 'proposal',
		id: 'r1',
		summary: 'تغییر پاسخ',
		created_at: '2026-12-23T10:00:00Z',
		expires_at: null,
		href: '/inbox',
		approve: decides ? { command: 'proposal.decide', input: { id: 'r1', approve: true } } : null,
		reject: decides ? { command: 'proposal.decide', input: { id: 'r1', approve: false } } : null,
		detail: { command: 'faq_item.update', input: { id: 'f1', version: 3, data: after }, preview: { before, after } }
	});

	beforeEach(() => {
		vi.mocked(modules).mockResolvedValue([{ id: 'faq', enabled: true, entities: [info] }] as never);
		vi.mocked(me).mockResolvedValue({ perms: ['*:*'] } as never);
		vi.mocked(inbox).mockResolvedValue({ items: [item()], failed: [] } as never);
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پیشنهاد دادم.', changeset_id: null, proposal_ids: ['r1'] });
		vi.mocked(updateEntity).mockResolvedValue({ version: 4 });
		vi.mocked(runCommand).mockResolvedValue({ id: 'r1', status: 'rejected' });
	});

	async function ask() {
		render(Page);
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'عوض کن' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		return within(await screen.findByRole('article', { name: 'تغییر پاسخ' }));
	}
	const press = (card: ReturnType<typeof within>, name: string) => fireEvent.click(card.getByRole('button', { name }));

	it('the changed field is open, the others are on screen in one folded list', async () => {
		const card = await ask();
		await press(card, AGENT.editRecord);
		const fold = card.getByText(AGENT.otherFields).closest('details')!;
		expect(fold.open).toBe(false);
		expect(fold).not.toContainElement(card.getByLabelText('پاسخ', { exact: false, selector: 'input' }));
		expect(within(fold).getByDisplayValue('ساعت کار؟')).toBeInTheDocument();
		expect(within(fold).getByDisplayValue('قدیمی')).toBeInTheDocument();
	});

	it('saves as the person at the proposed version, then rejects the old proposal', async () => {
		const card = await ask();
		await press(card, AGENT.editRecord);
		await fireEvent.input(card.getByDisplayValue('نه تا هفت'), { target: { value: 'نه تا شش' } });
		await press(card, PATTERNS.save);
		await waitFor(() => expect(runCommand).toHaveBeenCalledWith('proposal.decide', { id: 'r1', approve: false }));
		expect(updateEntity).toHaveBeenCalledWith('faq_item', 'f1', { ...after, answer: 'نه تا شش' }, 3);
		expect(vi.mocked(updateEntity).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(runCommand).mock.invocationCallOrder[0]);
		expect(await card.findByRole('status')).toHaveTextContent(AGENT.savedEdit);
		expect(card.getByRole('link', { name: AGENT.seeRecord })).toHaveAttribute('href', '/e/faq_item/f1');
		expect(card.queryByText(AGENT.oldWaits, { exact: false })).toBeNull();
		expect(createEntity).not.toHaveBeenCalled();
	});

	it('says the old one still waits when it cannot be rejected', async () => {
		vi.mocked(runCommand).mockRejectedValue(new Error('down'));
		const card = await ask();
		await press(card, AGENT.editRecord);
		await press(card, PATTERNS.save);
		expect(await card.findByText(AGENT.oldWaits, { exact: false })).toBeInTheDocument();
		expect(card.getByRole('link', { name: INBOX.title })).toHaveAttribute('href', '/inbox');
	});

	it('who may write but not decide gets the form, and is told the old one waits', async () => {
		vi.mocked(inbox).mockResolvedValue({ items: [item(false)], failed: [] } as never);
		const card = await ask();
		expect(card.getByText(AGENT.whoApproves)).toBeInTheDocument();
		await press(card, AGENT.editRecord);
		await press(card, PATTERNS.save);
		expect(await card.findByText(AGENT.oldWaits, { exact: false })).toBeInTheDocument();
		expect(runCommand).not.toHaveBeenCalled();
	});

	it('a record that changed is refused and shown as it is now', async () => {
		vi.mocked(updateEntity).mockRejectedValue(new Problem({ status: 409, title: 'Conflict', detail: '', code: 'entity.conflict' }));
		vi.mocked(getEntity).mockResolvedValue({ id: 'f1', version: 5, data: { ...before, answer: 'ده تا دو' } } as never);
		const card = await ask();
		await press(card, AGENT.editRecord);
		await press(card, PATTERNS.save);
		await fireEvent.click(await card.findByRole('button', { name: PATTERNS.reload }));
		expect(await card.findByDisplayValue('ده تا دو')).toBeInTheDocument();
		expect(card.getByText(AGENT.recordChanged)).toBeInTheDocument();
		expect(card.getByRole('button', { name: PATTERNS.save })).toBeDisabled();
		expect(updateEntity).toHaveBeenCalledTimes(1);
		expect(runCommand).not.toHaveBeenCalled();
	});

	it('no form without write permission on the type', async () => {
		vi.mocked(me).mockResolvedValue({ perms: ['agent:chat', 'proposal:read', 'proposal:decide'] } as never);
		const card = await ask();
		expect(card.getByRole('button', { name: INBOX.approve })).toBeInTheDocument();
		expect(card.queryByRole('button', { name: AGENT.editRecord })).toBeNull();
	});
});

describe('earlier conversations', () => {
	const list = [
		{ id: 'k2', title: 'ساعت کار را عوض کن', updated_at: '2026-12-22T09:00:00Z' },
		{ id: 'k1', title: '', updated_at: '2026-12-20T09:00:00Z' }
	];
	async function openList() {
		render(Page);
		await screen.findByRole('textbox');
		await fireEvent.click(screen.getByRole('button', { name: AGENT.past }));
		return within(await screen.findByRole('dialog'));
	}

	it('lists what was typed, and a plain name where nothing was', async () => {
		vi.mocked(api.conversations).mockResolvedValue({ conversations: list });
		const sheet = await openList();
		expect(await sheet.findByText('ساعت کار را عوض کن')).toBeInTheDocument();
		expect(sheet.getByText(AGENT.untitled)).toBeInTheDocument();
		expect(sheet.getByText(AGENT.pastKept)).toBeInTheDocument();
	});

	it('choosing one shows it, closes the list and carries on in it', async () => {
		vi.mocked(api.conversations).mockResolvedValue({ conversations: list });
		vi.mocked(api.conversation).mockResolvedValue({ messages: [{ role: 'user', content: 'ساعت کار را عوض کن' }, { role: 'assistant', content: 'پیشنهاد دادم.' }] });
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k2', reply: 'باشد.', changeset_id: null });
		const sheet = await openList();
		await fireEvent.click(await sheet.findByRole('button', { name: /ساعت کار/ }));
		expect(await screen.findByText('پیشنهاد دادم.')).toBeInTheDocument();
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(sessionStorage.getItem('agent.conversation')).toBe('k2');
		const box = await screen.findByRole('textbox');
		await fireEvent.input(box, { target: { value: 'ممنون' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(api.chat).toHaveBeenCalled());
		expect(vi.mocked(api.chat).mock.calls[0][1]).toBe('k2');
	});

	it('says so when there is none, and offers a retry when the list fails', async () => {
		vi.mocked(api.conversations).mockRejectedValueOnce(new Error('down')).mockResolvedValue({ conversations: [] });
		const sheet = await openList();
		await fireEvent.click(await sheet.findByRole('button', { name: KIT.retry }));
		expect(await sheet.findByText(AGENT.noPast)).toBeInTheDocument();
	});
});

