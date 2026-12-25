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

const ctx = (types: string[]) => ({ entities: types.map((type) => ({ type }) as EntityInfo), groups: [] as Group[], perms: ['*:*'], controlRoom: false });

function view(): api.ThreadView {
	const thread = { id: 't1', channel: 'sms', contact_id: 'c1', contact_name: 'سارا', address_masked: '…567', state: 'open', unread: 0, last_at: '2026-12-25T10:00:00Z', last_preview_masked: null } as api.ThreadItem;
	return {
		thread,
		contact: { id: 'c1', name: 'سارا' },
		messages: [{ id: 'm1', direction: 'out', origin: 'human', body: 'سلام', at: '2026-12-25T10:00:00Z', stage: 'delivered', why: null, refused: null }]
	};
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
		await waitFor(() => expect(screen.getByText(CHANNELS.smsChip(false))).toBeInTheDocument());
		expect(screen.getByText(CHANNELS.baleChip(true))).toBeInTheDocument();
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
		vi.mocked(api.channelsThreads).mockResolvedValue({ items: [view().thread, other.thread].map((t, i) => ({ ...t, contact_name: i ? 'علی' : 'سارا' })) });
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
});
