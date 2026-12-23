import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/agent'), params: {} } }));
vi.mock('$lib/api/agent', async (orig) => {
	const real = await orig<typeof import('$lib/api/agent')>();
	return { ...real, chat: vi.fn(), conversation: vi.fn(), changesets: vi.fn(), changeset: vi.fn(), changesetPreview: vi.fn() };
});

import * as api from '$lib/api/agent';
import { Problem } from '$lib/api';
import { AGENT, AGENT_EXAMPLES } from '$lib/messages/agent';
import { PAGE_CONVERSATION } from '$lib/messages/pageConversation';
import { GUIDE_UI } from '$lib/messages/guides';
import Page from './+page.svelte';

beforeEach(() => {
	vi.resetAllMocks();
	sessionStorage.clear();
	vi.mocked(api.changesets).mockResolvedValue([]);
});

describe('agent page', () => {
	it('sends on Enter, not on Shift+Enter', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'سلام!', changeset_id: null });
		render(Page);
		const box = screen.getByRole('textbox');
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
		const box = screen.getByRole('textbox');
		await fireEvent.input(box, { target: { value: 'بازدید' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(api.chat).toHaveBeenCalledWith('بازدید', null, null, { views: true }));
		await screen.findByText('نما را گذاشتم.');
		expect(await screen.findByRole('region', { name: AGENT.viewLabel })).toBeInTheDocument();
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
		const box = screen.getByRole('textbox');
		await fireEvent.input(box, { target: { value: 'پرسش' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await screen.findAllByText('تغییر cs1');
	}

	it('a new proposal is inside its reply, and only the two ids and a position are kept', async () => {
		await ask();
		expect(reply()).toContainElement(card('cs1'));
		expect(screen.getAllByText('تغییر cs1')).toHaveLength(1);
		expect(JSON.parse(sessionStorage.getItem('agent.conversation.proposals')!)).toEqual({ conversation: 'k1', at: { '0': 'cs1' } });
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
		expect(screen.getByRole('region', { name: GUIDE_UI.what })).toBeInTheDocument();
		const box = screen.getByRole('textbox');
		await fireEvent.input(box, { target: { value: 'سلام' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		await waitFor(() => expect(screen.queryByRole('region', { name: GUIDE_UI.what })).toBeNull());
		expect(localStorage.length).toBe(0);
		await fireEvent.click(screen.getByRole('button', { name: GUIDE_UI.what }));
		expect(screen.getByRole('region', { name: GUIDE_UI.what })).toBeInTheDocument();
	});
});

