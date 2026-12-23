import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
import { runCommand } from '$lib/api/commands';
import { SALES } from '$lib/messages/sales';
import Offer from './Offer.svelte';

const calls = () => vi.mocked(runCommand).mock.calls;

/** `offers` is what the list answers, call after call. */
function server(...lists: object[][]) {
	let n = 0;
	vi.mocked(runCommand).mockImplementation((async (name: string) => {
		if (name === 'crm.offer.list') return { offers: lists[Math.min(n++, lists.length - 1)] };
		if (name === 'crm.offer.save') return { id: 7 };
		return { path: '/proposal/abc' };
	}) as never);
}

const open = async () => {
	const box = screen.getByTestId('offer') as HTMLDetailsElement;
	box.open = true;
	await fireEvent(box, new Event('toggle'));
};
const button = (name: string) => screen.getByRole('button', { name });
const type = (label: string, value: string) => fireEvent.input(screen.getByLabelText(label, { exact: false }), { target: { value } });

describe('the offer of a deal', () => {
	beforeEach(() => vi.clearAllMocks());

	it('is made ready only after the person has looked at this very draft', async () => {
		server([], [{ id: 7, state: 'ready', path: '/proposal/abc', valid_until: '2027-01-06' }]);
		render(Offer, { opportunity: 'o1', solution: 'راه نمونه' });
		await open();
		await screen.findByLabelText(SALES.offer.included, { exact: false });
		// No price is ever filled in; the days are only suggested.
		expect(screen.getByLabelText(SALES.offer.price, { exact: false })).toHaveValue('');
		expect(button(SALES.offer.save)).toBeDisabled();
		await type(SALES.offer.included, 'صفحهٔ نمونه');
		await type(SALES.offer.price, '1234567');
		await fireEvent.click(button(SALES.offer.save));
		await waitFor(() => expect(calls().map((c) => c[0])).toContain('crm.offer.save'));
		expect(calls().find((c) => c[0] === 'crm.offer.save')?.[1]).toMatchObject({ opportunity: 'o1', what_we_do: 'راه نمونه', price_rial: 12345670, valid_days: 14 });
		const look = await screen.findByRole('link', { name: SALES.offer.preview });
		expect(look).toHaveAttribute('href', '/v1/offers/7/preview');
		expect(button(SALES.offer.ready)).toBeDisabled();
		await fireEvent.click(look);
		expect(button(SALES.offer.ready)).toBeEnabled();
		// A change after the look: save and look again.
		await type(SALES.offer.price, '7654321');
		expect(button(SALES.offer.ready)).toBeDisabled();
		await type(SALES.offer.price, '1234567');
		await fireEvent.click(button(SALES.offer.ready));
		expect(await screen.findByRole('button', { name: SALES.offer.copy })).toBeInTheDocument();
		expect(screen.getByText(`${location.origin}/proposal/abc`)).toBeInTheDocument();
	});

	it('says that the client pressed, and withdraws', async () => {
		server([{ id: 7, state: 'ready', path: '/proposal/abc', valid_until: '2027-01-06', interested_at: '2026-12-23T00:00:00Z' }], []);
		render(Offer, { opportunity: 'o1' });
		await open();
		expect(await screen.findByText(SALES.offer.interested)).toBeInTheDocument();
		await fireEvent.click(button(SALES.offer.withdraw));
		await waitFor(() => expect(calls().map((c) => c[0])).toContain('crm.offer.withdraw'));
	});

	it('tells the dialog that there is an offer to send, without being opened', async () => {
		server([{ id: 7, state: 'ready', path: '/proposal/abc', valid_until: '2027-01-06' }]);
		const seen: boolean[] = [];
		render(Offer, {
			opportunity: 'o1',
			get hasReady() {
				return false;
			},
			set hasReady(v: boolean) {
				seen.push(v);
			}
		});
		await waitFor(() => expect(seen.at(-1)).toBe(true));
	});
});
