import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/notices', async (orig) => {
	const real = await orig<typeof import('$lib/api/notices')>();
	return { ...real, notices: vi.fn(), addNotice: vi.fn(), testNotice: vi.fn(), removeNotice: vi.fn() };
});

import * as api from '$lib/api/notices';
import { NOTICES } from '$lib/messages/notices';
import Page from './+page.svelte';

const one = (over: Partial<api.Notice> = {}): api.Notice => ({
	id: 'n1',
	url: 'https://example.com/hook',
	events: ['lead.created'],
	created_at: '2026-12-20T10:00:00.000Z',
	failed: 0,
	last: null,
	off: null,
	...over
});

beforeEach(() => {
	vi.resetAllMocks();
});

describe('notice addresses', () => {
	it('adds an address and shows its secret once', async () => {
		vi.mocked(api.notices).mockResolvedValueOnce({ notices: [] }).mockResolvedValue({ notices: [one()] });
		vi.mocked(api.addNotice).mockResolvedValue({ id: 'n1', secret: 'made-up-secret' });
		render(Page);
		await screen.findByTestId('empty');
		await fireEvent.input(document.getElementById('notice-url') as HTMLInputElement, { target: { value: 'https://example.com/hook' } });
		await fireEvent.click(screen.getByRole('button', { name: NOTICES.add }));
		expect(api.addNotice).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByLabelText(NOTICES.events['lead.created']));
		await fireEvent.click(screen.getByRole('button', { name: NOTICES.add }));
		expect((await screen.findByTestId('fresh-secret')).textContent).toContain('made-up-secret');
		expect(api.addNotice).toHaveBeenCalledWith('https://example.com/hook', ['lead.created']);
		await fireEvent.click(screen.getByRole('button', { name: NOTICES.done }));
		expect(screen.queryByTestId('fresh')).toBeNull();
	});

	it('shows how the last notice ended and sends a test', async () => {
		vi.mocked(api.notices).mockResolvedValue({
			notices: [one({ last: { event: 'test', at: '2026-12-21T10:00:00.000Z', state: 'failed', tries: 1 } })]
		});
		vi.mocked(api.testNotice).mockResolvedValue({ queued: true });
		render(Page);
		expect((await screen.findByTestId('last')).textContent).toContain(NOTICES.failed);
		await fireEvent.click(screen.getByRole('button', { name: NOTICES.test }));
		await screen.findByText(NOTICES.testQueued);
		expect(api.testNotice).toHaveBeenCalledWith('n1');
	});

	it('says why the site switched an address off, and offers no test', async () => {
		vi.mocked(api.notices).mockResolvedValue({ notices: [one({ off: 'failures' })] });
		render(Page);
		expect((await screen.findByTestId('off')).textContent).toContain(NOTICES.why.failures);
		expect(screen.queryByRole('button', { name: NOTICES.test })).toBeNull();
		expect(screen.getByRole('button', { name: NOTICES.drop })).toBeTruthy();
	});

	it('switches an address off only after a second tap', async () => {
		vi.mocked(api.notices).mockResolvedValue({ notices: [one()] });
		vi.mocked(api.removeNotice).mockResolvedValue({ removed: true });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: NOTICES.off }));
		expect(api.removeNotice).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: NOTICES.offYes }));
		await waitFor(() => expect(screen.getByTestId('empty')).toBeTruthy());
		expect(api.removeNotice).toHaveBeenCalledWith('n1');
	});
});
