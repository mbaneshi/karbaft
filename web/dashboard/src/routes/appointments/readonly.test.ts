import { render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn() }));
vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn(), createEntity: vi.fn(), updateEntity: vi.fn(), deleteEntity: vi.fn() }));

import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import * as overview from '$lib/api/overview';
import { reachable } from '$lib/reachable';
import { readOnlyContext } from '$lib/readOnly';
import type { ModuleInfo } from '$lib/types';
import Page from './+page.svelte';
import Closed from './closed/+page.svelte';
import { APPT, CLOSED } from './messages';
import Settings from './settings/+page.svelte';

const schema = { type: 'object', properties: { online: { type: ['boolean', 'null'], 'x-label': 'رزرو آنلاین' } } };
const locked = { feature: 'module:appointments', unit: 'feature:module:appointments', trial_available: false, readable: true };
const appointments = { id: 'appointments', enabled: false, locked, entities: [{ type: 'booking', schema }, { type: 'booking_settings', schema }] };
const context = readOnlyContext();
const booking = { id: 'b1', start_label: '۰۹:۰۰', end_label: '۰۹:۳۰', service: 'ویزیت', service_id: 's1', status: 'booked', name: 'سارا', mobile: '09120000000', allowed: ['confirmed', 'cancelled'], movable: true };

beforeEach(() => {
	vi.resetAllMocks();
	vi.mocked(mods.modules).mockResolvedValue([appointments as unknown as ModuleInfo]);
	vi.mocked(overview.siteOverview).mockResolvedValue({ services: { sms: { configured: true, providers: [] } } } as never);
	vi.mocked(commands.runCommand).mockImplementation((async (name: string) =>
		name === 'appointment.day' ? { date_label: 'شنبه', providers: [{ id: 'p1', name: 'دکتر الف', bookings: [booking] }] } : { bookings: [], waiting: 0 }) as never);
});

describe('appointments that may only be read', () => {
	it('show the day with no new booking, no move and no status button', async () => {
		render(Page, { context });
		await screen.findByText('سارا');
		const names = reachable();
		expect(names).not.toContain(APPT.newBooking);
		expect(names).not.toContain(APPT.move);
		expect(document.querySelector('.moves button')).toBeNull();
		expect(names).toContain(APPT.allBookings);
	});

	it('list closed days with no form and no remove', async () => {
		vi.mocked(entities.listEntities).mockImplementation((async (type: string) => ({
			items: type === 'availability_override' ? [{ id: 'n', version: 1, data: { from: '2999-03-21', until: '2999-03-21', kind: 'closed' } }] : [],
			next: null
		})) as never);
		render(Closed, { context });
		await screen.findByText(CLOSED.list);
		await waitFor(() => expect(document.querySelectorAll('[aria-labelledby=closed-list] li')).toHaveLength(1));
		expect(reachable()).toEqual([]);
	});

	it('show the switches with every control dead', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [], next: null });
		render(Settings, { context });
		await screen.findByText('رزرو آنلاین');
		expect(reachable()).toEqual([]);
	});
});
