import { fireEvent, render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { bound } from '$lib/testing/reactive.svelte';
import Avatar from './Avatar.svelte';
import Badge from './Badge.svelte';
import Button from './Button.svelte';
import Checkbox from './Checkbox.svelte';
import EmptyState from './EmptyState.svelte';
import ErrorPanel from './ErrorPanel.svelte';
import Link from './Link.svelte';
import Ltr from './Ltr.svelte';
import { ltrText } from './bidi';
import NumberField from './NumberField.svelte';
import Skeleton from './Skeleton.svelte';
import TextField from './TextField.svelte';
import Toggle from './Toggle.svelte';
import ToggleGroup from './ToggleGroup.svelte';

const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));

describe('Button', () => {
	it('keeps the keyboard focus while it is loading, and a second press does nothing', async () => {
		const onclick = vi.fn();
		const onsubmit = vi.fn((e: Event) => e.preventDefault());
		const form = document.body.appendChild(document.createElement('form'));
		form.addEventListener('submit', onsubmit);
		const { rerender } = render(Button, { target: form, props: { type: 'submit', onclick, children: text('ذخیره') } });
		const button = screen.getByRole('button');
		button.focus();
		await fireEvent.click(button);
		expect([onclick.mock.calls.length, onsubmit.mock.calls.length]).toEqual([1, 1]);

		// `disabled` too, as pages that pass one flag to both do
		for (const disabled of [false, true]) {
			await rerender({ loading: true, disabled });
			expect(button).not.toHaveAttribute('disabled');
			expect(button).toHaveAttribute('aria-disabled', 'true');
			expect(button).toHaveAttribute('aria-busy', 'true');
			expect(button).toHaveFocus();
			await fireEvent.click(button);
			expect([onclick.mock.calls.length, onsubmit.mock.calls.length]).toEqual([1, 1]);
		}

		await rerender({ loading: false, disabled: false });
		expect(button).not.toHaveAttribute('aria-disabled');
		expect(button).toHaveFocus();
		await fireEvent.click(button);
		expect([onclick.mock.calls.length, onsubmit.mock.calls.length]).toEqual([2, 2]);
		form.remove();
	});

	it('renders its variant and fires clicks', async () => {
		const onclick = vi.fn();
		render(Button, { variant: 'danger', onclick, children: text('حذف') });
		const b = screen.getByRole('button', { name: 'حذف' });
		expect(b).toHaveClass('danger');
		expect(b).toHaveAttribute('type', 'button');
		await fireEvent.click(b);
		expect(onclick).toHaveBeenCalledOnce();
	});

	it('is announced as busy and unavailable while loading', () => {
		render(Button, { variant: 'primary', loading: true, children: text('ذخیره') });
		const b = screen.getByRole('button');
		expect(b).toHaveAttribute('aria-disabled', 'true');
		expect(b).toHaveAttribute('aria-busy', 'true');
		expect(b).toHaveTextContent('در حال بارگذاری');
	});
});

describe('Ltr', () => {
	it('isolates a Latin identifier left-to-right, underscore first', () => {
		const { container } = render(Ltr, { text: '_sqlx_migrations', code: true });
		const bdi = container.querySelector('bdi')!;
		expect(bdi).toHaveAttribute('dir', 'ltr');
		expect(bdi.textContent).toBe('_sqlx_migrations');
		expect(bdi.closest('code')).not.toBeNull();
	});

	it('ltrText isolates a plain string for titles and names', () => {
		expect(ltrText('_sqlx_migrations')).toBe('\u2066_sqlx_migrations\u2069');
	});

	it('plain text is a bdi without code', () => {
		const { container } = render(Ltr, { text: 'gpt-4o-mini' });
		expect(container.querySelector('code')).toBeNull();
		expect(container.querySelector('bdi[dir="ltr"]')).toHaveTextContent('gpt-4o-mini');
	});
});

describe('Link', () => {
	it('opens external links safely', () => {
		render(Link, { href: 'https://example.ir', external: true, children: text('بیرون') });
		const a = screen.getByRole('link', { name: 'بیرون' });
		expect(a).toHaveAttribute('rel', 'noopener noreferrer');
		expect(a).toHaveAttribute('target', '_blank');
	});
});

describe('TextField', () => {
	it('labels the input, binds its value and wires hint and error', async () => {
		const props = bound('', { id: 'n', label: 'نام', hint: 'راهنما', error: 'خطا' });
		render(TextField, props);
		const input = screen.getByLabelText('نام');
		expect(input).toHaveAttribute('aria-invalid', 'true');
		expect(input).toHaveAttribute('aria-describedby', 'n-hint n-error');
		expect(screen.getByRole('alert')).toHaveTextContent('خطا');
		await fireEvent.input(input, { target: { value: 'سارا' } });
		expect(props.value).toBe('سارا');
	});
});

describe('NumberField', () => {
	it('reads Persian digits and shows the value in Persian digits', async () => {
		const props = bound(5 as number | null, { id: 'q', label: 'تعداد' });
		render(NumberField, props);
		const input = screen.getByLabelText('تعداد');
		expect(input).toHaveValue('۵');
		await fireEvent.input(input, { target: { value: '۱۲' } });
		expect(props.value).toBe(12);
	});

	it('reports out-of-range and non-numbers on blur', async () => {
		const props = bound(null as number | null, { id: 'q', label: 'تعداد', min: 1, max: 10 });
		render(NumberField, props);
		const input = screen.getByLabelText('تعداد');
		await fireEvent.input(input, { target: { value: '20' } });
		await fireEvent.blur(input);
		expect(screen.getByRole('alert')).toHaveTextContent('بیشترین مقدار ۱۰ است.');
		await fireEvent.input(input, { target: { value: 'abc' } });
		await fireEvent.blur(input);
		expect(screen.getByRole('alert')).toHaveTextContent('یک عدد وارد کنید.');
		expect(props.value).toBeNull();
	});

	it('steps within the bounds', async () => {
		const props = bound(9 as number | null, { id: 'q', label: 'تعداد', min: 1, max: 10 });
		render(NumberField, props);
		const up = screen.getByRole('button', { name: 'افزایش' });
		await fireEvent.click(up);
		await fireEvent.click(up);
		expect(props.value).toBe(10);
		await fireEvent.click(screen.getByRole('button', { name: 'کاهش' }));
		expect(props.value).toBe(9);
	});
});

describe('Checkbox and Toggle', () => {
	it('checkbox toggles through its label', async () => {
		const props = { id: 'c', label: 'خبرنامه', checked: false };
		const { component } = render(Checkbox, props);
		void component;
		const box = screen.getByRole('checkbox', { name: 'خبرنامه' });
		await fireEvent.click(screen.getByText('خبرنامه'));
		expect(box).toBeChecked();
	});

	it('toggle is a switch that reports changes', async () => {
		const onchange = vi.fn();
		render(Toggle, { id: 't', label: 'زنده', onchange });
		const sw = screen.getByRole('switch', { name: 'زنده' });
		expect(sw).toHaveAttribute('aria-checked', 'false');
		await fireEvent.click(sw);
		expect(sw).toHaveAttribute('aria-checked', 'true');
		expect(onchange).toHaveBeenCalledWith(true);
		await fireEvent.click(screen.getByText('زنده'));
		expect(sw).toHaveAttribute('aria-checked', 'false');
	});
});

describe('status components', () => {
	it('empty state shows its title, text and action', () => {
		render(EmptyState, { title: 'خالی', text: 'هنوز چیزی نیست', action: text('بساز') });
		expect(screen.getByText('خالی')).toBeInTheDocument();
		expect(screen.getByText('هنوز چیزی نیست')).toBeInTheDocument();
		expect(screen.getByText('بساز')).toBeInTheDocument();
	});

	it('error panel is an alert with a retry that waits for the work', async () => {
		let finish = () => {};
		const onretry = vi.fn(() => new Promise<void>((r) => (finish = r)));
		render(ErrorPanel, { message: 'قطع شد', onretry });
		expect(screen.getByRole('alert')).toHaveTextContent('قطع شد');
		const retry = screen.getByRole('button', { name: 'تلاش دوباره' });
		await fireEvent.click(retry);
		expect(onretry).toHaveBeenCalledOnce();
		expect(screen.getByRole('button')).toHaveAttribute('aria-busy', 'true');
		finish();
		await vi.waitFor(() => expect(screen.getByRole('button')).not.toHaveAttribute('aria-busy'));
	});

	it('error panel has no retry without a handler', () => {
		render(ErrorPanel, { message: 'x' });
		expect(screen.queryByRole('button')).toBeNull();
	});

	it('badge carries its tone', () => {
		render(Badge, { tone: 'warning', children: text('در انتظار') });
		expect(screen.getByText('در انتظار').parentElement).toHaveClass('badge', 'warning');
	});

	it('avatar shows initials and names the person', () => {
		render(Avatar, { name: 'سارا احمدی' });
		expect(screen.getByRole('img', { name: 'سارا احمدی' })).toHaveTextContent('سا');
	});

	it('a decorative avatar is hidden from screen readers', () => {
		const { container } = render(Avatar, { name: 'admin', decorative: true });
		expect(screen.queryByRole('img')).toBeNull();
		expect(container.querySelector('.avatar')).toHaveAttribute('aria-hidden', 'true');
	});

	it('skeleton draws the requested lines, hidden from screen readers', () => {
		const { container } = render(Skeleton, { lines: 4 });
		expect(container.querySelectorAll('.bar')).toHaveLength(4);
		expect(container.querySelector('.skeleton')).toHaveAttribute('aria-hidden', 'true');
	});
});

describe('ToggleGroup', () => {
	const items = [
		{ value: 'a', label: 'پیدا شده', note: '۴' },
		{ value: 'b', label: 'تماس گرفتیم' },
		{ value: 'c', label: 'از دست رفت', disabled: true }
	];
	const pressed = () => screen.getAllByRole('button').map((b) => b.getAttribute('aria-pressed'));

	it('names the group and says of every button whether it is pressed', () => {
		render(ToggleGroup, { label: 'مرحله', items, value: 'b' });
		expect(screen.getByRole('group', { name: 'مرحله' })).toBeInTheDocument();
		expect(pressed()).toEqual(['false', 'true', 'false']);
		expect(screen.getByRole('button', { name: 'پیدا شده ۴' })).toBeInTheDocument();
	});

	it('keeps one pressed at a time and releases it on a second press', async () => {
		const onchange = vi.fn();
		render(ToggleGroup, { label: 'مرحله', items, value: 'b', onchange });
		await fireEvent.click(screen.getByRole('button', { name: 'پیدا شده ۴' }));
		expect(pressed()).toEqual(['true', 'false', 'false']);
		expect(onchange).toHaveBeenLastCalledWith('a');
		await fireEvent.click(screen.getByRole('button', { name: 'پیدا شده ۴' }));
		expect(pressed()).toEqual(['false', 'false', 'false']);
		expect(onchange).toHaveBeenLastCalledWith('');
	});

	it('lets several be pressed with multiple', async () => {
		const onchange = vi.fn();
		render(ToggleGroup, { label: 'مرحله', items, multiple: true, values: ['a'], onchange });
		await fireEvent.click(screen.getByRole('button', { name: 'تماس گرفتیم' }));
		expect(pressed()).toEqual(['true', 'true', 'false']);
		expect(onchange).toHaveBeenLastCalledWith(['a', 'b']);
	});

	it('does not press a disabled button, and has one tab stop', async () => {
		const onchange = vi.fn();
		render(ToggleGroup, { label: 'مرحله', items, onchange });
		const off = screen.getByRole('button', { name: 'از دست رفت' });
		expect(off).toBeDisabled();
		await fireEvent.click(off);
		expect(onchange).not.toHaveBeenCalled();
		expect(screen.getAllByRole('button').filter((b) => b.getAttribute('tabindex') === '0')).toHaveLength(1);
	});

	it('moves focus between its buttons with the arrow keys, skipping a disabled one', async () => {
		render(ToggleGroup, { label: 'مرحله', items });
		const [a, b] = screen.getAllByRole('button');
		a.focus();
		await fireEvent.keyDown(a, { key: 'ArrowRight' });
		await vi.waitFor(() => expect(document.activeElement).toBe(b));
		await fireEvent.keyDown(b, { key: 'ArrowRight' });
		await vi.waitFor(() => expect(document.activeElement).toBe(a));
		expect(pressed()).toEqual(['false', 'false', 'false']);
	});
});
