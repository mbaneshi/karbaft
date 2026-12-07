import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Color from './Color.svelte';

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
});
