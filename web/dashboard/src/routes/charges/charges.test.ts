import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import { CHARGES } from '$lib/messages/charges';
import Month from './+page.svelte';
import { menu } from './menu';
import { message, money, monthOptions, requestId, rials } from './logic';

const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

describe('money is typed in toman and kept in rials', () => {
	it('reads any digit script and refuses what is not a whole amount above zero', () => {
		expect(rials('۱۲٬۵۰۰')).toBe(125000);
		expect(rials('300')).toBe(3000);
		for (const no of ['', '0', '-5', '1.5', 'x']) expect(rials(no)).toBeNull();
	});

	it('shows rials as toman', () => {
		expect(money(12_500_000)).toBe('۱٬۲۵۰٬۰۰۰ تومان');
		expect(money(-10000)).toBe('-۱٬۰۰۰ تومان');
	});
});

describe('the rest of the helpers', () => {
	it('offers next month first, across a year end', () => {
		// 2026-03-10 is Esfand 1404.
		const got = monthOptions(new Date('2026-03-10T12:00:00Z'));
		expect(got.slice(0, 3).map((o) => o.value)).toEqual(['1405-01', '1404-12', '1404-11']);
		expect(got).toHaveLength(14);
	});

	it('makes a new id each time', () => {
		expect(requestId()).toMatch(/^[0-9a-f]{32}$/);
		expect(requestId()).not.toBe(requestId());
	});

	it('words a refusal by its code', () => {
		const refusal = new Problem({ status: 422, title: 't', detail: 'd', error_codes: { '/lease': 'too_soon' } });
		expect(message(refusal)).toBe(CHARGES.errors.too_soon);
	});

	it('is in the menu only when the module is on', () => {
		expect((menu as (ctx: never) => unknown)({ entities: [] } as never)).toEqual([]);
		expect((menu as (ctx: never) => unknown)({ entities: [{ type: 'charges_building' }] } as never)).toMatchObject([{ href: '/charges' }]);
	});
});

describe('the month screen', () => {
	beforeEach(() => {
		vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
			items: type === 'charges_building' ? [row('b1', { title: 'ساختمان نمونه' })] : [row('u1', { label: '1', building: 'b1' })]
		}) as never);
		vi.mocked(commands.runCommand).mockReset();
		vi.mocked(commands.runCommand).mockImplementation(async (name) => {
			if (name === 'charges.leases.ending') return { leases: [] } as never;
			if (name === 'charges.expense.list') return { total_rial: 0, expenses: [] } as never;
			return {
				month: '1405-10',
				posted: true,
				expected_rial: 1_000_000,
				received_rial: 0,
				owed_rial: 1_000_000,
				owing: [
					{ lease: 'l1', unit: 'u1', unit_label: '1', tenant_name: 'مستأجر نمونه', has_phone: false, owed_rial: 1_000_000, reminded_at: null }
				]
			} as never;
		});
	});

	it('shows who owes, with «پرداخت شد» and no reminder button without a number', async () => {
		render(Month);
		await waitFor(() => expect(screen.getByRole('button', { name: CHARGES.paid })).toBeTruthy());
		expect(screen.getByText(CHARGES.noPhone)).toBeTruthy();
		expect(screen.queryByRole('button', { name: CHARGES.remind })).toBeNull();
		expect(screen.queryByRole('button', { name: CHARGES.newMonth })).toBeNull();
	});

	it('records a payment with the amount owed and one request id', async () => {
		render(Month);
		await fireEvent.click(await screen.findByRole('button', { name: CHARGES.paid }));
		await fireEvent.click(await screen.findByRole('button', { name: CHARGES.save }));
		await waitFor(() =>
			expect(commands.runCommand).toHaveBeenCalledWith(
				'charges.payment.record',
				expect.objectContaining({ lease: 'l1', amount_rial: 1_000_000, method: 'card', request_id: expect.any(String) })
			)
		);
	});
});
