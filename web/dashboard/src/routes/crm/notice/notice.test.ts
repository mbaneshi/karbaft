import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { CRM } from '../messages';
import Page from './+page.svelte';

describe('service notice', () => {
	it('sends only after a preview and a confirm, and only the chosen reachable clients', async () => {
		vi.mocked(runCommand).mockImplementation((async (name: string) => {
			if (name === 'crm.notice.clients')
				return {
					clients: [
						{ business: 'b1', name: 'کلینیک الف', category: '', channel: 'sms', why: null },
						{ business: 'b2', name: 'کلینیک ب', category: '', channel: null, why: 'do_not_contact' }
					],
					sms_part_rial: 900
				};
			if (name === 'crm.notice.preview')
				return { recipients: [{ business: 'b1', name: 'کلینیک الف', channel: 'sms', text: 'سلام' }], left_out: [], sms_parts: 1, cost_rial: 900 };
			if (name === 'crm.notice.send') return { queued: 1, left_out: [] };
			return { messages: [{ name: 'کلینیک الف', channel: 'sms', state: 'pending' }] };
		}) as never);
		render(Page);
		await screen.findByText('کلینیک الف');
		expect(screen.getByText(CRM.noticeWhy.do_not_contact)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeChooseShown }));
		await fireEvent.input(screen.getByRole('textbox', { name: CRM.noticeText }), { target: { value: 'سلام' } });
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticePreview('۱') }));
		await screen.findByTestId('notice-preview');
		const sent = () => vi.mocked(runCommand).mock.calls.filter((c) => c[0] === 'crm.notice.send');
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeSend }));
		expect(sent()).toHaveLength(0);
		const confirm = screen.getAllByRole('button', { name: CRM.noticeSend }).at(-1)!;
		await fireEvent.click(confirm);
		await screen.findByTestId('notice-result');
		expect(sent()).toHaveLength(1);
		expect(sent()[0][1]).toMatchObject({ body: 'سلام', businesses: ['b1'] });
		expect(screen.getByText(CRM.noticeState.pending)).toBeInTheDocument();
	});
});
