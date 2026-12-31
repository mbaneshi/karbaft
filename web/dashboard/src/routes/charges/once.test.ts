import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { params: { id: 'u1' } } }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn(async () => ({ timezone: 'Asia/Tehran' })) }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<typeof import('$lib/api/entities')>()), listEntities: vi.fn(), getEntity: vi.fn() }));

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import { toasts } from '$lib/components';
import { KIT } from '$lib/messages/kit';
import { money, monthLabel, thisMonth } from './logic';
import { CHARGES } from './messages';
import Month from './+page.svelte';
import Unit from './unit/[id]/+page.svelte';

/**
 * The same money is never written twice after a broken line. The server here is
 * the real one's rule: one id, one row; it holds an id's amount and subject, says
 * "again" for the same and `reused` for another amount, and nothing about the rest.
 */
type Input = Record<string, unknown> & { request_id: string };
const WRITES = ['charges.payment.record', 'charges.expense.add', 'charges.charge.add', 'charges.month.post'];
let rows: { name: string; input: Input }[];
/** What becomes of the next writes: the row lands and the answer is lost, neither, or a refusal before anything is looked up. */
let line: ('answer lost' | 'never arrived' | 'gateway' | 'refused')[];
let readsFail = false;
const refusal = (field: string, code: string) => new Problem({ status: 422, title: 't', detail: 'd', error_codes: { [`/${field}`]: code } });
const sent = (name: string) => vi.mocked(commands.runCommand).mock.calls.filter(([n]) => n === name).map(([, i]) => (i as Input).request_id);
const reads = (name: string) => vi.mocked(commands.runCommand).mock.calls.filter(([n]) => n === name).length;

function write(name: string, input: Input) {
	const next = line.shift();
	if (next === 'never arrived') throw new TypeError('Failed to fetch');
	if (next === 'refused') throw refusal('paid_on', 'date');
	const held = rows.find((r) => r.input.request_id === input.request_id);
	if (held && held.input.amount_rial !== input.amount_rial) throw refusal('request_id', 'reused');
	// A month is posted once whatever its id: a new id is refused, and never two rows.
	if (!held && name === 'charges.month.post' && rows.some((r) => r.name === name)) throw refusal('month', 'posted');
	if (!held) rows.push({ name, input });
	if (next === 'answer lost') throw new TypeError('Failed to fetch');
	if (next === 'gateway') throw new Problem({ status: 504, title: 't', detail: 'd' });
	return held ? { line: 1, again: true } : { line: rows.length, again: false };
}

beforeEach(() => {
	localStorage.clear();
	toasts.items.length = 0;
	rows = [];
	line = [];
	readsFail = false;
	vi.mocked(entities.getEntity).mockResolvedValue({ id: 'u1', data: { label: '1' } } as never);
	vi.mocked(entities.listEntities).mockImplementation(async (type) => ({
		next: null,
		ref_titles: {},
		items:
			type === 'charges_building'
				? [{ id: 'b1', version: 1, data: { title: 'ساختمان نمونه' } }]
				: type === 'charges_lease'
					? [{ id: 'l1', version: 1, data: { unit: 'u1', tenant: 't1', from: '2026-01-01' } }]
					: [{ id: 'u1', version: 1, data: { label: '1', building: 'b1' } }]
	}) as never);
	vi.mocked(commands.runCommand).mockReset();
	vi.mocked(commands.runCommand).mockImplementation((async (name: string, input: Input) => {
		if (WRITES.includes(name)) return write(name, input);
		if (readsFail) throw new TypeError('Failed to fetch');
		if (name === 'charges.leases.ending') return { leases: [] };
		if (name === 'charges.expense.list') return { total_rial: 0, expenses: [] };
		if (name === 'charges.unit.account') return { balance_rial: 0, lines: [] };
		if (name === 'charges.month.preview') return { items: [], billed_rial: 0, owner_rial: 0, posted: false };
		const owes = (lease: string, unit: string) => ({ lease, unit, unit_label: unit, tenant_name: `t-${lease}`, has_phone: false, owed_rial: 1_000_000, reminded_at: null });
		return { month: '1405-10', posted: false, expected_rial: 0, received_rial: 0, owed_rial: 0, owing: [owes('l1', '1'), owes('l2', '2')] };
	}) as never);
});

const dialog = async () => within(await screen.findByRole('dialog'));
const type = async (label: string, value: string) => fireEvent.input((await dialog()).getByLabelText(label, { exact: false }), { target: { value } });
/** Presses the dialog's save once its day is there, and waits for the answer. */
async function save(name: string, label = CHARGES.save) {
	const before = sent(name).length;
	await waitFor(async () => {
		const button = (await dialog()).getByRole('button', { name: label });
		if (sent(name).length === before) await fireEvent.click(button);
		expect(sent(name).length).toBe(before + 1);
	});
	await new Promise((done) => setTimeout(done));
}
async function close() {
	await fireEvent.click((await dialog()).getByRole('button', { name: CHARGES.cancel }));
	await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
}
const pay = async (nth = 0) => fireEvent.click((await screen.findAllByRole('button', { name: CHARGES.paid }))[nth]);

const about = (name: string) => `${name}: ${KIT.earlier}`;
const DIALOGS = [
	{ what: 'a payment', name: 'charges.payment.record', names: CHARGES.unit('۱'), page: Month, reread: 'charges.month.view', open: () => pay(), fill: async () => {} },
	{
		what: 'an expense', name: 'charges.expense.add', names: `نمونه · ${money(1000)}`, page: Month, reread: 'charges.expense.list',
		open: async () => {
			await fireEvent.click(await screen.findByRole('tab', { name: CHARGES.expensesTab }));
			await fireEvent.click(await screen.findByRole('button', { name: CHARGES.addExpense }));
		},
		fill: async () => { await type(CHARGES.expenseTitle, 'نمونه'); await type(CHARGES.amount, '100'); }
	},
	{
		what: 'a charge on a unit', name: 'charges.charge.add', names: `${CHARGES.unit('۱')} · نمونه · ${money(1000)}`, page: Unit, reread: 'charges.unit.account',
		open: async () => fireEvent.click(await screen.findByRole('button', { name: CHARGES.addCharge })),
		fill: async () => { await type(CHARGES.chargeTitle, 'نمونه'); await type(CHARGES.amount, '100'); }
	},
	{
		what: "a month's charges", name: 'charges.month.post', names: monthLabel(thisMonth()), page: Month, reread: 'charges.month.view', label: CHARGES.post,
		open: async () => fireEvent.click(await screen.findByRole('button', { name: CHARGES.newMonth })), fill: async () => {}
	}
];

describe('money is written once, whatever the line does', () => {
	for (const d of DIALOGS) {
		it(`${d.what}: the answer is lost, the window closed and opened, saved again: one row`, async () => {
			render(d.page);
			line = ['answer lost'];
			await d.open(); await d.fill(); await save(d.name, d.label); await close();
			await d.open(); await d.fill(); await save(d.name, d.label);
			expect(rows).toHaveLength(1);
			expect(new Set(sent(d.name)).size).toBe(1);
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
			// It had been recorded and this one was not: said, and not as an error.
			expect(toasts.items.map((t) => [t.text, t.tone])).toEqual([[about(d.names), 'info']]);
		});

		it(`${d.what}: not known: it says so, and the rows are read again`, async () => {
			render(d.page);
			line = ['gateway'];
			await d.open(); await d.fill();
			const before = reads(d.reread);
			await save(d.name, d.label);
			expect((await dialog()).getByRole('alert')).toHaveTextContent(KIT.notKnown);
			await waitFor(() => expect(reads(d.reread)).toBeGreaterThan(before));
		});

		if (d.name !== 'charges.month.post') it(`${d.what}: once it is recorded the next one has an id of its own`, async () => {
			render(d.page);
			await d.open(); await d.fill(); await save(d.name, d.label);
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
			await d.open(); await d.fill(); await save(d.name, d.label);
			expect(new Set(sent(d.name)).size).toBe(2);
		});
	}

	it('the page is loaded anew in between: still one row', async () => {
		render(Month);
		line = ['answer lost'];
		await pay(); await save('charges.payment.record');
		cleanup();
		render(Month);
		await pay(); await save('charges.payment.record');
		expect(rows).toHaveLength(1);
	});

	it('money is never forgotten, however long ago it was: still one row', async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date('2026-12-31T10:00:00Z'));
		render(Month);
		line = ['answer lost'];
		await pay(); await save('charges.payment.record');
		cleanup();
		vi.setSystemTime(new Date('2027-03-01T10:00:00Z'));
		render(Month);
		await pay(); await save('charges.payment.record');
		vi.useRealTimers();
		expect(rows).toHaveLength(1);
	});

	it('a refusal of the second try does not settle the first: still one row', async () => {
		render(Month);
		line = ['answer lost', 'refused'];
		await pay();
		for (let i = 0; i < 3; i++) await save('charges.payment.record');
		expect(rows).toHaveLength(1);
	});

	it('a plain refusal wrote nothing: the next try is a new one', async () => {
		render(Month);
		line = ['refused'];
		await pay(); await save('charges.payment.record'); await save('charges.payment.record');
		expect(new Set(sent('charges.payment.record')).size).toBe(2);
		expect(rows).toHaveLength(1);
	});

	it('another amount after "not known": the last one was recorded, look first; then a new one can be written', async () => {
		render(Month);
		line = ['answer lost'];
		await pay(); await save('charges.payment.record'); await close();
		await pay(); await type(CHARGES.amount, '50'); await save('charges.payment.record');
		await waitFor(() => expect(toasts.items.at(-1)?.text).toContain(KIT.earlier));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(rows).toHaveLength(1);
		await pay(); await type(CHARGES.amount, '50'); await save('charges.payment.record');
		expect(rows.map((r) => r.input.amount_rial)).toEqual([1_000_000, 500]);
	});

	it('the same charge on a unit, meant twice: the second is told it was not written, the third writes it', async () => {
		render(Unit);
		line = ['answer lost'];
		const charge = DIALOGS[2];
		await charge.open(); await charge.fill(); await save(charge.name); await close();
		await charge.open(); await charge.fill(); await save(charge.name);
		await waitFor(() => expect(toasts.items.at(-1)?.text).toContain(KIT.earlier));
		expect(rows).toHaveLength(1);
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		await charge.open(); await charge.fill(); await save(charge.name);
		expect(rows).toHaveLength(2);
	});

	for (const d of DIALOGS.slice(0, 3)) {
		it(`${d.what}: "this one was not, enter it again" goes once the next is recorded, which is said`, async () => {
			render(d.page);
			line = ['answer lost'];
			await d.open(); await d.fill(); await save(d.name); await close();
			await d.open(); await d.fill(); await save(d.name);
			await waitFor(() => expect(toasts.items.map((t) => t.text)).toEqual([about(d.names)]));
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
			await d.open(); await d.fill(); await save(d.name);
			const amount = money(rows.at(-1)!.input.amount_rial as number);
			await waitFor(() => expect(toasts.items).toHaveLength(1));
			expect(toasts.items[0]).toMatchObject({ tone: 'success', text: d.name === 'charges.payment.record' ? CHARGES.recorded(amount) : CHARGES.amountRecorded(amount) });
			expect(rows).toHaveLength(2);
		});
	}

	it("two leases in a row: each notice names its unit, and goes with that lease's own money only", async () => {
		render(Month);
		const told = async (nth: number) => {
			line = ['answer lost'];
			await pay(nth); await save('charges.payment.record'); await close();
			await pay(nth); await save('charges.payment.record');
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		};
		const standing = () => toasts.items.filter((t) => t.tone === 'info').map((t) => t.text);
		const [one, two] = ['۱', '۲'].map((n) => about(CHARGES.unit(n)));
		await told(0);
		await told(1);
		expect(standing()).toEqual([one, two]);
		await pay(1); await save('charges.payment.record');
		await waitFor(() => expect(standing()).toEqual([one]));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		await pay(0); await save('charges.payment.record');
		await waitFor(() => expect(standing()).toEqual([]));
		expect(rows.map((r) => r.input.lease)).toEqual(['l1', 'l2', 'l2', 'l1']);
	});

	for (const d of DIALOGS.slice(1, 3)) {
		it(`${d.what}, several in a row: the notice says which, and another amount leaves it`, async () => {
			render(d.page);
			const label = d.name === 'charges.expense.add' ? CHARGES.expenseTitle : CHARGES.chargeTitle;
			const enter = async (title: string, amount: string) => {
				await d.open(); await d.fill(); await type(label, title); await type(CHARGES.amount, amount); await save(d.name);
			};
			const standing = () => toasts.items.filter((t) => t.tone === 'info').map((t) => t.text);
			line = ['answer lost'];
			await enter('نظافت', '100'); await close();
			await enter('نظافت', '100');
			const told = `${d.name === 'charges.expense.add' ? '' : `${CHARGES.unit('۱')} · `}نظافت · ${money(1000)}: ${KIT.earlier}`;
			await waitFor(() => expect(standing()).toEqual([told]));
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
			await enter('آسانسور', '300');
			await waitFor(() => expect(rows).toHaveLength(2));
			await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
			expect(standing()).toEqual([told]);
			await enter('نظافت', '100');
			await waitFor(() => expect(standing()).toEqual([]));
			expect(rows).toHaveLength(3);
		});
	}

	it('a next try that is not recorded leaves the notice standing', async () => {
		render(Month);
		line = ['answer lost', undefined as never, 'refused'];
		await pay(); await save('charges.payment.record');
		await save('charges.payment.record');
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		await pay(); await save('charges.payment.record');
		expect(toasts.items.map((t) => t.text)).toEqual([about(CHARGES.unit('۱'))]);
	});

	it('"again" with nothing kept from before (another tab had the id) is told too, never as recorded', async () => {
		render(Month);
		const as = vi.mocked(commands.runCommand).getMockImplementation()!;
		vi.mocked(commands.runCommand).mockImplementation((async (name: string, input: Input) => (name === 'charges.payment.record' ? { line: 1, again: true } : as(name, input))) as never);
		await pay(); await save('charges.payment.record');
		await waitFor(() => expect(toasts.items.map((t) => t.text)).toEqual([about(CHARGES.unit('۱'))]));
		expect(localStorage.length).toBe(0);
	});

	it('another expense of the same amount is not lost in silence', async () => {
		render(Month);
		line = ['answer lost'];
		const expense = DIALOGS[1];
		await expense.open(); await expense.fill(); await save(expense.name); await close();
		await expense.open(); await expense.fill(); await type(CHARGES.expenseTitle, 'چیز دیگر'); await save(expense.name);
		await waitFor(() => expect(toasts.items.at(-1)?.text).toContain(KIT.earlier));
	});

	it('a browser that keeps nothing: the payment is written all the same, and once', async () => {
		const no = () => { throw new DOMException('no', 'SecurityError'); };
		const spies = (['getItem', 'setItem', 'removeItem'] as const).map((m) => vi.spyOn(Storage.prototype, m).mockImplementation(no));
		render(Month);
		line = ['answer lost'];
		await pay(); await save('charges.payment.record'); await close();
		await pay(); await save('charges.payment.record');
		spies.forEach((s) => s.mockRestore());
		expect(rows).toHaveLength(1);
	});

	it('what is kept in the browser is the id and nothing else', async () => {
		render(Month);
		line = ['answer lost'];
		await pay(); await type(CHARGES.tracking, 'TRACK-77'); await save('charges.payment.record');
		expect(Object.keys({ ...localStorage })).toEqual(['karb.once:charges.payment.record:l1']);
		expect(localStorage.getItem('karb.once:charges.payment.record:l1')).toMatch(/^[0-9a-f]{32}$/);
	});

	it("another lease's payment has its own id", async () => {
		render(Month);
		line = ['answer lost'];
		await pay(0); await save('charges.payment.record'); await close();
		await pay(1); await save('charges.payment.record');
		expect(rows.map((r) => r.input.lease)).toEqual(['l1', 'l2']);
	});

	it('the reading again fails too: the window and what was typed stay', async () => {
		render(Month);
		line = ['never arrived'];
		await pay(); await type(CHARGES.amount, '70');
		readsFail = true;
		await save('charges.payment.record');
		await new Promise((done) => setTimeout(done, 20));
		expect((await dialog()).getByLabelText(CHARGES.amount, { exact: false })).toHaveValue('70');
	});
});
