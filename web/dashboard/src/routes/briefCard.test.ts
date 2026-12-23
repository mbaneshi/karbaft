import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/brief', () => ({ brief: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { Problem } from '$lib/api';
import * as api from '$lib/api/brief';
import * as commands from '$lib/api/commands';
import { BRIEF as T } from '$lib/messages/brief';
import { OVERVIEW } from '$lib/messages/overview';
import { INBOX } from './inbox/messages';
import BriefCard from './BriefCard.svelte';

const quiet: api.Brief = { enabled: true, can_leave: true, no_provider: false, lines: [], proposal: null };

const call = (approve: boolean) => ({ command: 'proposal.decide', input: { id: 'p1', approve } });
const proposal: api.BriefProposal = {
	id: 'p1',
	text: 'سلام. درخواست شما رسیده است. چه زمانی با شما تماس بگیریم؟',
	name: 'نمونه',
	phone: '09120000000',
	held: null,
	approve: call(true),
	reject: call(false)
};
const busyDay: api.Brief = {
	...quiet,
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
			'/admin/appointments',
			'/admin/inbox'
		]);
		const block = screen.getByTestId('brief-proposal');
		expect(block).toHaveTextContent('نمونه');
		expect(block).toHaveTextContent('09120000000');
		expect(block).toHaveTextContent(proposal.text);
		expect(card).not.toHaveTextContent(T.quiet);
	});

	it.each([
		['approve', INBOX.send, true],
		['reject', INBOX.setAside, false]
	])('runs the inbox’s own %s call and reads again', async (_, label, approve) => {
		await show(busyDay);
		vi.mocked(api.brief).mockResolvedValue(quiet);
		await fireEvent.click(screen.getByRole('button', { name: label }));
		expect(commands.runCommand).toHaveBeenCalledWith('proposal.decide', { id: 'p1', approve });
		await waitFor(() => expect(screen.queryByTestId('brief-proposal')).not.toBeInTheDocument());
	});

	it('says nothing left when the tap is refused', async () => {
		await show(busyDay);
		vi.mocked(commands.runCommand).mockRejectedValue(new Problem({ status: 422, title: '', detail: '', code: 'stale' }));
		await fireEvent.click(screen.getByRole('button', { name: INBOX.send }));
		expect(await screen.findByRole('alert')).toHaveTextContent(INBOX.notSent);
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
