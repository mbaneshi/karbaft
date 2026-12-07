import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api', async (orig) => {
	const real = await orig<typeof import('$lib/api')>();
	return { ...real, approveChangeset: vi.fn(), rejectChangeset: vi.fn() };
});

import * as api from '$lib/api';
import ChangesetCard from './ChangesetCard.svelte';
import type { ChangesetView } from './types';

const page = (title: string) => ({
	slug: 'home',
	title: 'خانه',
	published: true,
	doc: { sections: [{ blocks: [{ id: 'hero', type: 'hero', props: { title } }] }] }
});
const view = (over: Partial<ChangesetView> = {}): ChangesetView => ({
	id: 'c1',
	status: 'proposed',
	summary: 'تغییر عنوان',
	changes: [{ page_id: 'p1', slug: 'home', base_version: 1, before: page('قدیمی'), after: page('جدید') }],
	stale: false,
	...over
});

beforeEach(() => vi.resetAllMocks());

describe('ChangesetCard', () => {
	it('renders before/after for a changed hero title', () => {
		render(ChangesetCard, { changeset: view() });
		expect(screen.getByText('قدیمی')).toBeInTheDocument();
		expect(screen.getByText('جدید')).toBeInTheDocument();
		expect(screen.getByText('تغییر عنوان')).toBeInTheDocument();
		const link = screen.getByRole('link', { name: 'پیش‌نمایش' });
		expect(link).toHaveAttribute('href', '/v1/changesets/c1/preview/p1');
		expect(link).toHaveAttribute('target', '_blank');
	});

	it('approve calls api and shows published state', async () => {
		vi.mocked(api.approveChangeset).mockResolvedValue(view({ status: 'approved' }));
		render(ChangesetCard, { changeset: view() });
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		await waitFor(() => expect(screen.getByText(/منتشر شد/)).toBeInTheDocument());
		expect(api.approveChangeset).toHaveBeenCalledWith('c1');
		expect(screen.getByRole('link', { name: 'دیدن صفحه' })).toHaveAttribute('href', '/');
	});

	it('stale shows Persian message and keeps buttons', async () => {
		vi.mocked(api.approveChangeset).mockRejectedValue(
			new api.Problem({ status: 409, title: 'x', detail: 'x', code: 'changeset.stale' })
		);
		render(ChangesetCard, { changeset: view() });
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		await waitFor(() =>
			expect(screen.getByRole('alert')).toHaveTextContent('صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.')
		);
		expect(screen.getByRole('button', { name: 'تأیید و انتشار' })).toBeInTheDocument();
		expect(screen.getByRole('button', { name: 'رد' })).toBeInTheDocument();
	});

	it('shows the stale message up front', () => {
		render(ChangesetCard, { changeset: view({ stale: true }) });
		expect(screen.getByRole('alert')).toBeInTheDocument();
	});
});
