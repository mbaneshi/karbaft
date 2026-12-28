import { render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';

vi.mock('./data', () => ({ findSlots: vi.fn(), book: vi.fn(), reschedule: vi.fn() }));

import { Problem } from '$lib/api';
import * as data from './data';
import { APPT } from './messages';
import NewBooking from './NewBooking.svelte';

it('a booking form says no services only after the server says so', () => {
	vi.mocked(data.findSlots).mockReturnValue(new Promise(() => {}));
	render(NewBooking, { open: true, date: '2026-12-10', ondone: () => {} });
	expect(screen.queryByText(APPT.noServices)).toBeNull();
});

it('a booking form whose services did not come offers to ask again', async () => {
	vi.mocked(data.findSlots).mockRejectedValue(new Problem({ status: 500, title: 'x', detail: 'x' }));
	render(NewBooking, { open: true, date: '2026-12-10', ondone: () => {} });
	expect(await screen.findByRole('button', { name: /تلاش/ })).toBeTruthy();
	expect(screen.queryByText(APPT.noServices)).toBeNull();
});
