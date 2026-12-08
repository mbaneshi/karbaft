import { render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/analytics', async (orig) => {
	const real = await orig<typeof import('$lib/api/analytics')>();
	return { ...real, analytics: vi.fn() };
});

import * as api from '$lib/api/analytics';
import { jalaliDay } from '$lib/jalali';
import { ANALYTICS } from '$lib/messages/analytics';
import Page from './+page.svelte';

const report: api.AnalyticsReport = {
	days: 30,
	total: 12,
	per_day: [
		{ day: '2026-12-06', views: 5 },
		{ day: '2026-12-07', views: 7 }
	],
	top_pages: [{ path: '/blog/x', views: 9 }],
	top_referrers: [{ host: 't.me', views: 4 }],
	dropped: 0
};

beforeEach(() => vi.resetAllMocks());

describe('analytics page', () => {
	it('shows the total, pages, referrers and Jalali day labels', async () => {
		vi.mocked(api.analytics).mockResolvedValue(report);
		render(Page);
		await waitFor(() => expect(screen.getByTestId('total')).toHaveTextContent('۱۲'));
		expect(api.analytics).toHaveBeenCalledWith(30);
		expect(screen.getByText('/blog/x')).toBeInTheDocument();
		expect(screen.getByText('t.me')).toBeInTheDocument();
		expect(screen.getByText(jalaliDay('2026-12-07'))).toBeInTheDocument();
		expect(jalaliDay('2026-12-07')).toMatch(/[۰-۹]/);
	});

	it('says so when there are no views', async () => {
		vi.mocked(api.analytics).mockResolvedValue({ ...report, total: 0, top_pages: [], top_referrers: [] });
		render(Page);
		await waitFor(() => expect(screen.getByText(ANALYTICS.none)).toBeInTheDocument());
	});

	it('shows an error when the request fails', async () => {
		vi.mocked(api.analytics).mockRejectedValue(new Error('offline'));
		render(Page);
		await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
	});
});
