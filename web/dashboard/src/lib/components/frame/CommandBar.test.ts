import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));

import type { MenuSection } from '$lib/menu';
import CommandBar from './CommandBar.svelte';
import { buildCommands, matchCommands } from './commands';

const sections: MenuSection[] = [
	{ id: 'content', label: 'نوشته‌ها', items: [{ label: 'صفحه‌ها', href: '/e/page', order: 1 }, { label: 'وبلاگ', href: '/e/post', order: 2 }] },
	{ id: 'money', label: 'درآمد', items: [{ label: 'کیف پول', href: '/wallet', order: 3 }] }
];
const all = buildCommands(sections);
const hrefs = (q: string) => matchCommands(all, q).map((c) => c.href);

describe('commands', () => {
	it('is every visible menu entry, with its section', () => {
		expect(all.map((c) => [c.href, c.section])).toEqual([['/e/page', 'نوشته‌ها'], ['/e/post', 'نوشته‌ها'], ['/wallet', 'درآمد']]);
	});

	it('matches Arabic letters as Persian and ignores the zero-width non-joiner', () => {
		expect(hrefs('كيف')).toEqual(['/wallet']);
		expect(hrefs('صفحهها')).toEqual(['/e/page']);
		expect(hrefs('  ')).toEqual(['/e/page', '/e/post', '/wallet']);
		expect(hrefs('درآمد')).toEqual(['/wallet']);
		expect(hrefs('zzz')).toEqual([]);
	});
});

describe('command bar', () => {
	const open = (extra: object = {}) => fireEvent.keyDown(window, { code: 'KeyK', key: 'ن', ctrlKey: true, ...extra });

	it('opens with Ctrl or Command K on any keyboard layout, moves with arrows and goes with Enter', async () => {
		render(CommandBar, { sections, base: '/admin' });
		expect(screen.queryByRole('combobox')).toBeNull();
		await open();
		const box = screen.getByRole('combobox');
		await fireEvent.keyDown(box, { key: 'ArrowDown' });
		await fireEvent.keyDown(box, { key: 'Enter' });
		expect(goto).toHaveBeenCalledWith('/admin/e/post');
		// The dialog leaves the page after its exit, not in the same tick.
		await waitFor(() => expect(screen.queryByRole('combobox')).toBeNull());
		await open({ ctrlKey: false, metaKey: true });
		expect(screen.getByRole('combobox')).toBeTruthy();
	});

	it('does not navigate on Enter while an input method is composing, or with nothing found', async () => {
		goto.mockClear();
		render(CommandBar, { sections, base: '' });
		await open();
		const box = screen.getByRole('combobox');
		await fireEvent.keyDown(box, { key: 'Enter', isComposing: true });
		await fireEvent.input(box, { target: { value: 'zzz' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
		expect(goto).not.toHaveBeenCalled();
	});

	it('keeps the highlighted entry in view, and does not open over another dialog', async () => {
		const seen = vi.fn();
		Element.prototype.scrollIntoView = seen;
		render(CommandBar, { sections, base: '' });
		const other = document.body.appendChild(Object.assign(document.createElement('div'), { role: 'dialog' }));
		await open();
		expect(screen.queryByRole('combobox')).toBeNull();
		other.remove();
		await open();
		await fireEvent.keyDown(screen.getByRole('combobox'), { key: 'ArrowDown' });
		await waitFor(() => expect(seen).toHaveBeenCalled());
	});
});
