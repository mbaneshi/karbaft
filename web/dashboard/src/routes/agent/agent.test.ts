import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/agent', async (orig) => {
	const real = await orig<typeof import('$lib/api/agent')>();
	return { ...real, chat: vi.fn(), conversation: vi.fn(), changesets: vi.fn(), changeset: vi.fn() };
});

import * as api from '$lib/api/agent';
import { Problem } from '$lib/api';
import { AGENT, AGENT_EXAMPLES } from '$lib/messages/agent';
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
