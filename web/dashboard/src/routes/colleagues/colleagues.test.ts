import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/colleagues', async (orig) => {
	const real = await orig<typeof import('$lib/api/colleagues')>();
	return { ...real, colleagues: vi.fn(), addColleague: vi.fn(), alertsOf: vi.fn(), switchOff: vi.fn(), switchOn: vi.fn() };
});
vi.mock('$lib/api/auth', async (orig) => {
	const real = await orig<typeof import('$lib/api/auth')>();
	return { ...real, me: vi.fn() };
});

import * as auth from '$lib/api/auth';
import * as api from '$lib/api/colleagues';
import { COLLEAGUES as T } from '$lib/messages/colleagues';
import { phrase } from '$lib/phrase';
import Page from './+page.svelte';

const person = (id: string, role: string, active = true) => ({ id, username: id, phone: null, role, active });

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u', username: 'owner', perms: ['*:*'] } as auth.Me);
	vi.mocked(api.colleagues).mockResolvedValue([person('owner', 'admin'), person('monshi', 'secretary')]);
});

describe('colleagues', () => {
	it('offers nothing on your own row', async () => {
		render(Page);
		const rows = await screen.findAllByTestId('person');
		await waitFor(() => expect(within(rows[0]).queryAllByRole('button')).toHaveLength(0));
		expect(within(rows[1]).getByRole('button', { name: T.switchOff })).toBeTruthy();
	});

	it('adds a secretary unless told otherwise, and shows the link once', async () => {
		vi.mocked(api.addColleague).mockResolvedValue({ id: 'n', token: 'tok' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: T.add }));
		await fireEvent.input(screen.getByLabelText(T.name, { exact: false }), { target: { value: 'new' } });
		await fireEvent.input(screen.getByLabelText(T.phone, { exact: false }), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByRole('button', { name: T.create }));
		await waitFor(() => expect(api.addColleague).toHaveBeenCalledWith({ username: 'new', phone: '09121234567', role: 'secretary' }));
		expect((await screen.findByTestId('link')).textContent).toContain('/setup?token=tok');
	});

	it('shows who gets the alerts before switching off, and leaves them by default', async () => {
		vi.mocked(api.alertsOf).mockResolvedValue({ sms_phone: '09121234567', bale: true, theirs_sms: true, theirs_bale: false });
		vi.mocked(api.switchOff).mockResolvedValue({ alerts_changed: false });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: T.switchOff }));
		const alerts = await screen.findByTestId('alerts');
		expect(alerts.textContent).toContain('09121234567');
		expect(alerts.textContent).toContain(phrase(T.theirs, { name: 'monshi' }));
		await fireEvent.click(screen.getByRole('button', { name: T.offConfirm }));
		await waitFor(() => expect(api.switchOff).toHaveBeenCalledWith('monshi', null));
	});
});
