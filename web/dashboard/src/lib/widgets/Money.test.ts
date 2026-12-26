import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { session } from '$lib/session.svelte';
import Money from './Money.svelte';

const field = { type: 'integer', 'x-money': true, 'x-hint': 'به ریال بنویسید، نه تومان.' } as never;

afterEach(() => {
	cleanup();
	session.currency = '';
});

describe('Money', () => {
	it('stays off, with no unit, until the site currency is known', () => {
		session.currency = '';
		render(Money, { id: 'f-price', label: 'قیمت', field, value: 1999 });
		const box = screen.getByLabelText('قیمت');
		expect(box).toBeDisabled();
	});

	it('is the number field with «ریال» beside the label on a rial site', () => {
		session.currency = 'IRR';
		render(Money, { id: 'f-price', label: 'قیمت', field, value: 2500000 });
		const box = screen.getByLabelText(/^قیمت \(/);
		expect(box).not.toBeDisabled();
		// The schema's hint about rial and toman is for rial.
		expect(box).toHaveAccessibleDescription('به ریال بنویسید، نه تومان.');
	});

	it('is typed in major units on a euro site, shown as euros, with no rial hint', () => {
		session.currency = 'EUR';
		render(Money, { id: 'f-price', label: 'قیمت', field, value: 1999 });
		const box = screen.getByLabelText('قیمت (€)');
		expect(box).toHaveValue('19.99');
		expect(box).not.toBeDisabled();
		expect(box).not.toHaveAccessibleDescription('به ریال بنویسید، نه تومان.');
	});
});
