import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/plans', async (orig) => {
	const real = await orig<typeof import('$lib/api/plans')>();
	return { ...real, plans: vi.fn(), savePlan: vi.fn(), purchases: vi.fn(), refundPurchase: vi.fn() };
});

import * as api from '$lib/api/plans';
import { Problem } from '$lib/api';
import { PLANS, quotaLines, toman } from '$lib/messages/plans';
import Page from './+page.svelte';

function plan(over: Partial<api.Plan> = {}): api.Plan {
	return {
		id: 'p1',
		slug: 'pro',
		name: 'حرفه‌ای',
		description: 'برای تیم‌ها',
		price_rial: 1_500_000,
		duration_days: 30,
		quotas: { storage_bytes: 10_000_000_000, seats: 3 },
		active: true,
		position: 0,
		version: 1,
		created_at: '2026-12-07T10:00:00.000Z',
		updated_at: '2026-12-07T10:00:00.000Z',
		...over
	};
}

function purchase(over: Partial<api.Purchase> = {}): api.Purchase {
	return {
		id: 'u1',
		at: '2026-12-07T10:00:00.000Z',
		subject_id: 'subject-1',
		plan_id: 'p1',
		plan_name: 'حرفه‌ای',
		amount_rial: 1_500_000,
		duration_days: 30,
		quotas: {},
		status: 'paid',
		receipt_no: 1,
		paid_at: '2026-12-07T10:01:00.000Z',
		ref_number: '12312',
		refund_rial: null,
		refunded_at: null,
		refund_note: null,
		einvoice_ref: null,
		starts_at: '2026-12-07T10:01:00.000Z',
		expires_at: '2027-01-06T10:01:00.000Z',
		...over
	};
}

beforeEach(() => vi.resetAllMocks());

describe('money and quota copy', () => {
	it('shows rials as toman and names known quotas', () => {
		expect(toman(1_500_000)).toBe('۱۵۰٬۰۰۰ تومان');
		expect(quotaLines({ storage_bytes: 2_000_000_000, max_file_bytes: 500_000_000, x: 2 })).toEqual([
			'فضای ذخیره: ۲ گیگابایت',
			'بزرگ‌ترین فایل: ۵۰۰ مگابایت',
			'x: ۲'
		]);
	});
});

describe('plans screen', () => {
	it('lists plans with toman prices and quotas', async () => {
		vi.mocked(api.plans).mockResolvedValue({ items: [plan(), plan({ id: 'p2', name: 'قدیمی', active: false })] });
		render(Page);
		await screen.findByText('حرفه‌ای');
		expect(screen.getAllByText(toman(1_500_000)).length).toBe(2);
		expect(screen.getAllByText('فضای ذخیره: ۱۰ گیگابایت').length).toBe(2);
		expect(screen.getByText(PLANS.archived)).toBeInTheDocument();
	});

	it('shows the empty state', async () => {
		vi.mocked(api.plans).mockResolvedValue({ items: [] });
		render(Page);
		await waitFor(() => expect(screen.getByTestId('empty')).toHaveTextContent(PLANS.empty));
	});

	it('creates a plan in toman and gigabytes, sending rials and bytes', async () => {
		vi.mocked(api.plans).mockResolvedValue({ items: [] });
		vi.mocked(api.savePlan).mockResolvedValue(plan());
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: PLANS.add }));
		const dialog = await screen.findByRole('dialog');
		const q = within(dialog);
		await fireEvent.input(q.getByLabelText(PLANS.form.name, { exact: false }), { target: { value: 'حرفه‌ای' } });
		await fireEvent.input(q.getByLabelText(PLANS.form.slug, { exact: false }), { target: { value: 'pro' } });
		const num = async (label: string, v: string) => {
			const el = q.getByLabelText(label, { exact: false });
			await fireEvent.input(el, { target: { value: v } });
			await fireEvent.blur(el);
		};
		await num(PLANS.form.price, '150000');
		await num(PLANS.form.storage, '10');
		await fireEvent.click(q.getByRole('button', { name: PLANS.form.save }));
		await waitFor(() => expect(api.savePlan).toHaveBeenCalled());
		expect(vi.mocked(api.savePlan).mock.calls[0][0]).toMatchObject({
			slug: 'pro',
			name: 'حرفه‌ای',
			price_rial: 1_500_000,
			duration_days: 30,
			quotas: { storage_bytes: 10_000_000_000 },
			active: true
		});
	});

	it('shows a taken slug on its field', async () => {
		vi.mocked(api.plans).mockResolvedValue({ items: [plan()] });
		vi.mocked(api.savePlan).mockRejectedValue(
			new Problem({ status: 422, title: 'x', detail: 'x', code: 'validation.failed', error_codes: { '/slug': 'taken' } })
		);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: PLANS.edit }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: PLANS.form.save }));
		expect(vi.mocked(api.savePlan).mock.calls[0][0]).toMatchObject({ id: 'p1', version: 1 });
		await within(dialog).findByText('طرح دیگری همین نشانی را دارد.');
	});

	it('lists purchases and records a refund', async () => {
		vi.mocked(api.plans).mockResolvedValue({ items: [plan()] });
		vi.mocked(api.purchases).mockResolvedValue({ items: [purchase()], next: null });
		vi.mocked(api.refundPurchase).mockResolvedValue(
			purchase({ status: 'refunded', refund_rial: 1_500_000, refunded_at: '2026-12-08T10:00:00.000Z' })
		);
		render(Page);
		await fireEvent.click(await screen.findByRole('tab', { name: PLANS.tabs.purchases }));
		await screen.findByText(PLANS.status.paid);
		expect(screen.getByText('subject-1')).toBeInTheDocument();
		expect(document.body.textContent).toContain('۱۴۰۵');
		await fireEvent.click(screen.getByRole('button', { name: PLANS.purchases.refund }));
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: PLANS.purchases.refundSave }));
		await waitFor(() => expect(api.refundPurchase).toHaveBeenCalledWith('u1', 1_500_000, ''));
		await screen.findByText(PLANS.status.refunded);
		expect(screen.queryByRole('button', { name: PLANS.purchases.refund })).not.toBeInTheDocument();
	});
});
