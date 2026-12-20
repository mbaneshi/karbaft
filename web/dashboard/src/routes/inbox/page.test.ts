import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/inbox', () => ({ inbox: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { inbox, type InboxItem } from '$lib/api/inbox';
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
	detail: {}
};

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(inbox).mockResolvedValue({ items: [item], failed: [] });
});

describe('the inbox page', () => {
	it('a_refusal_shows_its_message_on_the_card_and_reloads', async () => {
		const p = new Problem({ status: 409, title: 'x', detail: 'x', code: 'approval.decided' });
		vi.mocked(runCommand).mockRejectedValue(p);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: INBOX.actionLabel(INBOX.approve, item.summary) }));
		expect(await screen.findByRole('alert')).toHaveTextContent(problemMessage(p));
		await waitFor(() => expect(inbox).toHaveBeenCalledTimes(2));
	});

	it('both_buttons_are_disabled_while_a_decision_is_in_flight', async () => {
		let release: (v: unknown) => void = () => undefined;
		vi.mocked(runCommand).mockReturnValue(new Promise((r) => (release = r)));
		render(Page);
		const ok = await screen.findByRole('button', { name: INBOX.actionLabel(INBOX.approve, item.summary) });
		const no = screen.getByRole('button', { name: INBOX.actionLabel(INBOX.reject, item.summary) });
		await fireEvent.click(ok);
		await waitFor(() => expect(ok).toBeDisabled());
		expect(no).toBeDisabled();
		release({});
		await waitFor(() => expect(ok).not.toBeDisabled());
	});
});
