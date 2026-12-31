import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/channels', async (orig) => {
	const real = await orig<typeof import('$lib/api/channels')>();
	return { ...real, channelsThreads: vi.fn(), channelsThread: vi.fn(), channelsReply: vi.fn(), channelsSend: vi.fn(), channelsMarkRead: vi.fn() };
});
vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn().mockResolvedValue({ items: [] }) }));

import * as api from '$lib/api/channels';
import { siteOverview } from '$lib/api/overview';
import { CHANNELS } from '$lib/messages/channels';
import type { EntityInfo, Group } from '$lib/types';
import { menu as decl } from './menu';

const menu = decl as (c: ReturnType<typeof ctx>) => { href: string }[];
import { refusalLine, tick } from './logic';
import Page from './+page.svelte';
import Thread from './Thread.svelte';
import { phrase } from '$lib/phrase';

const ctx = (types: string[]) => ({ entities: types.map((type) => ({ type }) as EntityInfo), groups: [] as Group[], perms: ['*:*'], controlRoom: false });

/** `channels.thread`'s answer, shaped exactly as the Rust `ThreadOutput`. */
function view(): api.ThreadView {
	const thread: api.ThreadDetail = { id: 't1', channel: 'sms', address_masked: '+989…67', state: 'open', unread: 0, last_in_at: null, last_out_at: '2026-12-25T10:00:00.000Z' };
	return {
		thread,
		contact: { id: 'c1', name: 'سارا' },
		contacts_on: true,
		messages: [{ id: 'm1', direction: 'out', origin: 'human', body: 'سلام', at: '2026-12-25T10:00:00Z', stage: 'delivered', why: null, refused: null }]
	};
}

/** One row of `channels.threads`, shaped exactly as the Rust `ThreadItem`. */
function item(id: string, name: string | null, preview: string | null = null): api.ThreadItem {
	return { id, channel: 'sms', contact_id: `c-${id}`, contact_name: name, address_masked: '+989…67', state: 'open', unread: 0, last_at: '2026-12-25T10:00:00.000Z', last_preview_masked: preview };
}

beforeEach(() => vi.resetAllMocks());

describe('channels screen', () => {
	it('tick maps every stage', () => {
		expect(tick('queued')).toEqual({ mark: '…', tone: 'muted' });
		expect(tick('sent').mark).toBe('✓');
		expect(tick('delivered').mark).toBe('✓✓');
		expect(tick('unknown').mark).toBe('?');
		expect(tick('undelivered').mark).toBe('✗');
		expect(tick('failed').mark).toBe('!');
		expect(tick('refused').mark).toBe('⊘');
		expect(tick(null).mark).toBe('');
	});

	it('menu shows only when channels_thread exists', () => {
		expect(menu(ctx(['note']))).toEqual([]);
		const [entry] = menu(ctx(['channels_thread']));
		expect(entry).toMatchObject({ href: '/channels', icon: 'chat', order: 40, permission: 'channels:read', section: 'audience' });
	});

	it('send_button_is_disabled_while_sending', async () => {
		vi.mocked(api.channelsThread).mockResolvedValue(view());
		let finish: (r: api.SendResult) => void = () => {};
		vi.mocked(api.channelsReply).mockReturnValue(new Promise((r) => (finish = r)));
		render(Thread, { threadId: 't1' });
		await fireEvent.input(await screen.findByLabelText(CHANNELS.message), { target: { value: 'جواب' } });
		const button = screen.getByRole('button', { name: CHANNELS.send });
		await fireEvent.click(button);
		await waitFor(() => expect(screen.getByRole('button', { name: CHANNELS.sending })).toBeDisabled());
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.sending }));
		expect(api.channelsReply).toHaveBeenCalledTimes(1);
		finish({ thread_id: 't1', message_id: 'm2', outbox_id: 'o1', refused: null });
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(CHANNELS.sent));
	});

	it('a refusal shows its Persian line', async () => {
		vi.mocked(api.channelsThread).mockResolvedValue(view());
		vi.mocked(api.channelsReply).mockResolvedValue({ thread_id: 't1', message_id: null, outbox_id: null, refused: 'quiet_hours' });
		render(Thread, { threadId: 't1' });
		await fireEvent.input(await screen.findByLabelText(CHANNELS.message), { target: { value: 'جواب' } });
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.send }));
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(CHANNELS.refusals.quiet_hours));
		expect(document.body.textContent).not.toContain('quiet_hours');
	});

	it('an unknown refusal code shows the generic line', async () => {
		vi.mocked(api.channelsThread).mockResolvedValue(view());
		vi.mocked(api.channelsReply).mockResolvedValue({ thread_id: null, message_id: null, outbox_id: null, refused: 'weird_new_code' });
		render(Thread, { threadId: 't1' });
		await fireEvent.input(await screen.findByLabelText(CHANNELS.message), { target: { value: 'x' } });
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.send }));
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(CHANNELS.generic));
	});

	it('a channel without a provider shows its chip off', async () => {
		vi.mocked(api.channelsThreads).mockResolvedValue({ items: [] });
		vi.mocked(siteOverview).mockResolvedValue({ services: { sms: { configured: false, providers: [] }, bale: { own_bot: true, linked: true } } } as never);
		render(Page);
		await waitFor(() => expect(screen.getByText(CHANNELS.smsOff)).toBeInTheDocument());
		expect(screen.getByText(CHANNELS.baleOn)).toBeInTheDocument();
	});

	it('refusalLine ignores inherited property names', () => {
		expect(refusalLine('constructor')).toBe(CHANNELS.generic);
		expect(refusalLine('quiet_hours')).toBe(CHANNELS.refusals.quiet_hours);
	});

	it('the button re-enables after a failed send', async () => {
		vi.mocked(api.channelsThread).mockResolvedValue(view());
		vi.mocked(api.channelsReply).mockRejectedValue(new Error('down'));
		render(Thread, { threadId: 't1' });
		await fireEvent.input(await screen.findByLabelText(CHANNELS.message), { target: { value: 'جواب' } });
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.send }));
		await waitFor(() => expect(screen.getByRole('button', { name: CHANNELS.send })).toBeEnabled());
	});

	it('switching_threads_clears_the_draft', async () => {
		const other = view();
		other.thread.id = 't2';
		other.contact = { id: 'c2', name: 'علی' };
		vi.mocked(api.channelsThreads).mockResolvedValue({ items: [item('t1', 'سارا'), item('t2', 'علی')] });
		vi.mocked(siteOverview).mockResolvedValue({ services: { sms: { configured: true, providers: [] }, bale: { own_bot: false, linked: false } } } as never);
		vi.mocked(api.channelsThread).mockImplementation(async (id) => (id === 't2' ? other : view()));
		vi.mocked(api.channelsReply).mockResolvedValue({ thread_id: 't2', message_id: 'm', outbox_id: 'o', refused: null });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: /سارا/ }));
		await fireEvent.input(await screen.findByLabelText(CHANNELS.message), { target: { value: 'برای سارا' } });
		await fireEvent.click(screen.getByRole('button', { name: /علی/ }));
		await waitFor(() => expect(screen.getByText('علی', { selector: 'a' })).toBeInTheDocument());
		const box = screen.getByLabelText(CHANNELS.message) as HTMLTextAreaElement;
		expect(box.value).toBe('');
		await fireEvent.input(box, { target: { value: 'برای علی' } });
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.send }));
		expect(api.channelsReply).toHaveBeenCalledWith('t2', 'برای علی');
	});

	it('the list never shows a raw code', async () => {
		const codes = ['quiet_hours', 'needs_started_chat', 'limits_unavailable', 'received', 'delivered', 'unknown', 'weird_new_code'];
		vi.mocked(api.channelsThreads).mockResolvedValue({ items: codes.map((c, i) => item(`t${i}`, `نام${i}`, c)) });
		vi.mocked(siteOverview).mockResolvedValue(null as never);
		render(Page);
		await screen.findByText(CHANNELS.refusals.quiet_hours);
		expect(screen.getByText(CHANNELS.received)).toBeInTheDocument();
		expect(screen.getByText(CHANNELS.stages.delivered)).toBeInTheDocument();
		expect(screen.getByText(CHANNELS.refusals.limits_unavailable)).toBeInTheDocument();
		const text = document.body.textContent ?? '';
		for (const c of codes) expect(text).not.toContain(c);
	});

	it('every refusal code the server can return has its own line', () => {
		const codes = [
			'crm_unavailable', 'no_contact', 'contact_gone', 'needs_mobile', 'needs_bale_id', 'no_offers_consent', 'needs_started_chat',
			'do_not_contact', 'optout_missing', 'body_too_long', 'quiet_hours', 'cap_daily', 'limits_unavailable'
		];
		for (const c of codes) expect(refusalLine(c), c).not.toBe(CHANNELS.generic);
	});

	it('a gone contact shows the removed line, a nameless one a label', async () => {
		const gone = view();
		gone.contact = null;
		vi.mocked(api.channelsThread).mockResolvedValue(gone);
		const { unmount } = render(Thread, { threadId: 't1' });
		expect(await screen.findByText(CHANNELS.contactRemoved)).toBeInTheDocument();
		unmount();
		const nameless = view();
		nameless.contact = { id: 'c1', name: null };
		vi.mocked(api.channelsThread).mockResolvedValue(nameless);
		render(Thread, { threadId: 't1' });
		expect(await screen.findByText(CHANNELS.unnamedContact, { selector: 'a' })).toBeInTheDocument();
	});

	it('while the CRM is off a conversation shows the number, and on again the name', async () => {
		vi.mocked(siteOverview).mockResolvedValue(null as never);
		const said = async (on: boolean) => {
			const v = view();
			if (!on) Object.assign(v, { contact: null, contacts_on: false });
			vi.mocked(api.channelsThread).mockResolvedValue(v);
			vi.mocked(api.channelsThreads).mockResolvedValue({ items: [item('t1', on ? 'سارا' : null)] });
			const { unmount } = render(Page);
			const row = await screen.findByRole('button', { name: on ? /سارا/ : /\+989…67/ });
			await fireEvent.click(row);
			const head = await screen.findByText(on ? 'سارا' : '+989…67', { selector: 'header strong *' });
			expect(head).toBeInTheDocument();
			expect(screen.queryByText(CHANNELS.contactRemoved)).toBeNull();
			const names = [...document.querySelectorAll('button strong, header strong')].map((e) => e.textContent?.trim());
			unmount();
			return names;
		};
		expect(await said(true)).toEqual(['سارا', 'سارا']);
		expect(await said(false)).toEqual(['+989…67', '+989…67']);
		expect(await said(true)).toEqual(['سارا', 'سارا']);
	});

	it('the reply box is capped at 400 characters with a live count', async () => {
		vi.mocked(api.channelsThread).mockResolvedValue(view());
		render(Thread, { threadId: 't1' });
		const box = (await screen.findByLabelText(CHANNELS.message)) as HTMLTextAreaElement;
		expect(box.maxLength).toBe(api.MAX_BODY_CHARS);
		await fireEvent.input(box, { target: { value: 'سلام' } });
		expect(screen.getByText(phrase(CHANNELS.count, { n: 4, max: api.MAX_BODY_CHARS }))).toBeInTheDocument();
	});

	it('a refused first send still reloads the list', async () => {
		vi.mocked(api.channelsThreads).mockResolvedValue({ items: [] });
		vi.mocked(siteOverview).mockResolvedValue(null as never);
		const { listEntities } = await import('$lib/api/entities');
		vi.mocked(listEntities).mockResolvedValue({ items: [{ id: 'c1', data: { name: 'سارا', phone: '09121234567' } }] } as never);
		vi.mocked(api.channelsSend).mockResolvedValue({ thread_id: 't1', message_id: 'm1', outbox_id: null, refused: 'quiet_hours' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: CHANNELS.newConversation }));
		await fireEvent.click(await screen.findByRole('button', { name: /سارا/ }));
		await fireEvent.input(screen.getByLabelText(CHANNELS.message), { target: { value: 'سلام' } });
		const calls = vi.mocked(api.channelsThreads).mock.calls.length;
		await fireEvent.click(screen.getByRole('button', { name: CHANNELS.start }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent(CHANNELS.refusals.quiet_hours));
		expect(vi.mocked(api.channelsThreads).mock.calls.length).toBeGreaterThan(calls);
	});
});
