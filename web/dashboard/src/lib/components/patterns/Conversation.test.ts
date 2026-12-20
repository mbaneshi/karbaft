import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/agent', async (orig) => ({ ...(await orig<typeof import('$lib/api/agent')>()), chat: vi.fn(), conversation: vi.fn() }));

import * as api from '$lib/api/agent';
import { Problem } from '$lib/api';
import Conversation from './Conversation.svelte';
import { entry } from './Conversation.catalog';

beforeEach(() => {
	vi.resetAllMocks();
	sessionStorage.clear();
});

async function say(text: string) {
	const box = screen.getByRole('textbox', { name: 'پیام شما' });
	await fireEvent.input(box, { target: { value: text } });
	await fireEvent.keyDown(box, { key: 'Enter' });
}

describe('conversation pattern', () => {
	it('sends the context with each turn and hands a proposal to the screen', async () => {
		vi.mocked(api.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پیشنهاد دادم.', changeset_id: 'cs1' });
		const onproposal = vi.fn();
		render(Conversation, { props: { idPrefix: 't', context: { type: 'page', id: 'p1' }, onproposal } });
		await say('تیتر را عوض کن');
		await waitFor(() => expect(onproposal).toHaveBeenCalledWith('cs1'));
		expect(api.chat).toHaveBeenCalledWith('تیتر را عوض کن', null, { type: 'page', id: 'p1' });
		expect(screen.getByText('پیشنهاد دادم.')).toBeInTheDocument();
		// No storage key: nothing is remembered.
		expect(sessionStorage.length).toBe(0);
	});

	it('shows the Persian message for a refused turn and keeps what was written', async () => {
		vi.mocked(api.chat).mockRejectedValue(new Problem({ status: 503, title: 'x', detail: 'x', code: 'agent.unavailable' }));
		render(Conversation, { idPrefix: 't' });
		await say('سلام');
		await screen.findByText('سلام');
		const msg = entry.operations!.errors.find((e) => e.code === 'agent.unavailable')!.message;
		expect(await screen.findByText(msg)).toBeInTheDocument();
	});

	it('the panel variant scrolls its messages inside the panel', () => {
		const { container } = render(Conversation, { idPrefix: 't', variant: 'panel', initial: [{ role: 'user', content: 'الف' }] });
		expect(container.querySelector('section.conversation.panel')).toBeTruthy();
	});

	it('lists a Persian message for every error code it can show', () => {
		for (const e of entry.operations!.errors) expect(e.message, e.code).toMatch(/[؀-ۿ]/);
	});
});
