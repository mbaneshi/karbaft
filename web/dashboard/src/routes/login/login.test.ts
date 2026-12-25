import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return { ...real, login: vi.fn(), requestCode: vi.fn(), verifyCode: vi.fn(), signInMethods: vi.fn() };
});

import * as api from '$lib/api/auth';
import { Problem } from '$lib/api';
import { LOGIN } from '$lib/messages/login';
import Page from './+page.svelte';

const field = (t: string) => new RegExp(`^${t}`);
const problem = (code: string, status = 400, left?: number) =>
	new Problem({ status, title: 'x', detail: 'x', code, left });

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.requestCode).mockResolvedValue({ sent: true, resend_after: 60, ttl: 300 });
	vi.mocked(api.signInMethods).mockResolvedValue({ code: true });
	Object.defineProperty(window, 'location', { value: { reload: vi.fn() }, writable: true });
});

async function askCode(phone: string) {
	await fireEvent.input(screen.getByLabelText(field(LOGIN.phone)), { target: { value: phone } });
	await fireEvent.click(screen.getByRole('button', { name: LOGIN.sendCode }));
}

async function typeCode(code: string) {
	await fireEvent.input(await screen.findByLabelText(field(LOGIN.code)), { target: { value: code } });
	await fireEvent.click(screen.getByRole('button', { name: LOGIN.submit }));
}

describe('login page', () => {
	it('says whom to ask for a forgotten password, on both tabs', async () => {
		render(Page);
		expect(screen.getByText(LOGIN.forgot)).toBeTruthy();
		await fireEvent.click(screen.getByRole('tab', { name: LOGIN.passwordTab }));
		expect(screen.getByText(LOGIN.forgot)).toBeTruthy();
	});

	it('opens on the SMS code tab, password second', () => {
		render(Page);
		const tabs = screen.getAllByRole('tab');
		expect(tabs.map((t) => t.textContent?.trim())).toEqual([LOGIN.codeTab, LOGIN.passwordTab]);
		expect(tabs[0]).toHaveAttribute('aria-selected', 'true');
		expect(screen.getByLabelText(field(LOGIN.phone))).toBeInTheDocument();
	});

	it('opens on the password tab where the site cannot send a code', async () => {
		vi.mocked(api.signInMethods).mockResolvedValue({ code: false });
		render(Page);
		await waitFor(() => expect(screen.getByRole('tab', { name: LOGIN.passwordTab })).toHaveAttribute('aria-selected', 'true'));
		expect(await screen.findByLabelText(field(LOGIN.username))).toBeInTheDocument();
		// The code tab is still there and says why it will not work.
		await fireEvent.click(screen.getByRole('tab', { name: LOGIN.codeTab }));
		expect(await screen.findByTestId('no-code')).toHaveTextContent(LOGIN.codeUnavailable);
	});

	it('stays on the code tab when the site can send one, and when the question fails', async () => {
		render(Page);
		await waitFor(() => expect(api.signInMethods).toHaveBeenCalled());
		expect(screen.getByRole('tab', { name: LOGIN.codeTab })).toHaveAttribute('aria-selected', 'true');
		expect(screen.queryByTestId('no-code')).toBeNull();
		vi.mocked(api.signInMethods).mockRejectedValue(problem('not_found', 404));
		render(Page);
		await waitFor(() => expect(api.signInMethods).toHaveBeenCalledTimes(2));
		expect(screen.getAllByRole('tab', { name: LOGIN.codeTab }).every((t) => t.getAttribute('aria-selected') === 'true')).toBe(true);
	});

	it('does not move someone who has already typed a number', async () => {
		let answer: (m: { code: boolean }) => void = () => {};
		vi.mocked(api.signInMethods).mockReturnValue(new Promise((r) => (answer = r)));
		render(Page);
		await fireEvent.input(screen.getByLabelText(field(LOGIN.phone)), { target: { value: '0912' } });
		answer({ code: false });
		expect(await screen.findByTestId('no-code')).toBeInTheDocument();
		expect(screen.getByRole('tab', { name: LOGIN.codeTab })).toHaveAttribute('aria-selected', 'true');
	});

	it('sends a code to a number typed in Persian digits and signs in', async () => {
		vi.mocked(api.verifyCode).mockResolvedValue(undefined);
		render(Page);
		await askCode('۰۹۱۲ ۱۲۳ ۴۵۶۷');
		expect(api.requestCode).toHaveBeenCalledWith('09121234567');
		expect(await screen.findByText(LOGIN.codeSent)).toBeInTheDocument();
		await typeCode('۱۲۳۴۵۶');
		await waitFor(() => expect(api.verifyCode).toHaveBeenCalledWith('09121234567', '123456', undefined));
	});

	it('sends a number from another country as it was typed, and says so when the site refuses it', async () => {
		render(Page);
		await askCode('+351 912 345 678');
		await waitFor(() => expect(api.requestCode).toHaveBeenLastCalledWith('+351912345678'));
		cleanup();
		vi.mocked(api.requestCode).mockRejectedValueOnce(problem('auth.invalid_phone', 422));
		render(Page);
		await askCode('02112345678');
		expect(await screen.findByText(LOGIN.badPhone)).toBeInTheDocument();
	});

	it('waits 60 seconds before offering to send again', async () => {
		vi.useFakeTimers();
		try {
			render(Page);
			await askCode('09121234567');
			const again = await screen.findByRole('button', { name: new RegExp(LOGIN.resend) });
			expect(again).toBeDisabled();
			await vi.advanceTimersByTimeAsync(61_000);
			expect(screen.getByRole('button', { name: LOGIN.resend })).toBeEnabled();
		} finally {
			vi.useRealTimers();
		}
	});

	it('says how many tries are left after a wrong code', async () => {
		vi.mocked(api.verifyCode).mockRejectedValue(problem('auth.code_wrong', 400, 3));
		render(Page);
		await askCode('09121234567');
		await typeCode('000000');
		expect(await screen.findByRole('alert')).toHaveTextContent(LOGIN.wrongCode(3));
	});

	it('asks an operator for the password too', async () => {
		vi.mocked(api.verifyCode)
			.mockRejectedValueOnce(problem('auth.password_required', 401))
			.mockResolvedValueOnce(undefined);
		render(Page);
		await askCode('09121234567');
		await typeCode('123456');
		const pw = await screen.findByLabelText(field(LOGIN.password), { selector: '#code-password' });
		await fireEvent.input(pw, { target: { value: 'op-pass-1' } });
		await fireEvent.click(screen.getByRole('button', { name: LOGIN.submit }));
		await waitFor(() => expect(api.verifyCode).toHaveBeenLastCalledWith('09121234567', '123456', 'op-pass-1'));
	});

	it('refuses a number that is not a mobile before calling the server', async () => {
		render(Page);
		await askCode('021 1234');
		expect(api.requestCode).not.toHaveBeenCalled();
		expect(screen.getByRole('alert')).toHaveTextContent(LOGIN.badPhone);
	});

	it('still signs in with a password on the second tab', async () => {
		vi.mocked(api.login).mockResolvedValue(undefined);
		render(Page);
		await fireEvent.click(screen.getByRole('tab', { name: LOGIN.passwordTab }));
		await fireEvent.input(await screen.findByLabelText(field(LOGIN.username)), { target: { value: 'owner' } });
		await fireEvent.input(screen.getByLabelText(field(LOGIN.password), { selector: 'input' }), { target: { value: 'pass-1234' } });
		await fireEvent.click(screen.getByRole('button', { name: LOGIN.submit }));
		await waitFor(() => expect(api.login).toHaveBeenCalledWith('owner', 'pass-1234'));
	});
});
