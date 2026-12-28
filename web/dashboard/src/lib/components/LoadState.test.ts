import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import ErrorLine from './ErrorLine.svelte';
import LoadState from './LoadState.svelte';
import Story from './LoadState.story.svelte';
import { KIT } from '$lib/messages/kit';

describe('LoadState', () => {
	it('waits until there is a value, and says so to a screen reader', () => {
		const { container } = render(Story, { value: null });
		expect(container.querySelector('[aria-busy="true"]')).toHaveTextContent(KIT.loading);
		expect(screen.queryByRole('list')).toBeNull();
	});

	it.each([false, true])('a failure wins over waiting, emptiness and content, and can be tried again (small: %s)', async (small) => {
		const onretry = vi.fn();
		for (const value of [null, [], ['الف']]) {
			const { container, unmount } = render(Story, { value, small, error: 'نشد', onretry, emptyTitle: 'خالی' });
			expect(screen.getByRole('alert')).toHaveTextContent('نشد');
			expect(screen.queryByText('خالی')).toBeNull();
			expect(screen.queryByRole('list')).toBeNull();
			expect(container.querySelector('[aria-busy]')).toBeNull();
			await fireEvent.click(screen.getByRole('button', { name: KIT.retry }));
			unmount();
		}
		expect(onretry).toHaveBeenCalledTimes(3);
	});

	it.each([false, true])('an empty list says why, and is not an alert (small: %s)', (small) => {
		render(Story, { value: [], small, emptyTitle: 'هنوز پیامی نیست', emptyText: 'از فرم سایت می‌آید' });
		expect(screen.getByText('هنوز پیامی نیست')).toBeInTheDocument();
		expect(screen.getByText('از فرم سایت می‌آید')).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('hands the loaded value to its content, with nothing around it', () => {
		const { container } = render(Story, { value: ['الف', 'ب'] });
		expect(screen.getAllByRole('listitem').map((l) => l.textContent)).toEqual(['الف', 'ب']);
		expect(container.querySelector('ul')?.parentElement).toBe(container);
	});

	it('a value that is no list is content, zero and false too, unless the caller says when it is empty', () => {
		for (const value of [0, false, {}]) {
			const { container, unmount } = render(LoadState, { value, emptyTitle: 'خالی' });
			expect(container.querySelector('[aria-busy]')).toBeNull();
			expect(screen.queryByText('خالی')).toBeNull();
			unmount();
		}
		render(LoadState<{ items: string[] }>, { value: { items: [] }, isEmpty: (v) => v.items.length === 0, emptyTitle: 'خالی' });
		expect(screen.getByText('خالی')).toBeInTheDocument();
	});
});

describe('ErrorLine', () => {
	it('draws nothing without a message', () => {
		for (const message of [undefined, null, '']) {
			const { unmount } = render(ErrorLine, { message });
			expect(screen.queryByRole('alert')).toBeNull();
			unmount();
		}
	});

	it('is an alert whose text a field can point at', () => {
		render(ErrorLine, { message: 'ذخیره نشد', id: 'f-error' });
		expect(screen.getByRole('alert')).toHaveTextContent('ذخیره نشد');
		expect(document.getElementById('f-error')).toHaveTextContent('ذخیره نشد');
		expect(screen.queryByRole('button')).toBeNull();
	});
});
