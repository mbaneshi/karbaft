/**
 * A board's gallery preview asks nothing and writes nothing: its windows send on their own, so
 * in a preview the buttons that would open one open none.
 */
import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { settle } from '$lib/testing/drawing';
import { WEEK } from '../../routes/content/messages';
import { APPT } from '../../routes/appointments/messages';
import { CRM } from '../../routes/crm/messages';
import { entry as appointments } from './AppointmentsDay.catalog';
import { entry as week } from './ContentWeek.catalog';
import { entry as pipeline } from './CrmPipeline.catalog';

describe('a board in the gallery', () => {
	it.each([
		['bookings', appointments, APPT.newBooking],
		['bookings, a move', appointments, APPT.move],
		['content week', week, WEEK.plan],
		['content week, a move', week, WEEK.move],
		['pipeline', pipeline, CRM.logActivity]
	])('opens no window: %s', async (_, entry, button) => {
		render(entry.component, { props: entry.fixtures[0].props });
		const [first] = await screen.findAllByRole('button', { name: button });
		await fireEvent.click(first);
		await settle();
		expect(document.querySelector('[role=dialog]')).toBeNull();
	});
});
