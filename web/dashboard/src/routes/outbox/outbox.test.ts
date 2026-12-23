import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/outbox', async (orig) => {
	const real = await orig<typeof import('$lib/api/outbox')>();
	return { ...real, outboxFailures: vi.fn(), retryOutbox: vi.fn() };
});

import * as api from '$lib/api/outbox';
import { Problem } from '$lib/api';
import { OUTBOX } from '$lib/messages/outbox';
import Page from './+page.svelte';

function failure(id: string, retryable = true): api.OutboxFailure {
	return {
		id,
		channel: 'bale',
		recipient: '…777',
		created_at: '2026-12-07T10:00:00.000Z',
		failed_at: '2026-12-07T16:00:00.000Z',
		attempts: 6,
		error: 'invalid recipient',
		retryable
	};
}

beforeEach(() => vi.resetAllMocks());

describe('failed messages page', () => {
	it('lists failures with Jalali dates and a masked recipient, never a body', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [failure('a')], total: 1, waiting: 0, waiting_since: null });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('total')).toHaveTextContent(OUTBOX.total(1)));
		expect(screen.getByText('…777')).toBeInTheDocument();
		expect(screen.getByText(OUTBOX.channels.bale)).toBeInTheDocument();
		// Jalali year 1405 in Persian digits.
		expect(document.body.textContent).toContain('۱۴۰۵');
		expect(screen.getByRole('button', { name: OUTBOX.retry })).toBeInTheDocument();
	});

	it('retries one message and reloads', async () => {
		vi.mocked(api.outboxFailures)
			.mockResolvedValueOnce({ items: [failure('a')], total: 1, waiting: 0, waiting_since: null })
			.mockResolvedValueOnce({ items: [], total: 0, waiting: 0, waiting_since: null });
		vi.mocked(api.retryOutbox).mockResolvedValue({ id: 'a', status: 'pending' });
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: OUTBOX.retry }));
		expect(api.retryOutbox).toHaveBeenCalledWith('a');
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(OUTBOX.retried));
		expect(screen.getByTestId('empty')).toHaveTextContent(OUTBOX.empty);
	});

	it('shows a stopped message with its reason, not as a failure and with no retry', async () => {
		const stopped = { ...failure('a', false), stopped: true, error: 'نوبت لغو شده است' };
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [stopped], total: 0, waiting: 0, waiting_since: null });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('stopped')).toHaveTextContent(OUTBOX.stopped));
		expect(screen.getByText('نوبت لغو شده است')).toBeInTheDocument();
		expect(screen.queryByTestId('total')).not.toBeInTheDocument();
		expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(OUTBOX.stoppedTitle);
		expect(document.body.textContent).not.toContain(OUTBOX.title);
		expect(screen.queryByText(OUTBOX.expired)).not.toBeInTheDocument();
		expect(screen.queryByRole('button', { name: OUTBOX.retry })).not.toBeInTheDocument();
	});

	it('offers no retry once retention removed the text', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [failure('a', false)], total: 1, waiting: 0, waiting_since: null });
		render(Page);
		await waitFor(() => expect(screen.getByText(OUTBOX.expired)).toBeInTheDocument());
		expect(screen.queryByRole('button', { name: OUTBOX.retry })).not.toBeInTheDocument();
	});

	it('explains a refused retry in Persian', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [failure('a')], total: 1, waiting: 0, waiting_since: null });
		vi.mocked(api.retryOutbox).mockRejectedValue(
			new Problem({
				status: 422,
				title: 'Invalid',
				detail: 'x',
				code: 'validation.failed',
				error_codes: { '': 'outbox.not_failed' }
			})
		);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: OUTBOX.retry }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('این پیام دیگر ناموفق نیست.'));
	});

	it('does not say all arrived while a message is waiting', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [], total: 0, waiting: 1, waiting_since: '2026-12-22T08:00:00Z' });
		render(Page);
		await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('۱ پیام هنوز فرستاده نشده'));
		expect(screen.queryByText(OUTBOX.empty)).toBeNull();
	});
});
