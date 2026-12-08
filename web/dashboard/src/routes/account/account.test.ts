import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return { ...real, changePassword: vi.fn(), revokeSessions: vi.fn() };
});

import * as api from '$lib/api/auth';
import { Problem } from '$lib/api';
import { ACCOUNT } from '$lib/messages/account';
import Page from './+page.svelte';

/** A kit field's label (a required field adds a marker after the text). */
const field = (t: string) => new RegExp(`^${t.replace(/[()]/g, '\\$&')}`);

beforeEach(() => vi.resetAllMocks());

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
});
