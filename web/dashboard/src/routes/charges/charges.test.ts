import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn(async () => ({ timezone: 'Asia/Tehran' })) }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), createEntity: vi.fn() };
});

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import * as site from '$lib/api/site';
import { toasts } from '$lib/components';
import { buildMenu } from '$lib/menu';
import { CHARGES } from './messages';
import Month from './+page.svelte';
import { menu } from './menu';
import { message, money, monthOptions, requestId, rials } from './logic';
import { headingOf, isoOf, parseTable } from './table';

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

describe('a pasted table of leases', () => {
	it('reads tabs or commas, Persian digits and Jalali days, and skips a heading', () => {
		const got = parseTable('واحد\tنام\tموبایل\tاجاره\tآغاز\tپایان\n۱\tمستأجر ساختگی\t۰۹۱۲۰۰۰۰۰۰۰\t۸,۵۰۰,۰۰۰\t۱۴۰۵/۰۱/۰۱\t\n2، مستأجر دیگر، ، 100، 1405-7-1، 1406/06/31');
		expect(got.map((r) => r.problem)).toEqual([null, null]);
		expect(got[0].row).toEqual({ unit: '1', name: 'مستأجر ساختگی', phone: '09120000000', rent_rial: 85_000_000, from: '2026-03-21', until: '' });
		expect(got[1].row).toMatchObject({ unit: '2', rent_rial: 1000, from: '2026-09-23' });
		expect(got[1].line).toBe(3);
	});

	it('names the line it read as a heading, so none is dropped in silence', () => {
		expect(headingOf('\nواحد، نام\n۱، الف، ، 100، 1405/01/01')).toBe('واحد، نام');
		expect(headingOf('۱، الف، ، 100، 1405/01/01')).toBeNull();
		// A real first row without any digit is dropped from the rows, and named.
		const text = 'الف، مستأجر، ، صد، اول فروردین\n۲، ب، ، 100، 1405/01/01';
		expect(headingOf(text)).toContain('مستأجر');
		expect(parseTable(text)).toHaveLength(1);
	});

	it('marks what cannot be sent', () => {
		const lines = ['1,,,100,1405/01/01', '1,a,,x,1405/01/01', '1,a,,100,1405/13/01', '1,a,,100,1405/02/01,1405/01/01', '1,a'];
		expect(lines.map((l) => parseTable(l)[0].problem)).toEqual(['name', 'amount', 'date', 'before_from', 'columns']);
		expect(isoOf('1405/12/30')).toBeNull();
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
		expect((menu as (ctx: never) => unknown)({ entities: [{ type: 'charges_building' }], currency: 'IRR' } as never)).toMatchObject([{ href: '/charges' }]);
		// Rent counts in whole rials (this folder says `currencies = ['IRR']`): the menu leaves it out on a
		// site that counts in another currency, and before the currency is known.
		for (const currency of ['EUR', undefined]) {
			const ctx = { entities: [{ type: 'charges_building' }], perms: ['*:*'], currency } as never;
			expect(buildMenu({ '../routes/charges/menu.ts': menu }, ctx)).toEqual([]);
		}
		expect(buildMenu({ '../routes/charges/menu.ts': menu }, { entities: [{ type: 'charges_building' }], perms: ['*:*'], currency: 'IRR' } as never).map((e) => e.href)).toEqual(['/charges']);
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

	it('shows the amount grouped under the field and undoes a payment with a reversal', async () => {
		vi.mocked(commands.runCommand).mockImplementation(async (name) => {
			if (name === 'charges.payment.record') return { line: 7 } as never;
			if (name === 'charges.leases.ending') return { leases: [] } as never;
			if (name === 'charges.expense.list') return { total_rial: 0, expenses: [] } as never;
			return {
				month: '1405-10', posted: true, expected_rial: 1_000_000, received_rial: 0, owed_rial: 1_000_000,
				owing: [{ lease: 'l1', unit: 'u1', unit_label: '1', tenant_name: 'الف', has_phone: false, owed_rial: 1_000_000, reminded_at: null }]
			} as never;
		});
		render(Month);
		await fireEvent.click(await screen.findByRole('button', { name: CHARGES.paid }));
		await waitFor(() => expect(screen.getAllByText(money(1_000_000)).length).toBeGreaterThan(0));
		await fireEvent.click(await screen.findByRole('button', { name: CHARGES.save }));
		await waitFor(() => expect(toasts.items.at(-1)?.action?.label).toBe(CHARGES.undo));
		toasts.items.at(-1)?.action?.run();
		await waitFor(() =>
			expect(commands.runCommand).toHaveBeenCalledWith('charges.line.reverse', { line: 7, reason: CHARGES.undoReason })
		);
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

describe("the day the three dialogs offer is the site's", () => {
	const DIALOGS = [
		{
			name: 'a payment',
			command: 'charges.payment.record',
			day: 'paid_on',
			async open() {
				await fireEvent.click(await screen.findByRole('button', { name: CHARGES.paid }));
			}
		},
		{
			name: 'an expense',
			command: 'charges.expense.add',
			day: 'spent_on',
			async open() {
				await fireEvent.click(await screen.findByRole('tab', { name: CHARGES.expensesTab }));
				await fireEvent.click(await screen.findByRole('button', { name: CHARGES.addExpense }));
				await fireEvent.input(await screen.findByLabelText(CHARGES.amount), { target: { value: '100' } });
			}
		},
		{
			name: 'a new lease',
			command: 'charges_lease',
			day: 'from',
			async open() {
				await fireEvent.click(await screen.findByRole('tab', { name: CHARGES.allLeases }));
				const add = await screen.findByRole('button', { name: CHARGES.newLease });
				await waitFor(() => expect((add as HTMLButtonElement).disabled).toBe(false));
				await fireEvent.click(add);
				await fireEvent.input(await screen.findByLabelText(CHARGES.name), { target: { value: 'الف' } });
				await fireEvent.input(await screen.findByLabelText(CHARGES.rentMonthly), { target: { value: '100' } });
			}
		}
	];

	/** What the dialog sent as its day, or undefined while it sent nothing. */
	function sent(d: (typeof DIALOGS)[number]): unknown {
		if (d.command === 'charges_lease') {
			const call = vi.mocked(entities.createEntity).mock.calls.find((c) => c[0] === 'charges_lease');
			return call && (call[1] as Record<string, unknown>)[d.day];
		}
		const call = vi.mocked(commands.runCommand).mock.calls.find((c) => c[0] === d.command);
		return call && (call[1] as Record<string, unknown>)[d.day];
	}
	const save = () => fireEvent.click(screen.getByRole('button', { name: CHARGES.save }));

	beforeEach(() => {
		vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
			items: type === 'charges_building' ? [row('b1', { title: 'ساختمان نمونه' })] : type === 'charges_unit' ? [row('u1', { label: '1', building: 'b1' })] : []
		}) as never);
		vi.mocked(entities.createEntity).mockReset();
		vi.mocked(entities.createEntity).mockResolvedValue({ id: 'n1' } as never);
		vi.mocked(commands.runCommand).mockReset();
		vi.mocked(commands.runCommand).mockImplementation(async (name) => {
			if (name === 'charges.leases.ending') return { leases: [] } as never;
			if (name === 'charges.expense.list') return { total_rial: 0, expenses: [] } as never;
			return {
				month: '1405-10', posted: true, expected_rial: 1_000_000, received_rial: 0, owed_rial: 1_000_000,
				owing: [{ lease: 'l1', unit: 'u1', unit_label: '1', tenant_name: 'الف', has_phone: false, owed_rial: 1_000_000, reminded_at: null }]
			} as never;
		});
		vi.useFakeTimers({ toFake: ['Date'] });
	});
	afterEach(() => void vi.useRealTimers());

	for (const d of DIALOGS) {
		// No module list is read for the day, so a person who may read none of them gets it too.
		for (const [zone, at, today] of [
			// 01:00 in Tehran on 29 December.
			['Asia/Tehran', '2026-12-28T21:30:00Z', '2026-12-29'],
			// A Portuguese site at 00:30 in summer, and in winter when Tehran is already on the next day.
			['Europe/Lisbon', '2026-06-30T23:30:00Z', '2026-07-01'],
			['Europe/Lisbon', '2026-12-29T22:00:00Z', '2026-12-29']
		] as const) {
			it(`${d.name} on a site in ${zone} at ${at} is dated ${today}`, async () => {
				vi.setSystemTime(new Date(at));
				vi.mocked(site.siteInfo).mockResolvedValue({ timezone: zone } as never);
				render(Month);
				await d.open();
				await save();
				await waitFor(() => expect(sent(d)).toBe(today));
			});
		}

		it(`${d.name}, saved before the time zone has answered, is sent once when it does`, async () => {
			vi.setSystemTime(new Date('2026-12-28T21:30:00Z'));
			let answer: (v: never) => void = () => {};
			vi.mocked(site.siteInfo).mockReturnValue(new Promise((done) => (answer = done)));
			render(Month);
			await d.open();
			await save();
			// No second press while it waits.
			expect((screen.getByRole('button', { name: new RegExp(CHARGES.save) }) as HTMLButtonElement).disabled).toBe(true);
			expect(sent(d)).toBeUndefined();
			expect(screen.queryByText(CHARGES.errors.date)).toBeNull();
			answer({ timezone: 'Asia/Tehran' } as never);
			await waitFor(() => expect(sent(d)).toBe('2026-12-29'));
			const made = [...vi.mocked(commands.runCommand).mock.calls, ...vi.mocked(entities.createEntity).mock.calls];
			expect(made.filter(([name]) => name === d.command)).toHaveLength(1);
		});

		it(`${d.name} is left without a day, and not sent, when the time zone cannot be read`, async () => {
			vi.mocked(site.siteInfo).mockRejectedValue(new Error('no'));
			render(Month);
			await d.open();
			await save();
			await screen.findByText(CHARGES.errors.date);
			expect(sent(d)).toBeUndefined();
		});
	}
});
