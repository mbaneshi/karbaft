/**
 * The sample answers of the three daily screens (requests, bookings, orders)
 * against the hand-written types: `svelte-check` fails when a type asks for
 * what a sample lacks. The server test `dashboard_shapes` compares the same
 * files with what the server really answers.
 */
import { describe, expect, it } from 'vitest';
import bookings from '../../e2e/fixtures/screens/bookings.json';
import orders from '../../e2e/fixtures/screens/orders.json';
import requests from '../../e2e/fixtures/screens/requests.json';
import type { EntityRow } from '$lib/types';
import type { DayOut, UpcomingBooking } from './appointments/data';

type Page = { items: EntityRow[]; next: string | null };

const day: DayOut = bookings['POST /v1/commands/appointment.day'];
const upcoming: { bookings: UpcomingBooking[]; waiting: number } = bookings['POST /v1/commands/appointment.upcoming'];
const pages: Page[] = [requests['GET /v1/entities/lead'], orders['GET /v1/entities/shop_order'], orders['GET /v1/entities/shop_payment_claim']];

describe('sample answers of the daily screens', () => {
	it('each holds a row to compare', () => {
		for (const list of [day.providers, day.providers[0].bookings, upcoming.bookings, ...pages.map((p) => p.items)]) expect(list.length).toBeGreaterThan(0);
	});
});
