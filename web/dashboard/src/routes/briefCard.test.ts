import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/brief', () => ({ brief: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { NETWORK_ERROR, Problem } from '$lib/api';
import * as api from '$lib/api/brief';
import * as commands from '$lib/api/commands';
import { BRIEF as T } from '$lib/messages/brief';
import { phrase } from '$lib/phrase';
import { OVERVIEW } from '$lib/messages/overview';
import { INBOX } from './inbox/messages';
import BriefCard from './BriefCard.svelte';

const quiet: api.Brief = { enabled: true, can_leave: true, no_provider: false, waiting: 0, lines: [], done: null, proposal: null };

const call = (approve: boolean) => ({ command: 'proposal.decide', input: { id: 'p1', approve } });
const proposal: api.BriefProposal = {
	id: 'p1',
	text: 'سلام. درخواست شما رسیده است. چه زمانی با شما تماس بگیریم؟',
	kind: 'lead',
	channel: 'sms',
	days: 2,
	name: 'نمونه',
	phone: '09120000000',
	held: null,
	approve: call(true),
	reject: call(false)
};
const busyDay: api.Brief = {
	...quiet,
	waiting: 1,
	lines: [
		{ text: '۲ درخواست بی‌پاسخ، قدیمی‌ترین ۱ روز', path: '/e/lead?status=new' },
		{ text: '۳ نوبت امروز', path: '/appointments' },
		{ text: '۱ مورد در صندوق تأیید', path: '/inbox' }
	],
	proposal
};

const show = async (data: api.Brief, warned = false) => {
	vi.mocked(api.brief).mockResolvedValue(data);
	render(BriefCard, { props: { warned } });
	return screen.findByTestId('brief');
};

beforeEach(() => vi.resetAllMocks());

describe('the daily brief card', () => {
	it('draws nothing while the brief is off or cannot be read', async () => {
		vi.mocked(api.brief).mockResolvedValue({ ...quiet, enabled: false });
		render(BriefCard);
		await waitFor(() => expect(api.brief).toHaveBeenCalled());
		expect(screen.queryByTestId('brief')).not.toBeInTheDocument();
		vi.mocked(api.brief).mockRejectedValue(new Problem({ status: 403, title: '', detail: '', code: 'auth.forbidden' }));
		render(BriefCard);
		await waitFor(() => expect(api.brief).toHaveBeenCalledTimes(2));
		expect(screen.queryByTestId('brief')).not.toBeInTheDocument();
	});

	it('says one sentence on a quiet day', async () => {
		const card = await show(quiet);
		expect(card).toHaveTextContent(T.quiet);
		expect(card.querySelector('ul')).toBeNull();
		expect(screen.queryByTestId('brief-proposal')).not.toBeInTheDocument();
	});

	it('links each line to its screen and shows the card’s receiver and text', async () => {
		const card = await show(busyDay);
		expect([...card.querySelectorAll('li a')].map((a) => a.getAttribute('href'))).toEqual([
			'/admin/e/lead?status=new',
			'/admin/appointments'
		]);
		const block = screen.getByTestId('brief-proposal');
		expect(block).toHaveTextContent('نمونه');
		expect(block).toHaveTextContent('09120000000');
		expect(block).toHaveTextContent(proposal.text);
		expect(card).not.toHaveTextContent(T.quiet);
	});

	it.each([
		['lead', 'sms', 2, T.to.sms, phrase(T.why.lead, { days: 2 }), INBOX.send],
		['booking', 'sms', 1, T.to.sms, T.why.tomorrow, T.approveBooking],
		['booking', 'sms', 0, T.to.sms, T.why.today, T.approveBooking],
		['offer', 'bale', 0, T.to.bale, T.why.offer, INBOX.send]
	] as const)('words a %s card from its rule (%s, %i days)', async (kind, channel, days, to, why, button) => {
		await show({ ...busyDay, proposal: { ...proposal, kind, channel, days } });
		const block = screen.getByTestId('brief-proposal');
		expect(block).toHaveTextContent(`${to} نمونه`);
		expect(block).toHaveTextContent(why);
		expect(screen.getByRole('button', { name: button })).toBeInTheDocument();
	});

	it('links to the card in the inbox to edit the text', async () => {
		await show(busyDay);
		expect(screen.getByRole('link', { name: T.edit })).toHaveAttribute('href', '/admin/inbox#item-proposal-p1');
	});

	it('leaves out the inbox count when the one item is the card below', async () => {
		const card = await show(busyDay);
		expect(card).not.toHaveTextContent('در صندوق تأیید');
		expect(card.querySelectorAll('li')).toHaveLength(2);
	});

	it('counts only the other items when there are more', async () => {
		const card = await show({ ...busyDay, waiting: 3 });
		expect(card).toHaveTextContent(phrase(T.others, { n: 2 }));
		expect(card).not.toHaveTextContent('۱ مورد در صندوق تأیید');
	});

	it.each([
		['sent', INBOX.send, true, T.done.sent],
		['set_aside', INBOX.setAside, false, T.done.set_aside]
	] as const)('after a press says %s and takes the buttons away', async (done, label, approve, words) => {
		await show(busyDay);
		vi.mocked(api.brief).mockResolvedValue({ ...quiet, done });
		await fireEvent.click(screen.getByRole('button', { name: label }));
		expect(commands.runCommand).toHaveBeenCalledWith('proposal.decide', { id: 'p1', approve });
		expect(await screen.findByRole('status')).toHaveTextContent(words);
		expect(screen.queryByRole('button')).not.toBeInTheDocument();
		expect(screen.queryByTestId('brief-proposal')).not.toBeInTheDocument();
	});

	it('still says it after a reload, without calling the day quiet', async () => {
		const card = await show({ ...quiet, done: 'set_aside' });
		expect(card).toHaveTextContent(T.done.set_aside);
		expect(card).not.toHaveTextContent(T.quiet);
		expect(screen.queryByRole('button')).not.toBeInTheDocument();
	});

	it('keeps what happened when the card cannot be read again', async () => {
		await show(busyDay);
		vi.mocked(api.brief).mockRejectedValue(new Error('down'));
		await fireEvent.click(screen.getByRole('button', { name: INBOX.send }));
		expect(await screen.findByRole('status')).toHaveTextContent(T.done.sent);
		expect(screen.queryByRole('button')).not.toBeInTheDocument();
	});

	const refused = (code: string) =>
		new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '': code } });

	it.each([
		['the sending rules', refused('quiet_hours'), INBOX.heldWhy.quiet_hours],
		['a case that moved on', refused('stale'), INBOX.notSent],
		['no connection', new TypeError('offline'), NETWORK_ERROR]
	])('gives the reason and keeps the buttons on %s', async (_, error, words) => {
		await show(busyDay);
		vi.mocked(commands.runCommand).mockRejectedValue(error);
		await fireEvent.click(screen.getByRole('button', { name: INBOX.send }));
		expect(await screen.findByRole('alert')).toHaveTextContent(words);
		expect(screen.getByRole('button', { name: INBOX.send })).toBeEnabled();
		expect(screen.getByRole('button', { name: INBOX.setAside })).toBeEnabled();
		expect(screen.queryByRole('status')).not.toBeInTheDocument();
	});

	it('runs once on a double press', async () => {
		await show(busyDay);
		let finish = () => {};
		vi.mocked(commands.runCommand).mockReturnValue(new Promise<void>((r) => (finish = r)));
		const send = screen.getByRole('button', { name: INBOX.send });
		void fireEvent.click(send);
		void fireEvent.click(send);
		await fireEvent.click(screen.getByRole('button', { name: INBOX.setAside }));
		finish();
		expect(commands.runCommand).toHaveBeenCalledTimes(1);
	});

	it('says with the home page’s own words that it cannot leave, once', async () => {
		const card = await show({ ...quiet, can_leave: false });
		expect(card).toHaveTextContent(OVERVIEW.alertsAsk);
		expect(screen.getByRole('link', { name: OVERVIEW.alertsAsk })).toHaveAttribute('href', '/admin/settings/notify');
	});

	it('says the missing SMS service is ours', async () => {
		const card = await show({ ...quiet, can_leave: false, no_provider: true });
		expect(card).toHaveTextContent(OVERVIEW.alertsOurs);
	});

	it('adds no second warning when the page already shows one', async () => {
		await show({ ...quiet, can_leave: false }, true);
		expect(screen.queryByTestId('brief-unsent')).not.toBeInTheDocument();
	});
});
