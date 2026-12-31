import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return {
		...real,
		changePassword: vi.fn(),
		revokeSessions: vi.fn(),
		me: vi.fn(),
		requestPhoneCode: vi.fn(),
		requestCurrentPhoneCode: vi.fn(),
		verifyPhone: vi.fn()
	};
});

vi.mock('$lib/api/bot', () => ({ issueLinkCode: vi.fn(), botLinks: vi.fn(), revokeBotLink: vi.fn() }));

import * as api from '$lib/api/auth';
import * as bot from '$lib/api/bot';
import { Problem } from '$lib/api';
import { ACCOUNT } from '$lib/messages/account';
import { phrase } from '$lib/phrase';
import Page from './+page.svelte';

/** A kit field's label (a required field adds a marker after the text). */
const field = (t: string) => new RegExp(`^${t.replace(/[()]/g, '\\$&')}`);

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(bot.botLinks).mockResolvedValue({ links: [] });
	vi.mocked(api.me).mockResolvedValue({ sub: 'u', username: 'owner', perms: [], phone: null });
});

async function fill(current: string, next: string, confirm: string) {
	await fireEvent.input(screen.getByLabelText(field(ACCOUNT.current), { selector: '#current' }), { target: { value: current } });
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
			expect(screen.getByRole('alert')).toHaveTextContent('رمز عبور فعلی درست نیست.')
		);
	});

	it('signs out other devices and reports how many', async () => {
		vi.mocked(api.revokeSessions).mockResolvedValue({ revoked: 2 });
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.revoke }));
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(phrase(ACCOUNT.revoked, { n: 2 })));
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

	it('adds a phone with a code sent to it (#192)', async () => {
		vi.mocked(api.requestPhoneCode).mockResolvedValue({ sent: true, resend_after: 60, ttl: 300 });
		vi.mocked(api.verifyPhone).mockResolvedValue(undefined);
		render(Page);
		expect(await screen.findByText(ACCOUNT.phoneNone)).toBeInTheDocument();
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phoneNew)), { target: { value: '۰۹۱۲۱۲۳۴۵۶۷' } });
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phonePassword), { selector: '#phone-password' }), { target: { value: 'my-pass-1' } });
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.phoneSend }));
		await waitFor(() => expect(api.requestPhoneCode).toHaveBeenCalledWith('09121234567', { password: 'my-pass-1' }));
		vi.mocked(api.me).mockResolvedValue({ sub: 'u', username: 'owner', perms: [], phone: '•••4567' });
		await fireEvent.input(await screen.findByLabelText(field(ACCOUNT.phoneCode)), { target: { value: '۱۲۳۴۵۶' } });
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.phoneVerify }));
		await waitFor(() => expect(api.verifyPhone).toHaveBeenCalledWith('09121234567', '123456'));
		expect(await screen.findByText(ACCOUNT.phoneDone)).toBeInTheDocument();
		expect(await screen.findByText(phrase(ACCOUNT.phoneCurrent, { number: '•••4567' }))).toBeInTheDocument();
	});

	it('changes the number with a code from the current one', async () => {
		vi.mocked(api.me).mockResolvedValue({ sub: 'u', username: 'owner', perms: [], phone: '•••4567' });
		vi.mocked(api.requestCurrentPhoneCode).mockResolvedValue({ sent: true, resend_after: 60, ttl: 300 });
		vi.mocked(api.requestPhoneCode).mockResolvedValue({ sent: true, resend_after: 60, ttl: 300 });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: ACCOUNT.phoneCurrentSend }));
		await waitFor(() => expect(api.requestCurrentPhoneCode).toHaveBeenCalled());
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phoneNew)), { target: { value: '09351112233' } });
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phoneCurrentCode)), { target: { value: '۱۲۳۴۵۶' } });
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.phoneSend }));
		await waitFor(() => expect(api.requestPhoneCode).toHaveBeenCalledWith('09351112233', { current_code: '123456' }));
	});

	it('says when the number belongs to someone else', async () => {
		vi.mocked(api.requestPhoneCode).mockRejectedValue(
			new Problem({ status: 409, title: 'Conflict', detail: 'x', code: 'auth.phone_taken' })
		);
		render(Page);
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phoneNew)), { target: { value: '09121234567' } });
		await fireEvent.input(screen.getByLabelText(field(ACCOUNT.phonePassword), { selector: '#phone-password' }), { target: { value: 'my-pass-1' } });
		await fireEvent.click(screen.getByRole('button', { name: ACCOUNT.phoneSend }));
		expect(await screen.findByText('این شماره برای کاربر دیگری ثبت شده است.')).toBeInTheDocument();
	});
});
