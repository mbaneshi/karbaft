import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Text from './Text.svelte';

describe('Text', () => {
	it('drops trailing spaces when the owner leaves the field (alt text, #460)', async () => {
		render(Text, { id: 'f-alt', label: 'متن جایگزین', field: {}, value: '' });
		const box = screen.getByLabelText('متن جایگزین');
		await fireEvent.input(box, { target: { value: 'Tasvir Banesh ' } });
		await fireEvent.blur(box);
		expect(box).toHaveValue('Tasvir Banesh');
	});

	it("shows the field's hint (`x-hint`) and ties it to the box", () => {
		render(Text, { id: 'f-slug', label: 'نشانی', field: { 'x-hint': 'حروف کوچک انگلیسی، رقم و خط تیره؛ مثلاً galaxy-a55' }, value: '' });
		expect(screen.getByLabelText('نشانی')).toHaveAccessibleDescription('حروف کوچک انگلیسی، رقم و خط تیره؛ مثلاً galaxy-a55');
	});
});
