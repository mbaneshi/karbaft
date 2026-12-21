import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { KIT } from '$lib/messages/kit';
import FilePicker from './FilePicker.svelte';

/** The kit's file picker (#176): Persian button and file name, never the browser's own control. */
describe('FilePicker', () => {
	it('shows a Persian button labelled by the field and says no file is chosen', () => {
		const { container } = render(FilePicker, { id: 'csv', label: 'فایل CSV', accept: '.csv', hint: 'یک راهنما' });
		const button = screen.getByRole('button', { name: `فایل CSV ${KIT.chooseFile}` });
		expect(button).toHaveAccessibleDescription(`${KIT.noFile} یک راهنما`);
		const input = container.querySelector('input[type=file]') as HTMLInputElement;
		expect(input).toHaveClass('kit-visually-hidden');
		expect(input).toHaveAttribute('tabindex', '-1');
		expect(input).toHaveAttribute('accept', '.csv');
	});

	it('the button opens the file dialog; a chosen file shows its name and reaches onpick', async () => {
		const onpick = vi.fn();
		const { container } = render(FilePicker, { id: 'csv', label: 'فایل CSV', onpick });
		const input = container.querySelector('input[type=file]') as HTMLInputElement;
		const click = vi.spyOn(input, 'click');
		await fireEvent.click(screen.getByRole('button'));
		expect(click).toHaveBeenCalledOnce();
		const file = new File(['name,city\n'], 'leads.csv', { type: 'text/csv' });
		Object.defineProperty(input, 'files', { value: [file], configurable: true });
		await fireEvent.change(input);
		expect(onpick).toHaveBeenCalledWith(file);
		expect(screen.getByText('leads.csv')).toBeInTheDocument();
	});

	it('is disabled as a whole and shows an error', () => {
		render(FilePicker, { id: 'csv', label: 'فایل CSV', disabled: true, error: 'فایل خالی است.' });
		expect(screen.getByRole('button')).toBeDisabled();
		expect(screen.getByRole('alert')).toHaveTextContent('فایل خالی است.');
	});
});
