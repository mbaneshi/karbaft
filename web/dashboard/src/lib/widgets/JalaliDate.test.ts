import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { bound } from '$lib/testing/reactive.svelte';
import JalaliDate from './JalaliDate.svelte';
import { isoFromParts } from './jalaliDate';

describe('JalaliDate', () => {
	it('jalali_date_round_trips_iso', async () => {
		// 2026-12-12 is 21 Azar 1405.
		render(JalaliDate, bound('2026-12-12', { id: 'd', label: 'تاریخ', field: {} }));
		expect(screen.getByLabelText('سال')).toHaveTextContent('۱۴۰۵');
		expect(screen.getByLabelText('ماه')).toHaveTextContent('آذر');
		expect(screen.getByLabelText('روز')).toHaveTextContent('۲۱');
		expect(isoFromParts(1405, 9, 21)).toBe('2026-12-12');
		expect(isoFromParts(1403, 12, 30)).toBe('2025-03-20');
	});

	it('clamps the day when the month is shorter, and picking writes the ISO value', async () => {
		expect(isoFromParts(1405, 7, 31)).toBe(isoFromParts(1405, 7, 30));
		const props = bound('2026-12-12' as string | null, { id: 'd2', label: 'تاریخ', field: {} });
		render(JalaliDate, props);
		await fireEvent.click(screen.getByLabelText('روز'));
		const day = await screen.findByRole('option', { name: '۲۵' });
		await fireEvent.pointerUp(day);
		await fireEvent.click(day);
		await waitFor(() => expect(props.value).toBe('2026-12-16'));
	});

	it('shows empty selects for no value', () => {
		render(JalaliDate, bound(null as string | null, { id: 'd3', label: 'تاریخ', field: {} }));
		expect(screen.getByLabelText('ماه')).toHaveTextContent('انتخاب کنید');
	});
});
