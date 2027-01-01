import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const pageState = vi.hoisted(() => ({ url: new URL('http://x/admin/fleet/requests') }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<typeof import('$lib/api/entities')>()), getEntity: vi.fn(), updateEntity: vi.fn() }));
vi.mock('$app/state', () => ({ page: pageState }));
vi.mock('$lib/api/crm', () => ({ attachDemo: vi.fn() }));
vi.mock('$lib/api/fleet', async (orig) => {
	const real = await orig<typeof import('$lib/api/fleet')>();
	return { ...real, fleetStatus: vi.fn(), listSiteRequests: vi.fn(), requestSite: vi.fn(), siteAction: vi.fn(), checkDomain: vi.fn(), setSiteDomain: vi.fn() };
});

import { Problem } from '$lib/api';
import * as entities from '$lib/api/entities';
import * as api from '$lib/api/fleet';
import * as crm from '$lib/api/crm';
import { toasts } from '$lib/components';
import { REQUESTS } from '$lib/messages/fleet';
import Page from './+page.svelte';
import { looksOf } from './form';

const req = (id: string, site: string, state: string, extra: Partial<api.SiteRequest> = {}) => ({
	id,
	version: 2,
	data: {
		site,
		pack: 'professional',
		business_name: `کلینیک ${site}`,
		city: 'شیراز',
		phone: '09121234567',
		sample_data: true,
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
	pageState.url = new URL('http://x/admin/fleet/requests');
	vi.mocked(api.fleetStatus).mockResolvedValue({
		stale_after_secs: 900,
		zone: 'karbaft.ir',
		hosts: [{ host_id: 'arvan-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]
	});
});

describe('the control room switched off', () => {
	const off = new Problem({ status: 404, title: '', detail: '', code: 'module.disabled' });
	const gone = new Problem({ status: 404, title: '', detail: '', code: 'not_found' });
	const later = (e: Problem) => new Promise<never>((_, reject) => setTimeout(() => reject(e), 5));

	for (const [what, list, status] of [
		['the list answers first', () => Promise.reject(off), () => later(gone)],
		['the status answers first', () => later(off), () => Promise.reject(gone)],
		['only the status refuses', () => Promise.resolve({ items: [], next: null }), () => Promise.reject(gone)]
	] as const) {
		it(`says it is not enabled when ${what}`, async () => {
			vi.mocked(api.listSiteRequests).mockImplementation(list);
			vi.mocked(api.fleetStatus).mockImplementation(status);
			render(Page);
			await waitFor(() => expect(screen.getByText('این بخش فعال نیست.')).toBeTruthy());
		});
	}
});

describe('make a demo', () => {
	it('lists requests with the action each state allows', async () => {
		setRows([
			req('a', 'demo-a', 'requested'),
			req('b', 'demo-b', 'ready'),
			req('c', 'demo-c', 'suspended'),
			req('d', 'demo-d', 'failed', { failed_step: 'provisioned' }),
			req('e', 'demo-e', 'provisioning'),
			req('f', 'demo-f', 'failed', { failed_step: 'suspended' })
		]);
		render(Page);
		await screen.findByText('demo-a');
		expect(screen.getAllByRole('button', { name: REQUESTS.accept })).toHaveLength(1);
		expect(screen.getAllByRole('button', { name: REQUESTS.suspend })).toHaveLength(1);
		expect(screen.getAllByRole('button', { name: REQUESTS.resume })).toHaveLength(1);
		// A stopped build says where, and can be tried again; a failed suspend cannot.
		expect(screen.getByText(REQUESTS.failedWhy.provisioned)).toBeInTheDocument();
		expect(screen.getByText('suspended')).toBeInTheDocument();
		expect(screen.getAllByRole('button', { name: REQUESTS.retry })).toHaveLength(1);
		expect(screen.getByText(REQUESTS.states.provisioning)).toBeInTheDocument();
	});

	it('shows the server\'s line as text under the plain sentence', async () => {
		setRows([req('a', 'demo-a', 'failed', { failed_step: 'pack_applied', failed_reason: 'Error: <b>vars</b> line 2' })]);
		render(Page);
		await screen.findByText('demo-a');
		expect(screen.getByText(REQUESTS.failedWhy.pack_applied)).toBeInTheDocument();
		const line = screen.getByTestId('failed-reason');
		expect(line).toHaveTextContent(`${REQUESTS.serverSaid} Error: <b>vars</b> line 2`);
		expect(line.querySelector('b')).toBeNull();
	});

	it('gives a built site\'s address as a link beside its button', async () => {
		setRows([req('b', 'demo-b', 'ready'), req('f', 'demo-f', 'link_failed'), req('a', 'demo-a', 'requested')]);
		render(Page);
		const link = await screen.findByRole('link', { name: 'demo-b.karbaft.ir' });
		expect(link).toHaveAttribute('href', 'https://demo-b.karbaft.ir');
		expect(screen.getByRole('link', { name: 'demo-f.karbaft.ir' })).toBeInTheDocument();
		expect(screen.queryByRole('link', { name: 'demo-a.karbaft.ir' })).not.toBeInTheDocument();
	});

	it('says a silent server is still waited for, with nothing to press', async () => {
		setRows([req('a', 'demo-a', 'provisioning', { waiting: 'no_answer' })]);
		render(Page);
		expect(await screen.findByText(REQUESTS.waitingWhy.no_answer)).toBeInTheDocument();
		expect(screen.getByText(REQUESTS.states.provisioning)).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: REQUESTS.retry })).not.toBeInTheDocument();
	});

	it('offers to stop waiting only after an hour of silence', async () => {
		const since = (minutes: number) => new Date(Date.now() - minutes * 60_000).toISOString();
		setRows([
			req('a', 'demo-a', 'provisioning', { waiting: 'no_answer', since: since(59) }),
			req('b', 'demo-b', 'provisioning', { waiting: 'no_answer', since: since(61) })
		]);
		render(Page);
		await screen.findByText('demo-b');
		expect(screen.getAllByRole('button', { name: REQUESTS.stopWaiting })).toHaveLength(1);
		expect(screen.getByText(REQUESTS.stopHint)).toBeInTheDocument();
	});

	it('shows the build steps the host has finished, and reads the rows again', async () => {
		vi.useFakeTimers({ shouldAdvanceTime: true });
		setRows([req('a', 'demo-a', 'provisioning', { job_step: 'provisioned' })]);
		render(Page);
		await screen.findByText('demo-a');
		const list = screen.getByRole('list', { name: REQUESTS.buildSteps });
		expect(list.querySelectorAll('li.done')).toHaveLength(2);
		setRows([req('a', 'demo-a', 'ready', { job_step: 'ready' })]);
		await vi.advanceTimersByTimeAsync(3100);
		await screen.findByText(REQUESTS.states.ready);
		expect(screen.queryByRole('list', { name: REQUESTS.buildSteps })).toBeNull();
		vi.useRealTimers();
	});

	it('offers to send again only a request no host took', async () => {
		setRows([req('a', 'demo-a', 'failed', { failed_step: 'host_old' }), req('b', 'demo-b', 'failed', { failed_step: 'name_taken' })]);
		vi.mocked(api.siteAction).mockResolvedValue({ id: 'a', job_id: 'j' });
		render(Page);
		await screen.findByText('demo-a');
		const buttons = screen.getAllByRole('button', { name: REQUESTS.retry });
		expect(buttons).toHaveLength(1);
		await fireEvent.click(buttons[0]);
		await waitFor(() => expect(api.siteAction).toHaveBeenCalledWith('retry', 'a'));
	});

	it('accept runs fleet.site.accept and reloads', async () => {
		setRows([req('a', 'demo-a', 'requested')]);
		vi.mocked(api.siteAction).mockResolvedValue({ id: 'a', job_id: 'j' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.accept }));
		await waitFor(() => expect(api.siteAction).toHaveBeenCalledWith('accept', 'a'));
		await waitFor(() => expect(api.listSiteRequests).toHaveBeenCalledTimes(2));
	});

	/** Types a city and picks the option that holds `pick`. */
	async function chooseCity(typed: string, pick: string | RegExp) {
		const input = screen.getByRole('combobox', { name: new RegExp(`^${REQUESTS.city}`) });
		await fireEvent.input(input, { target: { value: typed } });
		const option = await screen.findByRole('option', { name: pick });
		await fireEvent.click(option);
	}

	async function fillValid() {
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.businessName)), { target: { value: 'کلینیک «لبخند»' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.site)), { target: { value: 'demo-new' } });
		await chooseCity('شیراز', 'شیراز');
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.phone)), { target: { value: '۰۹۱۲ ۱۲۳ ۴۵۶۷' } });
		await fireEvent.click(screen.getByLabelText(REQUESTS.purposes.sample));
		await fireEvent.click(screen.getByLabelText(REQUESTS.consent));
	}

	it('fills the form from a visitor’s message and sends the lead with the request', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'L1', version: 1, data: { name: 'مریم', phone: '09120000000', message: 'سایت سالن می‌خواهم' } });
		pageState.url = new URL('http://x/admin/fleet/requests?lead=L1');
		render(Page);
		const panel = await screen.findByTestId('from-lead');
		expect(panel).toHaveTextContent('سایت سالن می‌خواهم');
		expect(screen.getByLabelText(REQUESTS.businessName, { exact: false })).toHaveValue('مریم');
		expect(screen.getByLabelText(REQUESTS.consent)).not.toBeChecked();
		expect(api.requestSite).not.toHaveBeenCalled();
	});

	it('marks the message handled by the press that records the request, and says when it could not', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'L1', version: 4, data: { name: 'مریم', phone: '09120000000', message: '', status: 'new' } });
		vi.mocked(entities.updateEntity).mockReset().mockRejectedValue(new Error('offline'));
		pageState.url = new URL('http://x/admin/fleet/requests?lead=L1');
		render(Page);
		await screen.findByTestId('from-lead');
		expect(entities.updateEntity).not.toHaveBeenCalled();
		await fillValid();
		await fireEvent.click(screen.getByLabelText(REQUESTS.purposes.client));
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.leadNotMarked)).toBeInTheDocument();
		expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ lead_id: 'L1' }));
		expect(entities.updateEntity).toHaveBeenCalledWith('lead', 'L1', expect.objectContaining({ status: 'contacted', name: 'مریم' }), 4);
	});

	it('a second press on the same message shows the request already made', async () => {
		setRows([{ id: 'r9', version: 1, data: { site: 'demo-one', business_name: 'مریم', city: 'شیراز', state: 'requested', lead_id: 'L1' } }] as never);
		pageState.url = new URL('http://x/admin/fleet/requests?lead=L1');
		render(Page);
		expect(await screen.findByText(REQUESTS.leadUsed)).toBeInTheDocument();
		expect(entities.getEntity).not.toHaveBeenCalled();
		expect(document.getElementById('request-r9')).toHaveAttribute('aria-current', 'true');
	});

	it('asks what the site is for, with no default, and sends no sample data for a real one', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		for (const p of ['sample', 'client']) expect(screen.getByLabelText(REQUESTS.purposes[p])).not.toBeChecked();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.purposeRequired)).toBeInTheDocument();
		expect(api.requestSite).not.toHaveBeenCalled();
		await fillValid();
		await fireEvent.click(screen.getByLabelText(REQUESTS.purposes.client));
		expect(screen.queryByLabelText(REQUESTS.sampleData)).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() => expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ purpose: 'client', sample_data: false })));
	});

	it('submits a request with the chosen pack, city and host, the mobile normalised', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() =>
			expect(api.requestSite).toHaveBeenCalledWith({
				site: 'demo-new',
				pack: 'professional',
				business_name: 'کلینیک «لبخند»',
				city: 'شیراز',
				phone: '09121234567',
				purpose: 'sample',
				sample_data: true,
				consent: true,
				host_id: 'arvan-box'
			})
		);
	});

	it('suggests the site name from the business name until the operator types one (#363)', async () => {
		setRows([req('a', 'kelinik-tabn', 'requested')]);
		render(Page);
		await screen.findByText('kelinik-tabn');
		const site = screen.getByLabelText(new RegExp(REQUESTS.site)) as HTMLInputElement;
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.businessName)), { target: { value: 'کلینیک تابان' } });
		await waitFor(() => expect(site.value).toBe('klinik-taban'));
		expect(screen.getByText(REQUESTS.siteFree)).toBeInTheDocument();
		await fireEvent.input(site, { target: { value: 'kelinik-tabn' } });
		expect(await screen.findByText(REQUESTS.siteChecks.taken)).toBeInTheDocument();
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.businessName)), { target: { value: 'کلینیک نو' } });
		expect(site.value).toBe('kelinik-tabn');
		await fireEvent.input(site, { target: { value: 'admin' } });
		expect(await screen.findByText(REQUESTS.siteChecks.reserved)).toBeInTheDocument();
	});

	it('refuses a bad mobile and warns on a Latin business name, without sending', async () => {
		setRows([]);
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.phone)), { target: { value: '0912' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.businessName)), { target: { value: 'Clinic' } });
		expect(await screen.findByText(REQUESTS.latinName)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect((await screen.findAllByText(REQUESTS.fieldCodes.phone)).length).toBeGreaterThan(0);
		expect(api.requestSite).not.toHaveBeenCalled();
	});

	it('takes a city that is not in the list', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		await chooseCity('ده‌بید', REQUESTS.otherCity('ده‌بید'));
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() => expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ city: 'ده‌بید' })));
	});

	it('keeps a typed city when the list closes', async () => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		const input = screen.getByRole('combobox', { name: new RegExp(`^${REQUESTS.city}`) });
		await fireEvent.input(input, { target: { value: 'ده‌بید' } });
		await screen.findByRole('option', { name: REQUESTS.otherCity('ده‌بید') });
		await fireEvent.keyDown(input, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByRole('option')).not.toBeInTheDocument());
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() => expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ city: 'ده‌بید' })));
	});

	it.each(['Enter', 'Tab'])('keeps a city typed in full when %s picks it in the list', async (key) => {
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		const input = screen.getByRole('combobox', { name: new RegExp(`^${REQUESTS.city}`) });
		await fireEvent.input(input, { target: { value: 'تبریز' } });
		await screen.findByRole('option', { name: 'تبریز' });
		await fireEvent.keyDown(input, { key: 'ArrowDown' });
		await fireEvent.keyDown(input, { key });
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() => expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ city: 'تبریز' })));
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
		await fillValid();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.fieldCodes.throttle)).toBeInTheDocument();
	});

	it('sends the details and the look, apart from the owner\'s mobile', async () => {
		pageState.url = new URL('http://x/admin/fleet/requests?pack=dental');
		setRows([]);
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		const looks = screen.getByRole('group', { name: REQUESTS.look });
		expect(within(looks).getByRole('radio', { name: REQUESTS.lookDefault })).toBeChecked();
		await fireEvent.click(within(looks).getByRole('radio', { name: 'گرم و خانوادگی' }));
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.publicPhone)), { target: { value: ' 021 0000 0000 ' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.hours)), { target: { value: 'شنبه تا چهارشنبه ۹ تا ۱۷' } });
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		await waitFor(() =>
			expect(api.requestSite).toHaveBeenCalledWith({
				site: 'demo-new',
				pack: 'dental',
				business_name: 'کلینیک «لبخند»',
				city: 'شیراز',
				public_phone: '021 0000 0000',
				hours: 'شنبه تا چهارشنبه ۹ تا ۱۷',
				look: 'warm',
				phone: '09121234567',
				purpose: 'sample',
				sample_data: true,
				consent: true,
				host_id: 'arvan-box'
			})
		);
	});

	it('offers the looks of the pack that is chosen', async () => {
		setRows([]);
		render(Page);
		await screen.findByTestId('empty');
		const looks = screen.getByRole('group', { name: REQUESTS.look });
		for (const look of looksOf('professional')) expect(looks).toHaveTextContent(look.label);
		await fireEvent.click(screen.getByRole('radio', { name: 'سالن زیبایی' }));
		for (const look of looksOf('salon')) expect(looks).toHaveTextContent(look.label);
	});

	it('refuses a detail in the wrong form without sending, and shows it where it was typed', async () => {
		setRows([]);
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.mapLink)), { target: { value: 'http://example.com/map' } });
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.detailErrors.map_link)).toBeInTheDocument();
		expect(screen.getByTestId('site-details')).toHaveAttribute('open');
		expect(api.requestSite).not.toHaveBeenCalled();
	});

	it('says in plain words when the server refuses the look', async () => {
		pageState.url = new URL('http://x/admin/fleet/requests?pack=dental');
		setRows([]);
		vi.mocked(api.requestSite).mockRejectedValue(
			new Problem({ status: 422, title: 'invalid', detail: '', code: 'validation.failed', error_codes: { '/look': 'look' } })
		);
		render(Page);
		await screen.findByTestId('empty');
		await fillValid();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
		expect(await screen.findByText(REQUESTS.fieldCodes.look)).toBeInTheDocument();
	});
});

describe('from an opportunity (#415)', () => {
	const open = (q: string) => (pageState.url = new URL(`http://x/admin/fleet/requests?${q}`));
	const submit = async () => {
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.site)), { target: { value: 'demo-new' } });
		await fireEvent.input(screen.getByLabelText(new RegExp(REQUESTS.phone)), { target: { value: '09121234567' } });
		await fireEvent.click(screen.getByLabelText(REQUESTS.purposes.sample));
		await fireEvent.click(screen.getByLabelText(REQUESTS.consent));
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.submit }));
	};

	it('prefills the form and attaches the demo after the request exists', async () => {
		setRows([]);
		open('opp=o1&business=%DA%A9%D9%84%DB%8C%D9%86%DB%8C%DA%A9&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2&pack=dental');
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		vi.mocked(crm.attachDemo).mockResolvedValue({ tag: 'a1b2c3d4e5f6', link_path: '/d/a1b2c3d4e5f6' });
		render(Page);
		await screen.findByTestId('empty');
		expect((screen.getByLabelText(new RegExp(REQUESTS.businessName)) as HTMLInputElement).value).toBe('کلینیک');
		const toast = vi.spyOn(toasts, 'show');
		await submit();
		await waitFor(() => expect(crm.attachDemo).toHaveBeenCalledWith('o1', 'https://demo-new.karbaft.ir'));
		await waitFor(() => expect(toast).toHaveBeenCalledWith(REQUESTS.attached, 'success'));
		expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ pack: 'dental', city: 'شیراز', site: 'demo-new' }));
	});

	it('attaches nothing when the request fails', async () => {
		setRows([]);
		open('opp=o1&business=x&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2');
		vi.mocked(api.requestSite).mockRejectedValue(new Problem({ status: 500, title: 'x', code: 'internal' } as never));
		render(Page);
		await screen.findByTestId('empty');
		await submit();
		// The rejection has surfaced as the visible error before we look at attach.
		expect(await screen.findByRole('alert')).toBeInTheDocument();
		expect(screen.queryByText(REQUESTS.attachFailed)).toBeNull();
		expect(crm.attachDemo).not.toHaveBeenCalled();
	});

	it('says the demo link was not attached when the zone is not set', async () => {
		setRows([]);
		vi.mocked(api.fleetStatus).mockResolvedValue({
			stale_after_secs: 900,
			zone: null,
			hosts: [{ host_id: 'arvan-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]
		});
		open('opp=o1&business=x&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2');
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await submit();
		expect(await screen.findByText(REQUESTS.noZone)).toBeInTheDocument();
		expect(api.requestSite).toHaveBeenCalledTimes(1);
		expect(crm.attachDemo).not.toHaveBeenCalled();
	});

	it('says why an accepted request is waiting, on the form and on its row (#354)', async () => {
		setRows([req('a', 'demo-a', 'accepted'), req('b', 'demo-b', 'ready')]);
		vi.mocked(api.fleetStatus).mockResolvedValue({
			stale_after_secs: 900,
			zone: null,
			provision_blockers: ['zone', 'sms'],
			hosts: [{ host_id: 'arvan-box', received_at: null, ok: false, error: null, report: null, last_ok_at: null }]
		});
		render(Page);
		await screen.findByText('demo-a');
		const form = screen.getByTestId('blocked-form');
		expect(form).toHaveTextContent(REQUESTS.blockers.zone);
		expect(form).toHaveTextContent(REQUESTS.blockers.sms);
		// Only the accepted row waits; the built one says nothing.
		const rows = screen.getAllByTestId('blocked-row');
		expect(rows).toHaveLength(1);
		expect(rows[0]).toHaveTextContent(REQUESTS.blockers.zone);
		const links = screen.getAllByRole('link', { name: REQUESTS.fixZone });
		expect(links[0]).toHaveAttribute('href', expect.stringMatching(/\/settings\/control_room$/));
	});

	it('shows no waiting note when nothing blocks a build', async () => {
		setRows([req('a', 'demo-a', 'accepted')]);
		render(Page);
		await screen.findByText('demo-a');
		expect(screen.queryByTestId('blocked-form')).toBeNull();
		expect(screen.queryByTestId('blocked-row')).toBeNull();
	});

	it('says the request still exists when the attach fails', async () => {
		setRows([]);
		open('opp=o1&business=x&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2');
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		vi.mocked(crm.attachDemo).mockRejectedValue(new Error('boom'));
		render(Page);
		await screen.findByTestId('empty');
		await submit();
		expect(await screen.findByText(REQUESTS.attachFailed)).toBeInTheDocument();
	});

	it('does not attach without an opportunity', async () => {
		setRows([]);
		open('business=x&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2');
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		render(Page);
		await screen.findByTestId('empty');
		await submit();
		await waitFor(() => expect(api.requestSite).toHaveBeenCalled());
		expect(crm.attachDemo).not.toHaveBeenCalled();
	});

	it('shows the prefilled city in the city field and submits it', async () => {
		setRows([]);
		open('opp=o1&business=x&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2&pack=dental');
		vi.mocked(api.requestSite).mockResolvedValue({ id: 'n' });
		vi.mocked(crm.attachDemo).mockResolvedValue({ tag: 'a1b2c3d4e5f6', link_path: '/d/a1b2c3d4e5f6' });
		const { container } = render(Page);
		await screen.findByTestId('empty');
		expect((container.querySelector('#rq-city') as HTMLInputElement).value).toBe('شیراز');
		await submit();
		await waitFor(() => expect(api.requestSite).toHaveBeenCalledWith(expect.objectContaining({ city: 'شیراز', pack: 'dental' })));
	});
});

describe('a domain of its own (#196)', () => {
	const records = (state: 'ok' | 'missing') => ({
		host: 'example.ir',
		address: '192.0.2.7',
		records: ['example.ir', 'www.example.ir'].map((name) => ({ name, state, found: [], cdn: null })),
		ready: state === 'ok'
	});
	async function openDialog() {
		setRows([req('a', 'alpha', 'ready')]);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.domain.open }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.input(within(dialog).getByLabelText(REQUESTS.domain.name), { target: { value: 'Example.ir' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: REQUESTS.domain.check }));
		return dialog;
	}

	it('shows both records and holds connect until they point here', async () => {
		vi.mocked(api.checkDomain).mockResolvedValue(records('missing'));
		const dialog = await openDialog();
		expect(await within(dialog).findByText('www.example.ir')).toBeTruthy();
		expect(within(dialog).getByRole('button', { name: REQUESTS.domain.connect }).hasAttribute('disabled')).toBe(true);
		expect(api.checkDomain).toHaveBeenCalledWith('a', 'example.ir');
	});

	it('connects a name whose records point here', async () => {
		vi.mocked(api.checkDomain).mockResolvedValue(records('ok'));
		vi.mocked(api.setSiteDomain).mockResolvedValue({ id: 'a', job_id: 'j' });
		const dialog = await openDialog();
		await within(dialog).findByText(REQUESTS.domain.ready);
		await fireEvent.click(within(dialog).getByRole('button', { name: REQUESTS.domain.connect }));
		await waitFor(() => expect(api.setSiteDomain).toHaveBeenCalledWith('a', 'example.ir'));
	});

	it('takes a connected site back', async () => {
		vi.mocked(api.setSiteDomain).mockResolvedValue({ id: 'a', job_id: 'j' });
		setRows([req('a', 'alpha', 'ready', { domain: 'example.ir', certificate: 'ok' })]);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.domain.open }));
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.domain.back }));
		await waitFor(() => expect(api.setSiteDomain).toHaveBeenCalledWith('a', null));
	});

	it('offers the way back after a connect that failed', async () => {
		vi.mocked(api.setSiteDomain).mockResolvedValue({ id: 'a', job_id: 'j' });
		setRows([req('a', 'alpha', 'ready', { domain_error: 'unrestored' })]);
		render(Page);
		expect(await screen.findByText(REQUESTS.domain.errors.unrestored)).toBeTruthy();
		await fireEvent.click(screen.getByRole('button', { name: REQUESTS.domain.open }));
		await fireEvent.click(await screen.findByRole('button', { name: REQUESTS.domain.backOwn }));
		await waitFor(() => expect(api.setSiteDomain).toHaveBeenCalledWith('a', null));
	});

	it('does not link a domain whose certificate is not there', async () => {
		setRows([req('a', 'alpha', 'ready', { domain: 'example.ir', certificate: 'waiting' })]);
		const { container } = render(Page);
		await screen.findByText('alpha');
		expect(container.querySelector('a[href="https://example.ir"]')).toBeNull();
	});

	it('stops a change no server has answered about', async () => {
		setRows([req('a', 'alpha', 'connecting', { waiting: 'unreachable', since: '2020-01-01T00:00:00Z' })]);
		render(Page);
		expect(await screen.findByRole('button', { name: REQUESTS.stopWaiting })).toBeTruthy();
	});

	it('says which record to remove, and to switch the CDN cloud off', async () => {
		vi.mocked(api.checkDomain).mockResolvedValue({
			host: 'example.ir',
			address: '192.0.2.7',
			records: [
				{ name: 'example.ir', state: 'extra', found: ['192.0.2.7', '192.0.2.8'], cdn: null },
				{ name: 'www.example.ir', state: 'elsewhere', found: ['104.21.3.4'], cdn: 'Cloudflare' }
			],
			ready: false
		});
		const dialog = await openDialog();
		expect(await within(dialog).findByText(REQUESTS.domain.recordStates.extra, { exact: false })).toBeTruthy();
		expect(within(dialog).getByText(REQUESTS.domain.cdn('Cloudflare'))).toBeTruthy();
		expect(within(dialog).queryByText(REQUESTS.domain.recordStates.elsewhere, { exact: false })).toBeNull();
	});
});
