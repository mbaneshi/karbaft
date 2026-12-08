import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import Harness from './testing/Harness.svelte';
import Toaster from './Toaster.svelte';
import { toasts } from './toast.svelte';
import { bound } from '$lib/testing/reactive.svelte';
import Select from './Select.svelte';
import Combobox from './Combobox.svelte';

describe('Dialog', () => {
	it('opens with its title and description, and closes', async () => {
		render(Harness, { which: 'dialog' });
		expect(screen.queryByRole('dialog')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: 'open' }));
		const dialog = await screen.findByRole('dialog');
		expect(dialog).toHaveAccessibleName('عنوان گفتگو');
		expect(dialog).toHaveTextContent('توضیح');
		await fireEvent.click(screen.getByRole('button', { name: 'بستن' }));
		await waitFor(() => expect(screen.getByTestId('state')).toHaveTextContent('closed'));
	});

	it('closes from an action', async () => {
		render(Harness, { which: 'dialog', open: true });
		await fireEvent.click(await screen.findByRole('button', { name: 'تأیید' }));
		await waitFor(() => expect(screen.getByTestId('state')).toHaveTextContent('closed'));
	});
});

describe('Sheet', () => {
	it('renders as a bottom sheet dialog', async () => {
		render(Harness, { which: 'sheet', open: true });
		const sheet = await screen.findByRole('dialog', { name: 'برگه' });
		expect(sheet).toHaveClass('kit-sheet-bottom');
		expect(sheet).toHaveTextContent('محتوای برگه');
	});
});

describe('Tabs', () => {
	it('shows one panel and switches on click', async () => {
		render(Harness, { which: 'tabs' });
		expect(screen.getByRole('tablist', { name: 'بخش‌ها' })).toBeInTheDocument();
		expect(screen.getByRole('tab', { name: 'الف' })).toHaveAttribute('aria-selected', 'true');
		expect(screen.getByText('پنل a')).toBeInTheDocument();
		await fireEvent.pointerDown(screen.getByRole('tab', { name: 'ب' }), { button: 0, pointerType: 'mouse' });
		await fireEvent.click(screen.getByRole('tab', { name: 'ب' }));
		await waitFor(() => expect(screen.getByTestId('state')).toHaveTextContent('b'));
		expect(screen.getByRole('tab', { name: 'ب' })).toHaveAttribute('aria-selected', 'true');
	});
});

describe('Tooltip', () => {
	it('wraps its trigger without changing its name', () => {
		render(Harness, { which: 'tooltip' });
		expect(screen.getByRole('button', { name: 'trigger' })).toBeInTheDocument();
	});
});

describe('PageHeader', () => {
	it('has a level-one title, description and actions', () => {
		render(Harness, { which: 'header' });
		expect(screen.getByRole('heading', { level: 1, name: 'سرصفحه' })).toBeInTheDocument();
		expect(screen.getByText('یک خط')).toBeInTheDocument();
		expect(screen.getByRole('button', { name: 'کار' })).toBeInTheDocument();
	});
});

describe('Toaster', () => {
	it('announces toasts, closes them by hand and by time', async () => {
		vi.useFakeTimers();
		render(Toaster);
		toasts.show('ذخیره شد', 'success', 1000);
		const keep = toasts.show('خطا', 'danger', 0);
		await vi.advanceTimersByTimeAsync(0);
		expect(screen.getByRole('status')).toHaveTextContent('ذخیره شد');
		expect(screen.getByRole('alert')).toHaveTextContent('خطا');
		await vi.advanceTimersByTimeAsync(1000);
		expect(screen.queryByRole('status')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: 'بستن' }));
		expect(screen.queryByRole('alert')).toBeNull();
		expect(toasts.items.find((t) => t.id === keep)).toBeUndefined();
		vi.useRealTimers();
	});
});

const options = [
	{ value: 'thr', label: 'تهران' },
	{ value: 'isf', label: 'اصفهان' }
];

describe('Select', () => {
	it('labels its trigger and shows the chosen option', () => {
		render(Select, bound('isf', { id: 's', label: 'شهر', options }));
		const trigger = screen.getByLabelText('شهر');
		expect(trigger).toHaveTextContent('اصفهان');
	});

	it('shows the placeholder when nothing is chosen, and marks errors', () => {
		render(Select, bound('', { id: 's', label: 'شهر', options, error: 'الزامی است' }));
		const trigger = screen.getByLabelText('شهر');
		expect(trigger).toHaveTextContent('انتخاب کنید');
		expect(trigger).toHaveAttribute('aria-invalid', 'true');
	});
});

describe('Combobox', () => {
	it('opens and filters as you type', async () => {
		render(Combobox, bound('', { id: 'c', label: 'شهر', options }));
		const input = screen.getByRole('combobox', { name: 'شهر' });
		await fireEvent.input(input, { target: { value: 'اصف' } });
		await waitFor(() => expect(screen.getAllByRole('option')).toHaveLength(1));
		expect(screen.getByRole('option')).toHaveTextContent('اصفهان');
	});
});
