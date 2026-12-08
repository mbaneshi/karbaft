import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { bound } from '$lib/testing/reactive.svelte';
import DatePicker from './DatePicker.svelte';
import DateRangePicker from './DateRangePicker.svelte';
import JalaliCalendar from './JalaliCalendar.svelte';

function calendar(props: Record<string, unknown>) {
	const onselect = vi.fn();
	const wrap = document.createElement('div');
	wrap.dir = 'rtl';
	document.body.append(wrap);
	render(JalaliCalendar, { target: wrap, props: { label: 'تاریخ', onselect, ...props } });
	return onselect;
}
const focusedDay = () => document.querySelector<HTMLButtonElement>('button[data-focused="true"]')!;

describe('JalaliCalendar', () => {
	it('shows the Jalali month with Persian digits and a Saturday-first week', () => {
		calendar({ value: '2026-12-08' });
		expect(screen.getByText('آذر ۱۴۰۵')).toBeInTheDocument();
		expect(screen.getAllByRole('columnheader')[0]).toHaveTextContent('ش');
		const picked = screen.getByRole('button', { name: 'سه‌شنبه ۱۷ آذر ۱۴۰۵' });
		expect(picked).toHaveTextContent('۱۷');
		expect(picked.closest('td')).toHaveAttribute('aria-selected', 'true');
		expect(picked).toHaveAttribute('tabindex', '0');
	});

	it('in RTL, Arrow Left is the next day and Arrow Right the previous', async () => {
		calendar({ value: '2026-12-08' });
		await fireEvent.keyDown(focusedDay(), { key: 'ArrowLeft' });
		await waitFor(() => expect(focusedDay()).toHaveTextContent('۱۸'));
		expect(document.activeElement).toBe(focusedDay());
		await fireEvent.keyDown(focusedDay(), { key: 'ArrowRight' });
		await fireEvent.keyDown(focusedDay(), { key: 'ArrowRight' });
		await waitFor(() => expect(focusedDay()).toHaveTextContent('۱۶'));
	});

	it('moves by week, to the week ends, by month and year', async () => {
		calendar({ value: '2026-12-08' }); // Tuesday 17 Azar
		await fireEvent.keyDown(focusedDay(), { key: 'ArrowUp' });
		await waitFor(() => expect(focusedDay()).toHaveTextContent('۱۰'));
		await fireEvent.keyDown(focusedDay(), { key: 'Home' });
		await waitFor(() => expect(focusedDay()).toHaveTextContent('۷')); // Saturday
		await fireEvent.keyDown(focusedDay(), { key: 'End' });
		await waitFor(() => expect(focusedDay()).toHaveTextContent('۱۳')); // Friday
		await fireEvent.keyDown(focusedDay(), { key: 'PageDown' });
		await waitFor(() => expect(screen.getByText('دی ۱۴۰۵')).toBeInTheDocument());
		await fireEvent.keyDown(focusedDay(), { key: 'PageUp', shiftKey: true });
		await waitFor(() => expect(screen.getByText('دی ۱۴۰۴')).toBeInTheDocument());
	});

	it('picks with Enter and click, as Gregorian days', async () => {
		const onselect = calendar({ value: '2026-12-08' });
		await fireEvent.keyDown(focusedDay(), { key: 'Enter' });
		expect(onselect).toHaveBeenLastCalledWith('2026-12-08');
		await fireEvent.click(screen.getByRole('button', { name: 'شنبه ۱ آذر ۱۴۰۵'.replace('شنبه', 'یکشنبه') }));
		expect(onselect).toHaveBeenLastCalledWith('2026-11-22');
	});

	it('disables days outside min and max', () => {
		calendar({ value: '2026-12-08', min: '2026-12-05', max: '2026-12-10' });
		expect(screen.getByRole('button', { name: /^\S+ ۱۳ آذر/ })).toBeDisabled();
		expect(screen.getByRole('button', { name: /^\S+ ۱۵ آذر/ })).toBeEnabled();
		expect(screen.getByRole('button', { name: /^\S+ ۲۰ آذر/ })).toBeDisabled();
	});

	it('pages months with the header buttons', async () => {
		calendar({ value: '2026-12-08' });
		await fireEvent.click(screen.getByRole('button', { name: 'ماه بعد' }));
		expect(screen.getByText('دی ۱۴۰۵')).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: 'ماه قبل' }));
		await fireEvent.click(screen.getByRole('button', { name: 'ماه قبل' }));
		expect(screen.getByText('آبان ۱۴۰۵')).toBeInTheDocument();
	});

	it('shades the days inside a range', () => {
		calendar({ rangeStart: '2026-12-01', rangeEnd: '2026-12-08' });
		expect(screen.getByRole('button', { name: /^\S+ ۱۰ آذر/ })).toHaveClass('selected');
		expect(screen.getByRole('button', { name: /^\S+ ۱۴ آذر/ })).toHaveClass('between');
		expect(screen.getByRole('button', { name: /^\S+ ۱۸ آذر/ })).not.toHaveClass('between');
	});
});

describe('DatePicker and DateRangePicker', () => {
	it('show the value as a Persian date on the labelled trigger', () => {
		render(DatePicker, bound('2026-12-08' as string | null, { id: 'd', label: 'تاریخ' }));
		expect(screen.getByLabelText('تاریخ')).toHaveTextContent('۱۷ آذر ۱۴۰۵');
	});

	it('prompt when empty', () => {
		render(DatePicker, bound(null as string | null, { id: 'd', label: 'تاریخ' }));
		expect(screen.getByLabelText('تاریخ')).toHaveTextContent('انتخاب تاریخ');
	});

	it('range shows from and to', () => {
		render(DateRangePicker, bound({ start: '2026-12-01', end: '2026-12-08' }, { id: 'r', label: 'بازه' }));
		expect(screen.getByLabelText('بازه')).toHaveTextContent('از ۱۰ آذر ۱۴۰۵ تا ۱۷ آذر ۱۴۰۵');
	});
});
