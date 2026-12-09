import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return { ...real, changePassword: vi.fn(), revokeSessions: vi.fn() };
});

vi.mock('$lib/api/bot', () => ({ issueLinkCode: vi.fn(), botLinks: vi.fn(), revokeBotLink: vi.fn() }));

import * as api from '$lib/api/auth';
import * as bot from '$lib/api/bot';
import { Problem } from '$lib/api';
import { ACCOUNT } from '$lib/messages/account';
import Page from './+page.svelte';

/** A kit field's label (a required field adds a marker after the text). */
const field = (t: string) => new RegExp(`^${t.replace(/[()]/g, '\\$&')}`);

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(bot.botLinks).mockResolvedValue({ links: [] });
});

async function fill(current: string, next: string, confirm: string) {
	await fireEvent.input(screen.getByLabelText(field(ACCOUNT.current)), { target: { value: current } });
	await fireEvent.input(screen.getByLabelText(field(ACCOUNT.next)), { target: { value: next } });
	await fireEvent.input(screen.getByLabelText(field(ACCOUNT.confirm)), { target: { value: confirm } });
	await fireEvent.submit(screen.getByRole('button', { name: ACCOUNT.save }).closest('form')!);
}

describe('account page', () => {
	it('changes the password and says other devices were signed out', async () => {
		vi.mocked(api.changePassword).mockResolvedValue(undefined);
		render(Page);
		await fill('old-pass-1', 'new-pass-1', 'new-pass-1');
		await waitFor(() => expect(api.changePassword).toHaveBeenCalledWith('old-pass-1', 'new-pass-1'));
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(ACCOUNT.saved));
	});

	it('does not send when the two new passwords differ', async () => {
		render(Page);
		await fill('old-pass-1', 'new-pass-1', 'new-pass-2');
		expect(api.changePassword).not.toHaveBeenCalled();
		expect(screen.getByRole('alert')).toHaveTextContent(ACCOUNT.mismatch);
	});

	it('shows the server reason for a wrong current password', async () => {
		vi.mocked(api.changePassword).mockRejectedValue(
			new Problem({ status: 403, title: 'Forbidden', detail: 'x', code: 'auth.wrong_password' })
		);
		render(Page);
		await fill('bad-pass-1', 'new-pass-1', 'new-pass-1');
		await waitFor(() =>
			expect(screen.getByRole('alert')).toHaveTextContent('گذرواژه‌ی فعلی درست نیست.')
		);
	});

	it('signs out other devices and reports how many', async () => {
		vi.mocked(api.revokeSessions).mockResolvedValue({ revoked: 2 });
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.revoke }));
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(ACCOUNT.revoked(2)));
	});

	it('account shows a link code once and then the link row', async () => {
		const soon = new Date(Date.now() + 600_000).toISOString();
		vi.mocked(bot.issueLinkCode).mockResolvedValue({ code: 'site-123456', expires_at: soon });
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.chatIssue }));
		expect(await screen.findByText('site-123456')).toBeInTheDocument();
		expect(screen.getByText(/مهلت باقی‌مانده/)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: ACCOUNT.chatCopy })).toBeInTheDocument();
		// A later redeem: refreshing shows the link row; the code is shown only once.
		vi.mocked(bot.botLinks).mockResolvedValue({
			links: [{ id: 7, created_at: '2026-12-09T10:00:00Z', expires_at: '2027-01-08T10:00:00Z', last_used_at: null }]
		});
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.chatRefresh }));
		expect(await screen.findByText(ACCOUNT.chatNever)).toBeInTheDocument();
		expect(screen.getByRole('button', { name: new RegExp(`^${ACCOUNT.chatUnlink}`) })).toBeInTheDocument();
	});

	it('revoking a link calls DELETE and removes the row', async () => {
		vi.mocked(bot.botLinks).mockResolvedValue({
			links: [{ id: 7, created_at: '2026-12-09T10:00:00Z', expires_at: '2027-01-08T10:00:00Z', last_used_at: '2026-12-09T11:00:00Z' }]
		});
		vi.mocked(bot.revokeBotLink).mockResolvedValue(undefined);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: new RegExp(`^${ACCOUNT.chatUnlink}`) }));
		await waitFor(() => expect(bot.revokeBotLink).toHaveBeenCalledWith(7));
		await waitFor(() => expect(screen.queryByRole('button', { name: new RegExp(`^${ACCOUNT.chatUnlink}`) })).not.toBeInTheDocument());
		expect(screen.getByText(ACCOUNT.chatNoLinks)).toBeInTheDocument();
	});

	it('hides the code and the copy button once it expires', async () => {
		vi.useFakeTimers({ shouldAdvanceTime: true });
		try {
			vi.mocked(bot.issueLinkCode).mockResolvedValue({ code: 'site-654321', expires_at: new Date(Date.now() + 3000).toISOString() });
			render(Page);
			await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.chatIssue }));
			expect(await screen.findByText('site-654321')).toBeInTheDocument();
			await vi.advanceTimersByTimeAsync(4000);
			await waitFor(() => expect(screen.getByText(ACCOUNT.chatExpired)).toBeInTheDocument());
			expect(screen.queryByText('site-654321')).not.toBeInTheDocument();
			expect(screen.queryByRole('button', { name: ACCOUNT.chatCopy })).not.toBeInTheDocument();
		} finally {
			vi.useRealTimers();
		}
	});

	it('tells the user to copy by hand when the clipboard is unavailable', async () => {
		vi.mocked(bot.issueLinkCode).mockResolvedValue({ code: 'site-111111', expires_at: new Date(Date.now() + 600_000).toISOString() });
		Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true });
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.chatIssue }));
		await fireEvent.click(await screen.findByRole('button', { name: ACCOUNT.chatCopy }));
		expect(await screen.findByText(ACCOUNT.chatCopyFailed)).toBeInTheDocument();
	});
});
