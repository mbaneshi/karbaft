import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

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

describe.each([
	['the page', false],
	['its document', true]
])('failed messages page: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem('karb.screens.tree', '1') : localStorage.removeItem('karb.screens.tree')));
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('has exactly one main heading', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({ items: [failure('a')], total: 1, waiting: 0, waiting_since: null });
		render(Page);
		await screen.findByTestId('total');
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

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

	it('says when it is not known whether a message arrived, before sending it again', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({
			items: [{ ...failure('k'), unknown: true }, failure('f')],
			total: 2,
			waiting: 0,
			waiting_since: null
		});
		render(Page);
		// Only the one without an answer, and it can still be sent again.
		expect(await screen.findAllByText(OUTBOX.notKnown)).toHaveLength(1);
		expect(screen.getAllByText(OUTBOX.askFirst)).toHaveLength(1);
		expect(screen.getAllByRole('button', { name: OUTBOX.retry })).toHaveLength(2);
	});

	it('says a text was not received and why, and offers no second one', async () => {
		vi.mocked(api.outboxFailures).mockResolvedValue({
			items: [{ ...failure('u', false), channel: 'sms', error: null, undelivered: true, why: 'kavenegar:11' }],
			total: 0,
			undelivered: 1,
			waiting: 0,
			waiting_since: null
		});
		render(Page);
		await waitFor(() => expect(screen.getByTestId('undelivered')).toHaveTextContent(OUTBOX.undelivered(1)));
		expect(screen.queryByTestId('total')).toBeNull();
		expect(screen.getByText(OUTBOX.notArrived)).toBeInTheDocument();
		expect(document.body.textContent).toContain('شاید گوشی خاموش');
		expect(screen.getByText(OUTBOX.noResend)).toBeInTheDocument();
		expect(screen.queryByText(OUTBOX.expired)).toBeNull();
		expect(screen.queryByRole('button', { name: OUTBOX.retry })).toBeNull();
	});
});
