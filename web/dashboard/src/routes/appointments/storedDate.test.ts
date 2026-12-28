import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';

vi.mock('./data', () => ({ findSlots: vi.fn(), book: vi.fn(), reschedule: vi.fn() }));

import * as data from './data';
import { APPT } from './messages';
import NewBooking from './NewBooking.svelte';

it('moving an existing booking keeps its stored day, shown in Jalali and asked for unchanged', async () => {
	const start = '2026-12-07T09:00:00+03:30';
	vi.mocked(data.findSlots).mockResolvedValue({
		services: [{ id: 's1', name: 'خدمت' }],
		providers: [{ id: 'p1', name: 'دکتر' }],
		slots: [{ start, label: '۰۹:۰۰' }],
		provider_label: ''
	} as never);
	vi.mocked(data.reschedule).mockResolvedValue({ tracking_code: null } as never);
	render(NewBooking, { open: true, date: '2026-12-07', moving: { id: 'b1', service: 's1', provider: 'p1' }, ondone: () => {} });

	expect(screen.getByRole('button', { name: new RegExp(APPT.dayPicker) }).textContent).toContain('۱۶ آذر ۱۴۰۵');
	await waitFor(() => expect(data.findSlots).toHaveBeenCalledWith({ service: 's1', provider: 'p1', day: '2026-12-07' }));
	await fireEvent.click(await screen.findByRole('button', { name: '۰۹:۰۰' }));
	await fireEvent.submit(screen.getByRole('button', { name: '۰۹:۰۰' }).closest('form')!);
	await waitFor(() => expect(data.reschedule).toHaveBeenCalledWith({ booking: 'b1', start, provider: 'p1' }));
});
