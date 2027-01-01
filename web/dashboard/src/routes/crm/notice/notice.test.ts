import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ deleteEntity: vi.fn(), updateEntity: vi.fn(), createEntity: vi.fn(), revisions: vi.fn(async () => []) }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/session.svelte', async (orig) => ({ ...(await orig<object>()), may: () => true, mayDelete: () => true }));

import { Problem } from '$lib/api';
import { runCommand } from '$lib/api/commands';
import { deleteEntity, updateEntity } from '$lib/api/entities';
import { modules } from '$lib/api/modules';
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

describe('a record nobody can read', () => {
	const row = { kind: 'crm_business', id: 'gone-1', version: 3, created_at: '2026-12-01T08:00:00.000Z' };
	let there = true;
	const answers = (async (name: string) => {
		if (name === 'crm.notice.clients') {
			if (there) throw new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '': 'unreadable_no' } });
			return { clients: [{ business: 'b1', name: 'کلینیک الف', category: '', channel: 'sms', why: null }], daily_cap: 20, sms_part_rial: 900 };
		}
		return {
			key: 'k',
			messages: [{ name: 'کلینیک الف', channel: 'sms', state: 'waiting', why: null }],
			held: there ? { why: 'unreadable_no', waiting: 1, since: '2026-12-20T09:00:00.000Z', rows: [row] } : null
		};
	}) as never;

	it('says how many wait and why, and goes on once a person has deleted it', async () => {
		there = true;
		vi.mocked(runCommand).mockImplementation(answers);
		vi.mocked(deleteEntity).mockImplementation((async () => void (there = false)) as never);
		render(Page);
		const box = await screen.findByTestId('notice-held');
		expect(box).toHaveTextContent(CRM.noticeHeldWhy);
		expect(box).toHaveTextContent('۱ پیام');
		expect(box).toHaveTextContent(CRM.noticeHeldKind.crm_business);
		expect(box).toHaveTextContent('gone-1');
		expect(screen.queryByRole('textbox')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: CRM.noticeHeldDelete }));
		expect(deleteEntity).not.toHaveBeenCalled();
		await fireEvent.click(screen.getAllByRole('button', { name: CRM.noticeHeldDelete }).at(-1)!);
		await vi.waitFor(() => expect(screen.queryByTestId('notice-held')).toBeNull());
		expect(deleteEntity).toHaveBeenCalledWith('crm_business', 'gone-1', 3);
		await screen.findByRole('textbox', { name: CRM.noticeText });
	});

	it('is written anew, with "do not contact" on until the person turns it off', async () => {
		there = true;
		vi.mocked(runCommand).mockImplementation(answers);
		vi.mocked(deleteEntity).mockClear();
		vi.mocked(updateEntity).mockImplementation((async () => ((there = false), { version: 4 })) as never);
		const schema = { type: 'object', required: ['name'], properties: { name: { type: 'string', 'x-label': 'نام' }, do_not_contact: { type: 'boolean', default: false, 'x-label': 'تماس نگیرید' } } };
		vi.mocked(modules).mockResolvedValue([{ id: 'crm', entities: [{ type: 'crm_business', label: 'کسب‌وکار', label_plural: 'کسب‌وکارها', schema }] }] as never);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: CRM.noticeHeldWrite }));
		const form = await screen.findByTestId('notice-anew');
		expect(form).toHaveTextContent(CRM.noticeHeldWriting);
		expect(form).toHaveTextContent(CRM.noticeHeldNumber);
		expect(within(form).getByLabelText(/تماس نگیرید/)).toBeChecked();
		await fireEvent.input(within(form).getByRole('textbox', { name: /نام/ }), { target: { value: 'کلینیک ب' } });
		await fireEvent.submit(form.querySelector('form')!);
		await vi.waitFor(() => expect(screen.queryByTestId('notice-held')).toBeNull());
		expect(updateEntity).toHaveBeenCalledWith('crm_business', 'gone-1', expect.objectContaining({ name: 'کلینیک ب', do_not_contact: true }), 3);
		expect(deleteEntity).not.toHaveBeenCalled();
	});

	it('is told and not deleted on a screen that may only be read', async () => {
		there = true;
		vi.mocked(runCommand).mockImplementation(answers);
		render(Page, { context: readOnlyContext() });
		await screen.findByTestId('notice-held');
		expect(reachable()).toEqual([CRM.noticeRefresh]);
	});
});
