import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Markdown from './Markdown.svelte';
import { UI } from '$lib/messages/ui';

describe('Markdown', () => {
	it('edits in an auto-direction textarea', () => {
		render(Markdown, { id: 'm', label: 'متن', field: {}, value: 'سلام' });
		const ta = screen.getByLabelText('متن');
		expect(ta.tagName).toBe('TEXTAREA');
		expect(ta).toHaveAttribute('dir', 'auto');
	});

	it('preview shows HTML as escaped text', async () => {
		const { container } = render(Markdown, { id: 'm', label: 'متن', field: {}, value: '<b>x</b>' });
		await fireEvent.click(screen.getByRole('button', { name: UI.markdownPreview }));
		expect(screen.getByText('<b>x</b>')).toBeInTheDocument();
		expect(container.querySelector('b')).toBeNull();
	});

	it('keeps ZWNJ', async () => {
		render(Markdown, { id: 'm', label: 'متن', field: {}, value: '' });
		const ta = screen.getByLabelText('متن') as HTMLTextAreaElement;
		await fireEvent.input(ta, { target: { value: 'می‌روم' } });
		expect(ta.value).toBe('می‌روم');
	});
});
