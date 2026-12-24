import { render, screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import Stepper from './Stepper.svelte';

const steps = [
	{ id: 'a', label: 'یک' },
	{ id: 'b', label: 'دو' },
	{ id: 'c', label: 'سه' }
];
const items = () => within(screen.getByRole('list', { name: 'گام‌ها' })).getAllByRole('listitem');

describe('Stepper', () => {
	it('marks the current step, and says which steps before it are done', () => {
		render(Stepper, { label: 'گام‌ها', steps, current: 'b' });
		const [a, b, c] = items();
		expect(a.textContent).toContain('انجام شده');
		expect(b.getAttribute('aria-current')).toBe('step');
		expect(b.textContent).not.toContain('انجام شده');
		expect(c.textContent).not.toContain('انجام شده');
		expect(c.getAttribute('aria-current')).toBeNull();
	});

	it('the last step, once reached, is done', () => {
		render(Stepper, { label: 'گام‌ها', steps, current: 'c' });
		const c = items()[2];
		expect(c.getAttribute('aria-current')).toBe('step');
		expect(c.textContent).toContain('انجام شده');
	});

	it('a stopped path says so and has no current step', () => {
		render(Stepper, { label: 'گام‌ها', steps, current: 'b', stopped: 'لغو شد' });
		expect(screen.getByText('لغو شد')).toBeTruthy();
		expect(items().filter((i) => i.getAttribute('aria-current'))).toEqual([]);
		expect(items()[1].textContent).toContain('انجام شده');
		expect(items()[2].textContent).not.toContain('انجام شده');
	});
});
