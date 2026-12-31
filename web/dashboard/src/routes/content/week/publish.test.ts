import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ getEntity: vi.fn(), updateEntity: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { getEntity, updateEntity } from '$lib/api/entities';
import { siteInfo } from '$lib/api/site';
import { Problem } from '$lib/api/core';
import { DOOR } from '$lib/door/messages';
import { KIT } from '$lib/messages/kit';
import { WEEK } from '../messages';
import type { Planned, Week } from './logic';
import Page from './+page.svelte';

const item = (state: string, channel = 'bale'): Planned => ({ id: 'i1', post_id: 'p1', channel, day: '2999-01-05', title: 'عنوان نمونه', text: 'عنوان نمونه', state });

function week(items: Planned[], extra: Partial<Week> = {}): Week {
	return { today: '2999-01-05', days: [{ day: '2999-01-05', items }], missed: [], posts: [], channel: true, handle: '@sample', ...extra };
}

/** The server's question before a send, as `docs/door-asks.md` has it. */
const question = (confirm: string, text: string) =>
	new Problem({
		status: 409,
		title: 'Conflict',
		detail: '',
		code: 'command.confirmation_needed',
		asked: { confirm, preview: { before: null, after: { channel: 'bale', handle: '@sample', text, note: 'پس گرفته نمی‌شود' } } }
	});

/**
 * Answers the week with `w` and remembers every other command. A send is asked about until it
 * brings the newest confirm; `questions` are the ones the door gives, in turn.
 */
function serve(w: Week, questions = [question('a', 'متن کانال')]) {
	let at = 0;
	vi.mocked(runCommand).mockImplementation(async (name: string, _input, options) => {
		if (name === 'content.plan.week') return w as never;
		if (name === 'content.post.send') {
			if (options?.confirm !== questions[at].asked?.confirm) throw questions[at];
			if (at + 1 < questions.length) throw questions[++at];
		}
		return {} as never;
	});
}

const sends = () => vi.mocked(runCommand).mock.calls.filter(([name]) => name === 'content.post.send');
/** The sends that carried the person's yes; without one the server runs nothing. */
const confirmed = () => sends().filter(([, , options]) => options?.confirm);
const yes = () => screen.getByRole('button', { name: WEEK.confirm });
/** The same button once it has stopped spinning. */
const ready = () => screen.findByRole('button', { name: WEEK.confirm });
const published = () =>
	vi.mocked(getEntity).mockResolvedValue({ version: 3, data: { title: 'عنوان نمونه', body: 'متن نمونه', published: true } } as never);

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: true });
	vi.mocked(getEntity).mockResolvedValue({ version: 3, data: { title: 'عنوان نمونه', body: 'متن نمونه', published: false } } as never);
	vi.mocked(updateEntity).mockResolvedValue({ version: 4 });
});

async function open() {
	await fireEvent.click(await screen.findByRole('button', { name: WEEK.publish }));
	await screen.findByTestId('publish-preview');
}

describe('publishing from the week plan', () => {
	it('shows where and what before anything goes out', async () => {
		serve(week([item('planned')]));
		render(Page);
		await open();
		const preview = screen.getByTestId('publish-preview');
		expect(preview.textContent).toContain('متن نمونه');
		expect(preview.textContent).toContain('@sample');
		expect(preview.textContent).toContain(WEEK.siteFirst);
		expect(preview.textContent).toContain(WEEK.noTakeBack);
		expect(sends()).toHaveLength(0);
		expect(updateEntity).not.toHaveBeenCalled();
	});

	it('says so on a site without a bot, and offers no send', async () => {
		vi.mocked(siteInfo).mockResolvedValue({ site_name: 's', operator_name: 'o', bale_bot: false });
		serve(week([item('planned')]));
		render(Page);
		await screen.findByText(WEEK.noBot);
		expect(screen.queryByRole('button', { name: WEEK.publish })).toBeNull();
	});

	it('shows no week it can only half describe, and asks again on a tap', async () => {
		vi.mocked(siteInfo).mockRejectedValueOnce(new Error('offline'));
		serve(week([item('planned')]));
		render(Page);
		await screen.findByRole('alert');
		expect(screen.queryByText(WEEK.noBot)).toBeNull();
		expect(screen.queryByRole('button', { name: WEEK.publish })).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: KIT.retry }));
		await screen.findByRole('button', { name: WEEK.publish });
	});

	it('publishes on the website, then shows what the door says and waits for a second yes', async () => {
		serve(week([item('planned')]));
		render(Page);
		await open();
		const button = yes();
		void fireEvent.click(button);
		void fireEvent.click(button);
		const asked = await screen.findByTestId('door-preview');
		expect(asked.textContent).toContain('متن کانال');
		expect(asked.textContent).toContain('@sample');
		expect(updateEntity).toHaveBeenCalledTimes(1);
		expect(sends()).toHaveLength(1);
		expect(confirmed()).toHaveLength(0);
		expect(sends()[0][1]).toEqual({ post_id: 'p1', post_version: 4, again: false });
		// The second tap of a double tap, arriving after the question: not an answer to it.
		await fireEvent.click(await ready(), { detail: 2 });
		expect(confirmed()).toHaveLength(0);
		await fireEvent.click(yes(), { detail: 1 });
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(confirmed()).toHaveLength(1);
		expect(confirmed()[0][2]).toEqual({ confirm: 'a' });
	});

	it('asks the door as it opens when the post is on the website, and sends once', async () => {
		published();
		serve(week([item('planned')]));
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: WEEK.publish }));
		await screen.findByTestId('door-preview');
		expect(confirmed()).toHaveLength(0);
		const button = yes();
		void fireEvent.click(button);
		void fireEvent.click(button);
		await waitFor(() => expect(confirmed()).toHaveLength(1));
		await new Promise((r) => setTimeout(r, 20));
		expect(sends()).toHaveLength(2);
		expect(updateEntity).not.toHaveBeenCalled();
	});

	it('shows a changed question again and never answers it by itself', async () => {
		published();
		serve(week([item('planned')]), [question('a', 'متن اول'), question('b', 'متن دوم')]);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: WEEK.publish }));
		await screen.findByTestId('door-preview');
		await fireEvent.click(yes());
		await screen.findByText(DOOR.changed);
		await ready();
		expect(screen.getByTestId('door-preview').textContent).toContain('متن دوم');
		await new Promise((r) => setTimeout(r, 20));
		expect(confirmed()).toHaveLength(1);
		await fireEvent.click(yes());
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(confirmed()[1][2]).toEqual({ confirm: 'b' });
	});

	it('sends after an unclear end only once the owner says they looked', async () => {
		published();
		serve(week([item('unclear')]));
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: WEEK.publish }));
		await screen.findByTestId('door-preview');
		expect(yes()).toBeDisabled();
		await fireEvent.click(screen.getByLabelText(WEEK.looked));
		await fireEvent.click(yes());
		await waitFor(() => expect(confirmed()).toHaveLength(1));
		expect(confirmed()[0][1]).toMatchObject({ again: true });
	});

	it('leads to the setup when no channel is there', async () => {
		serve(week([item('planned')], { channel: false, handle: null }));
		render(Page);
		const link = await screen.findByRole('link', { name: WEEK.noChannelButton });
		expect(link.getAttribute('href')).toContain('/e/channel_profile');
		expect(screen.queryByRole('button', { name: WEEK.publish })).toBeNull();
	});
});
