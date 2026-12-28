import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ getEntity: vi.fn(), updateEntity: vi.fn() }));

import { runCommand } from '$lib/api/commands';
import { getEntity, updateEntity } from '$lib/api/entities';
import { siteInfo } from '$lib/api/site';
import { KIT } from '$lib/messages/kit';
import { WEEK } from '../messages';
import type { Planned, Week } from './logic';
import Page from './+page.svelte';

const item = (state: string, channel = 'bale'): Planned => ({ id: 'i1', post_id: 'p1', channel, day: '2999-01-05', title: 'عنوان نمونه', text: 'عنوان نمونه', state });

function week(items: Planned[], extra: Partial<Week> = {}): Week {
	return { today: '2999-01-05', days: [{ day: '2999-01-05', items }], missed: [], posts: [], channel: true, handle: '@sample', ...extra };
}

/** Answers the week with `w` and remembers every other command. */
function serve(w: Week) {
	vi.mocked(runCommand).mockImplementation(async (name: string) => (name === 'content.plan.week' ? w : {}) as never);
}

const sends = () => vi.mocked(runCommand).mock.calls.filter(([name]) => name === 'content.post.send');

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

	it('sends once for a double tap, naming the version it published', async () => {
		serve(week([item('planned')]));
		render(Page);
		await open();
		const confirm = screen.getByRole('button', { name: WEEK.confirm });
		void fireEvent.click(confirm);
		void fireEvent.click(confirm);
		await waitFor(() => expect(sends()).toHaveLength(1));
		await new Promise((r) => setTimeout(r, 20));
		expect(sends()).toHaveLength(1);
		expect(updateEntity).toHaveBeenCalledTimes(1);
		expect(sends()[0][1]).toEqual({ post_id: 'p1', post_version: 4, again: false });
	});

	it('sends after an unclear end only once the owner says they looked', async () => {
		serve(week([item('unclear')]));
		render(Page);
		await open();
		const confirm = screen.getByRole('button', { name: WEEK.confirm });
		expect(confirm).toBeDisabled();
		await fireEvent.click(screen.getByLabelText(WEEK.looked));
		await fireEvent.click(confirm);
		await waitFor(() => expect(sends()).toHaveLength(1));
		expect(sends()[0][1]).toMatchObject({ again: true });
	});

	it('leads to the setup when no channel is there', async () => {
		serve(week([item('planned')], { channel: false, handle: null }));
		render(Page);
		const link = await screen.findByRole('link', { name: WEEK.noChannelButton });
		expect(link.getAttribute('href')).toContain('/e/channel_profile');
		expect(screen.queryByRole('button', { name: WEEK.publish })).toBeNull();
	});
});
