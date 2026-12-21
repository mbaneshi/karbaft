import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import DateTime from './DateTime.svelte';
import { knownTz, toLocal, toUtc } from './datetime';
import { UI } from '$lib/messages/ui';

describe('datetime arithmetic', () => {
	it('reads a UTC instant in the site timezone', () => {
		// 12:22 UTC is 15:52 in Tehran (UTC+3:30, no DST since 1402).
		expect(toLocal('2026-12-07T12:22:55.569Z', 'Asia/Tehran')).toEqual({ day: '2026-12-07', hour: 15, minute: 52 });
		// late evening UTC is already the next day in Tehran
		expect(toLocal('2026-12-07T21:00:00.000Z', 'Asia/Tehran')?.day).toBe('2026-12-08');
	});

	it('writes UTC back, in the server format', () => {
		expect(toUtc({ day: '2026-12-08', hour: 0, minute: 30 }, 'Asia/Tehran')).toBe('2026-12-07T21:00:00.000Z');
	});

	it('round-trips to the minute', () => {
		const l = toLocal('2026-03-20T20:15:00.000Z', 'Asia/Tehran')!;
		expect(toUtc(l, 'Asia/Tehran')).toBe('2026-03-20T20:15:00.000Z');
	});

	it('treats empty or broken values as unset, and unknown zones as Tehran', () => {
		expect(toLocal('', 'Asia/Tehran')).toBeNull();
		expect(toLocal('not a date', 'Asia/Tehran')).toBeNull();
		expect(knownTz('Mars/Olympus')).toBe('Asia/Tehran');
		expect(knownTz('Europe/Berlin')).toBe('Europe/Berlin');
	});
});

describe('DateTime widget', () => {
	const field = { type: ['string', 'null'], 'x-widget': 'datetime', 'x-timezone': 'Asia/Tehran' };

	it('shows the Jalali day and the local time in Persian digits, never the ISO value', () => {
		const { container } = render(DateTime, { id: 'f-at', label: 'زمان انتشار', field, value: '2026-12-07T12:22:55.569Z' });
		expect(screen.getByLabelText('زمان انتشار')).toHaveTextContent('۱۶ آذر ۱۴۰۵');
		expect(screen.getByLabelText(UI.hour)).toHaveTextContent('۱۵');
		expect(screen.getByLabelText(UI.minute)).toHaveTextContent('۵۲');
		expect(screen.getByText(UI.timeInIran)).toBeInTheDocument();
		expect(container.textContent).not.toContain('2026-12-07T');
	});

	it('has no time to pick before a day is chosen', () => {
		render(DateTime, { id: 'f-at', label: 'زمان انتشار', field, value: '' });
		expect(screen.getByLabelText(UI.hour)).toBeDisabled();
		// and says why, instead of two silent disabled selects (#176)
		expect(screen.getByText(`${UI.timeInIran}. ${UI.dayFirst}`)).toBeInTheDocument();
	});
});
