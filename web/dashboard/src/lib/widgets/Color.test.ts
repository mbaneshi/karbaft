import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Color from './Color.svelte';
import { reactive } from '$lib/testing/reactive.svelte';

const props = (value: string) => ({ id: 'c', label: 'رنگ', field: {}, value });

describe('Color', () => {
	it('picking a colour updates the hex code', async () => {
		render(Color, props('#17323A'));
		await fireEvent.input(screen.getByLabelText('انتخاب رنگ'), { target: { value: '#c8553d' } });
		expect(screen.getByLabelText('رنگ')).toHaveValue('#C8553D');
	});

	it('typing a code moves the picker; a half-typed one keeps it valid', async () => {
		render(Color, props('#17323A'));
		const hex = screen.getByLabelText('رنگ');
		const pick = screen.getByLabelText('انتخاب رنگ');
		await fireEvent.input(hex, { target: { value: '#006B70' } });
		expect(pick).toHaveValue('#006b70');
		await fireEvent.input(hex, { target: { value: '#12' } });
		expect(pick).toHaveValue('#000000');
	});

	it('an emptied colour is sent as null', async () => {
		const optional = reactive({ id: 'c', label: 'رنگ', field: { type: ['string', 'null'] }, value: '#FFF8ED' as string | null });
		render(Color, { ...optional, get value() { return optional.value; }, set value(v) { optional.value = v; } } as never);
		const hex = screen.getByLabelText('رنگ');
		await fireEvent.input(hex, { target: { value: '' } });
		expect(optional.value).toBeNull();
		expect(hex).toHaveValue('');
		// Left out, its swatch shows no colour, not black.
		const swatch = screen.getByLabelText('انتخاب رنگ').parentElement as HTMLElement;
		expect(swatch.style.backgroundColor).toBe('transparent');
		await fireEvent.input(hex, { target: { value: '#F2B84B' } });
		expect(optional.value).toBe('#F2B84B');
		// A colour the site must have stays text: emptied, it is the empty string.
		const required = reactive({ value: '#17323A' as string | null });
		render(Color, { id: 'd', label: 'اصلی', field: { type: 'string' }, get value() { return required.value; }, set value(v) { required.value = v; } } as never);
		await fireEvent.input(screen.getByLabelText('اصلی'), { target: { value: '' } });
		expect(required.value).toBe('');
	});
});
