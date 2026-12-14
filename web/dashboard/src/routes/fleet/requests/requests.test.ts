import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/fleet', async (orig) => {
	const real = await orig<typeof import('$lib/api/fleet')>();
	return { ...real, fleetStatus: vi.fn(), listSiteRequests: vi.fn(), requestSite: vi.fn(), siteAction: vi.fn() };
});

import { Problem } from '$lib/api';
import * as api from '$lib/api/fleet';
import { REQUESTS } from '$lib/messages/fleet';
import Page from './+page.svelte';

const req = (id: string, site: string, state: string, extra: Partial<api.SiteRequest> = {}) => ({
	id,
	version: 2,
	data: {
		site,
		pack: 'professional',
		business_name: `کلینیک ${site}`,
		city: 'شیراز',
		phone: '09121234567',
		consent: true,
		host_id: 'arvan-box',
		state,
		...extra
	}
});

function setRows(rows: ReturnType<typeof req>[]) {
	vi.mocked(api.listSiteRequests).mockResolvedValue({ items: rows, next: null });
}

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(api.fleetStatus).mockResolvedValue({
		stale_after_secs: 900,
		hosts: [{ host_id: 'arvan-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]
	});
});

describe('make a demo', () => {
	it('lists requests with the action each state allows', async () => {
		setRows([
			req('a', 'demo-a', 'requested'),
			req('b', 'demo-b', 'ready'),
			req('c', 'demo-c', 'suspended'),
			req('d', 'demo-d', 'failed', { failed_step: 'provisioned' }),
			req('e', 'demo-e', 'provisioning')
		]);
		render(Page);
		await screen.findByText('demo-a');
		expect(screen.getAllByRole('button', { name: REQUESTS.accept })).toHaveLength(1);
		expect(screen.getAllByRole('button', { name: REQUESTS.suspend })).toHaveLength(1);
		expect(screen.getAllByRole('button', { name: REQUESTS.resume })).toHaveLength(1);
		expect(screen.getByText('provisioned')).toBeInTheDocument();
		expect(screen.getByText(REQUESTS.states.provisioning)).toBeInTheDocument();
	});

	it('accept runs fleet.site.accept and reloads', async () => {
		setRows([req('a', 'demo-a', 'requested')]);
		vi.mocked(api.siteAction).mockResolvedValue({ id: 'a', job_id: 'j' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.accept }));
		await waitFor(() => expect(api.siteAction).toHaveBeenCalledWith('accept', 'a'));
		await waitFor(() => expect(api.listSiteRequests).toHaveBeenCalledTimes(2));
	});

	it('submits a request with the chosen host', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.site)), { target: { value: 'demo-new' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.businessName)), { target: { value: 'کلینیک «لبخند»' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(`^${REQUESTS.city}`)), { target: { value: 'شیراز' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.phone)), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByLabelText(REQUESTS.consent));
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() =>
			expect(api.requestSite).toHaveBeenCalledWith({
				site: 'demo-new',
				pack: 'professional',
				business_name: 'کلینیک «لبخند»',
				city: 'شیراز',
				phone: '09121234567',
				consent: true,
				host_id: 'arvan-box'
			})
		);
	});

	it('without consent nothing is sent', async () => {
		setRows([]);
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.fieldCodes.consent)).toBeInTheDocument();
		expect(api.requestSite).not.toHaveBeenCalled();
	});

	it('shows the 24-hour throttle on the phone field', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockRejectedValue(
			new Problem({ status: 422, title: 'invalid', detail: '', code: 'validation.failed', error_codes: { '/phone': 'throttle' } })
		);
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.click(screen.getByLabelText(REQUESTS.consent));
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.fieldCodes.throttle)).toBeInTheDocument();
	});
});
