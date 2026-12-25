import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import { CRM } from '../messages';
import Page from './+page.svelte';

describe('service notice', () => {
	it('sends only after a preview and a confirm, and only the chosen reachable clients', async () => {
		let sentAlready = false;
		vi.mocked(runCommand).mockImplementation((async (name: string) => {
			if (name === 'crm.notice.clients')
				return {
					clients: [
						{ business: 'b1', name: 'کلینیک الف', category: '', channel: 'sms', why: null },
						{ business: 'b2', name: 'کلینیک ب', category: '', channel: null, why: 'do_not_contact' }
					],
					daily_cap: 20,
					sms_part_rial: 900
				};
			if (name === 'crm.notice.preview')
				return { recipients: [{ business: 'b1', name: 'کلینیک الف', channel: 'sms', text: 'سلام' }], left_out: [], sms_parts: 1, cost_rial: 900, daily_cap: 20 };
			if (name === 'crm.notice.send') {
				sentAlready = true;
				return { accepted: 1, left_out: [] };
			}
			if (name === 'crm.notice.stop') return { stopped: 1 };
			return sentAlready ? { key: 'k', messages: [{ name: 'کلینیک الف', channel: 'sms', state: 'waiting', why: null }] } : { key: null, messages: [] };
		}) as never);
		render(Page);
		await screen.findByText('کلینیک الف');
		expect(screen.getByText(CRM.noticeWhy.do_not_contact)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeChooseShown }));
		await fireEvent.input(screen.getByRole('textbox', { name: CRM.noticeText }), { target: { value: 'سلام' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticePreview('۱') }));
		await screen.findByTestId('notice-preview');
		const calls = (name: string) => vi.mocked(runCommand).mock.calls.filter((c) => c[0] === name);
		const sendName = CRM.noticeSend('۱');
		// A changed text greys the preview and takes its button away until it is asked for again.
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeName }));
		expect(screen.getByRole('textbox', { name: CRM.noticeText })).toHaveValue('سلام' + CRM.noticeNameToken);
		expect(screen.getByTestId('notice-preview')).toHaveClass('stale');
		expect(screen.getByRole('button', { name: sendName })).toBeDisabled();
		expect(screen.getByText(CRM.noticeStale)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticePreview('۱') }));
		await vi.waitFor(() => expect(screen.getByRole('button', { name: sendName })).toBeEnabled());
		expect(screen.getByTestId('notice-preview')).not.toHaveClass('stale');
		await fireEvent.click(screen.getByRole('button', { name: sendName }));
		expect(calls('crm.notice.send')).toHaveLength(0);
		await fireEvent.click(screen.getAllByRole('button', { name: sendName }).at(-1)!);
		await screen.findByTestId('notice-result');
		expect(calls('crm.notice.send')).toHaveLength(1);
		expect(calls('crm.notice.send')[0][1]).toMatchObject({ body: 'سلام' + CRM.noticeNameToken, businesses: ['b1'], confirmed: 1 });
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeStop }));
		expect(calls('crm.notice.stop')[0][1]).toEqual({ key: 'k' });
	});
});

describe('a notice screen that may only be read', () => {
	it('has nothing to compose or send', async () => {
		vi.mocked(runCommand).mockImplementation((async (name: string) =>
			name === 'crm.notice.clients'
				? { clients: [{ business: 'b1', name: 'کلینیک الف', category: '', channel: 'sms', why: null }], daily_cap: 20, sms_part_rial: 900 }
				: { key: 'k', messages: [{ name: 'کلینیک ب', channel: 'sms', state: 'waiting', why: null }] }) as never);
		render(Page, { context: readOnlyContext() });
		await screen.findByText('کلینیک ب');
		expect(screen.queryByRole('textbox')).toBeNull();
		expect(reachable()).toEqual([CRM.noticeRefresh]);
	});
});
