import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/endUsers', async (orig) => {
	const real = await orig<typeof import('$lib/api/endUsers')>();
	return { ...real, endUsers: vi.fn(), eraseEndUser: vi.fn() };
});
vi.mock('$lib/api/site', async (orig) => {
	const real = await orig<typeof import('$lib/api/site')>();
	return { ...real, siteInfo: vi.fn() };
});
vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return { ...real, me: vi.fn() };
});

import * as api from '$lib/api/endUsers';
import * as auth from '$lib/api/auth';
import * as site from '$lib/api/site';
import type { Row } from '$lib/api/daftar';
import { END_USERS } from '$lib/messages/end-users';
import Page from './+page.svelte';
import { phrase } from '$lib/phrase';

function row(id: string): Row {
	return {
		key: id,
		version: null,
		cells: {
			id: { state: 'value', value: id },
			phone: { state: 'masked' },
			created_at: { state: 'value', value: '2026-12-07T10:00:00.000Z' },
			last_seen_at: { state: 'value', value: '2026-12-08T10:00:00.000Z' },
			sessions: { state: 'value', value: 1 }
		}
	};
}

const page = (rows: Row[], total = rows.length, sign_in = { enabled: true, sms: true }) => ({
	columns: ['id', 'phone', 'created_at', 'last_seen_at', 'sessions'],
	rows,
	next: null,
	total,
	sign_in
});

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'owner', perms: ['*:*'] } as auth.Me);
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'سایت', operator_name: 'گردانندهٔ آزمایشی', bale_bot: true });
});

describe('end users page', () => {
	it('lists end users with the phone masked and a total', async () => {
		vi.mocked(api.endUsers).mockResolvedValue(page([row('a'), row('b')]));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('total')).toHaveTextContent(phrase(END_USERS.total, { n: 2 })));
		expect(await screen.findByText('a')).toBeInTheDocument();
		expect(document.body.textContent).not.toMatch(/09\d{9}/);
		expect(document.body.textContent).toContain('۱۴۰۵');
	});

	it('shows an empty state that links to the sign-in page', async () => {
		vi.mocked(api.endUsers).mockResolvedValue(page([]));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(END_USERS.empty));
		expect(screen.getByRole('link', { name: END_USERS.signInLink })).toHaveAttribute('href', '/u/sign-in');
	});

	it('says sign-in is off, and who switches it on', async () => {
		vi.mocked(api.endUsers).mockResolvedValue(page([], 0, { enabled: false, sms: false }));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(END_USERS.offTitle));
		await waitFor(() => expect(screen.getByTestId('how')).toHaveTextContent('گردانندهٔ آزمایشی'));
		expect(screen.queryByRole('link', { name: END_USERS.signInLink })).not.toBeInTheDocument();
	});

	it('says no SMS provider is connected', async () => {
		vi.mocked(api.endUsers).mockResolvedValue(page([], 0, { enabled: true, sms: false }));
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(END_USERS.noSmsTitle));
		expect(screen.getByTestId('how')).toHaveTextContent(phrase(END_USERS.howToConnect, { operator: END_USERS.operatorFallback }).slice(0, 20));
	});

	it('finds by the last four digits, shows them masked and offers no erase', async () => {
		vi.mocked(api.endUsers)
			.mockResolvedValueOnce(page([row('a'), row('b')]))
			.mockResolvedValueOnce(page([row('b')], 2));
		render(Page);
		await screen.findByText('a');
		await fireEvent.input(screen.getByLabelText(END_USERS.search), { target: { value: '۴۵۶۷' } });
		await fireEvent.click(screen.getByRole('button', { name: END_USERS.find }));
		await waitFor(() => expect(api.endUsers).toHaveBeenLastCalledWith(expect.objectContaining({ phone: '۴۵۶۷' })));
		await waitFor(() => expect(screen.getByTestId('last4-note')).toHaveTextContent(phrase(END_USERS.last4Note, { n: 1 })));
		expect(document.body.textContent).toContain('۰۹*****۴۵۶۷');
		expect(screen.queryByRole('button', { name: END_USERS.erase })).not.toBeInTheDocument();
	});

	it('finds one number and erases that account after confirming', async () => {
		vi.mocked(api.endUsers)
			.mockResolvedValueOnce(page([row('a'), row('b')]))
			.mockResolvedValueOnce(page([row('b')], 2))
			.mockResolvedValueOnce(page([], 1));
		vi.mocked(api.eraseEndUser).mockResolvedValue({ erased: true });
		render(Page);
		await screen.findByText('a');
		await fireEvent.input(screen.getByLabelText(END_USERS.search), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByRole('button', { name: END_USERS.find }));
		await waitFor(() => expect(api.endUsers).toHaveBeenLastCalledWith(expect.objectContaining({ phone: '09121234567' })));
		await fireEvent.click(await screen.findByRole('button', { name: END_USERS.erase }));
		await fireEvent.click(await screen.findByRole('button', { name: END_USERS.eraseConfirm }));
		await waitFor(() => expect(api.eraseEndUser).toHaveBeenCalledWith('b'));
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(END_USERS.notFound));
	});

	it('offers no erase without the permission', async () => {
		vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'viewer', perms: ['end_user:read'] } as auth.Me);
		vi.mocked(api.endUsers).mockResolvedValue(page([row('b')]));
		render(Page);
		await fireEvent.input(screen.getByLabelText(END_USERS.search), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByRole('button', { name: END_USERS.find }));
		await waitFor(() => expect(api.endUsers).toHaveBeenCalledTimes(2));
		await screen.findByText('b');
		expect(screen.queryByRole('button', { name: END_USERS.erase })).not.toBeInTheDocument();
	});
});
