import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { bound } from '$lib/testing/reactive.svelte';
import type { ObjectSchema } from '$lib/types';
import Items from './Items.svelte';

const itemSchema: ObjectSchema = {
	type: 'object',
	'x-order': ['alt'],
	properties: { alt: { type: 'string', 'x-label': 'توضیح عکس', 'x-widget': 'text' } }
};
const photos = () => [{ alt: 'جلو' }, { alt: 'پشت' }, { alt: 'کنار' }];
const show = (value: Record<string, unknown>[], rest: Record<string, unknown> = {}) => {
	const props = bound(value, { id: 'f-photos', label: 'عکس‌ها', itemSchema, ...rest });
	render(Items, { props });
	return props;
};
const alts = () => screen.getAllByLabelText('توضیح عکس').map((el) => (el as HTMLInputElement).value);
const item = (n: string) => screen.getByRole('group', { name: `عکس‌ها ${n}` });

describe('Items: a list field in order', () => {
	it('moves an item up and down from the keyboard buttons, and says so', async () => {
		const props = show(photos());
		await fireEvent.click(within(item('۳')).getByRole('button', { name: 'بردن به بالا: عکس‌ها ۳' }));
		expect(props.value.map((p) => p.alt)).toEqual(['جلو', 'کنار', 'پشت']);
		expect(alts()).toEqual(['جلو', 'کنار', 'پشت']);
		expect(screen.getByText('مورد ۳ به جای ۲ رفت.')).toHaveAttribute('aria-live', 'polite');
		await fireEvent.click(within(item('۱')).getByRole('button', { name: 'بردن به پایین: عکس‌ها ۱' }));
		expect(props.value.map((p) => p.alt)).toEqual(['کنار', 'جلو', 'پشت']);
	});

	it('the first item cannot go up and the last cannot go down', () => {
		show(photos());
		expect(within(item('۱')).getByRole('button', { name: 'بردن به بالا: عکس‌ها ۱' })).toBeDisabled();
		expect(within(item('۱')).getByRole('button', { name: 'بردن به پایین: عکس‌ها ۱' })).toBeEnabled();
		expect(within(item('۳')).getByRole('button', { name: 'بردن به پایین: عکس‌ها ۳' })).toBeDisabled();
	});

	it('keeps focus on the moved item: on the same button, or on its twin at an end of the list', async () => {
		show(photos());
		const up = within(item('۳')).getByRole('button', { name: 'بردن به بالا: عکس‌ها ۳' });
		up.focus();
		await fireEvent.click(up);
		await Promise.resolve();
		expect(document.activeElement).toBe(within(item('۲')).getByRole('button', { name: 'بردن به بالا: عکس‌ها ۲' }));
		await fireEvent.click(document.activeElement!);
		await Promise.resolve();
		// Now first: «بردن به بالا» is disabled, so «بردن به پایین» holds focus.
		expect(document.activeElement).toBe(within(item('۱')).getByRole('button', { name: 'بردن به پایین: عکس‌ها ۱' }));
		expect(alts()).toEqual(['کنار', 'جلو', 'پشت']);
	});

	it('a moved item keeps what was typed into it', async () => {
		const props = show(photos());
		const second = within(item('۲')).getByLabelText('توضیح عکس');
		await fireEvent.input(second, { target: { value: 'نمای پشت' } });
		await fireEvent.click(within(item('۲')).getByRole('button', { name: 'بردن به بالا: عکس‌ها ۲' }));
		expect(props.value.map((p) => p.alt)).toEqual(['نمای پشت', 'جلو', 'کنار']);
		expect(alts()).toEqual(['نمای پشت', 'جلو', 'کنار']);
	});

	it('offers no order controls for a list of one, and a drag handle for more', async () => {
		const props = show([{ alt: 'تنها' }]);
		expect(screen.queryByRole('button', { name: 'بردن به بالا: عکس‌ها ۱' })).toBeNull();
		expect(screen.queryByRole('button', { name: 'کشیدن: عکس‌ها ۱' })).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: 'افزودن مورد' }));
		expect(props.value).toHaveLength(2);
		expect(screen.getByRole('button', { name: 'کشیدن: عکس‌ها ۲' })).toBeInTheDocument();
	});

	it('removes the item whose button was pressed, after a move too', async () => {
		const props = show(photos());
		await fireEvent.click(within(item('۱')).getByRole('button', { name: 'بردن به پایین: عکس‌ها ۱' }));
		await fireEvent.click(within(item('۱')).getByRole('button', { name: 'حذف مورد' }));
		expect(props.value.map((p) => p.alt)).toEqual(['جلو', 'کنار']);
		expect(alts()).toEqual(['جلو', 'کنار']);
	});

	it('dragging the handle drops the item where the pointer is released', async () => {
		const props = show(photos());
		// jsdom lays nothing out: give the three cards a height each, one under the other.
		const cards = ['۱', '۲', '۳'].map((n) => item(n));
		cards.forEach((c, i) => (c.getBoundingClientRect = () => ({ top: i * 100, height: 90 }) as DOMRect));
		await fireEvent.pointerDown(screen.getByRole('button', { name: 'کشیدن: عکس‌ها ۱' }), { button: 0 });
		await fireEvent.pointerMove(window, { clientY: 260 });
		expect(cards[2]).toHaveAttribute('data-drop');
		await fireEvent.pointerUp(window, { clientY: 260 });
		expect(props.value.map((p) => p.alt)).toEqual(['پشت', 'کنار', 'جلو']);
		expect(cards[2]).not.toHaveAttribute('data-drop');
	});

	it('a cancelled drag changes nothing', async () => {
		const props = show(photos());
		await fireEvent.pointerDown(screen.getByRole('button', { name: 'کشیدن: عکس‌ها ۱' }), { button: 0 });
		await fireEvent.pointerCancel(window);
		expect(props.value.map((p) => p.alt)).toEqual(['جلو', 'پشت', 'کنار']);
	});

	it("shows the field's hint under its label", () => {
		show(photos(), { hint: 'عکس اول روی کارت کالا می‌آید.' });
		expect(screen.getByText('عکس اول روی کارت کالا می‌آید.')).toBeInTheDocument();
	});
});
